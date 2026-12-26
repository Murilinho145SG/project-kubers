package kubers.boost;

import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassFile.ClassHierarchyResolverOption;
import java.lang.classfile.ClassHierarchyResolver;
import java.lang.classfile.ClassModel;
import java.lang.classfile.ClassTransform;
import java.lang.classfile.CodeTransform;
import java.lang.classfile.MethodModel;
import java.lang.classfile.instruction.InvokeInstruction;
import java.lang.constant.ClassDesc;
import java.lang.constant.ConstantDescs;
import java.lang.constant.MethodTypeDesc;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import java.util.Map;

/**
 * The edits made to the game, each to one class as it is loaded.
 *
 * <p>They come after the mods' own changes. Each one looks for the call it replaces, and leaves the
 * class alone when it is not there: another version of the game, or a mod that got there first.
 */
public final class GameEdits implements ClassFileTransformer {
    private static final ClassDesc STRING = ConstantDescs.CD_String;
    private static final ClassDesc OBJECT = ConstantDescs.CD_Object;
    private static final ClassDesc SET = ConstantDescs.CD_Set;
    private static final ClassDesc ITERATOR = ClassDesc.of("java.util.Iterator");
    private static final ClassDesc ENUMERATION = ClassDesc.of("java.util.Enumeration");
    private static final ClassDesc ZIP_FILE = ClassDesc.of("java.util.zip.ZipFile");
    private static final ClassDesc PACK = ClassDesc.of("net.minecraft.server.packs.FilePackResources");
    private static final ClassDesc PACK_TYPE = ClassDesc.of("net.minecraft.server.packs.PackType");

    private interface Edit {
        ClassTransform on(ClassModel model);
    }

    private static final Map<String, Edit> EDITS = Map.of(
            "net/minecraft/server/packs/FilePackResources", GameEdits::listZipsOnce,
            "net/neoforged/neoforge/registries/NeoForgeRegistryCallbacks$BlockCallbacks",
                    GameEdits::prepareBlocksOnWorkers,
            BlockPreparation.FERRITE_CORE_CACHE.replace('.', '/'), GameEdits::lockFerriteCoreCache);

    private GameEdits() {}

    public static void install(Instrumentation instrumentation) {
        instrumentation.addTransformer(new GameEdits());
    }

    @Override
    public byte[] transform(
            ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
        Edit edit = name == null ? null : EDITS.get(name);
        if (edit == null) {
            return null;
        }
        try {
            ClassHierarchyResolver hierarchy = ClassHierarchyResolver.ofResourceParsing(loader)
                    .orElse(ClassHierarchyResolver.defaultResolver());
            ClassFile file = ClassFile.of(ClassHierarchyResolverOption.of(hierarchy));
            ClassModel model = file.parse(bytes);
            return file.transformClass(model, edit.on(model));
        } catch (Throwable error) {
            System.err.println("kubers: left " + name + " as it was: " + error);
            return null;
        }
    }

    /**
     * {@code listResources} goes through every file of a mod to find the few in one folder, hundreds
     * of times while loading. The loop stays as it is, but is given only the files it is after.
     */
    private static ClassTransform listZipsOnce(ClassModel model) {
        return inMethod("listResources", (code, element) -> {
            if (element instanceof InvokeInstruction call && calls(call, "java/util/zip/ZipFile", "entries")) {
                code.aload(0)
                        .aload(1)
                        .invokevirtual(PACK_TYPE, "getDirectory", MethodTypeDesc.of(STRING))
                        .aload(2)
                        .aload(3)
                        .invokestatic(
                                desc(ZipListing.class), "folder", MethodTypeDesc.of(STRING, STRING, STRING, STRING))
                        .invokevirtual(PACK, "addPrefix", MethodTypeDesc.of(STRING, STRING))
                        .invokestatic(
                                desc(ZipListing.class), "entries", MethodTypeDesc.of(ENUMERATION, ZIP_FILE, STRING));
            } else {
                code.with(element);
            }
        });
    }

    /** {@code onBake} works out the shape of every block, one by one. */
    private static ClassTransform prepareBlocksOnWorkers(ClassModel model) {
        return inMethod("onBake", (code, element) -> {
            if (element instanceof InvokeInstruction call && calls(call, "java/util/Set", "iterator")) {
                code.aload(1)
                        .invokestatic(
                                desc(BlockPreparation.class), "prepare", MethodTypeDesc.of(ITERATOR, SET, OBJECT));
            } else {
                code.with(element);
            }
        });
    }

    /** FerriteCore shares equal shapes through a map meant for a single thread. */
    private static ClassTransform lockFerriteCoreCache(ClassModel model) {
        return (builder, element) -> {
            if (element instanceof MethodModel method
                    && method.methodName().equalsString(BlockPreparation.FERRITE_CORE_METHOD)) {
                int flags = method.flags().flagsMask() | ClassFile.ACC_SYNCHRONIZED;
                builder.withMethod(method.methodName(), method.methodType(), flags, copy -> method.forEach(part -> {
                    if (!(part instanceof java.lang.classfile.AccessFlags)) {
                        copy.with(part);
                    }
                }));
            } else {
                builder.with(element);
            }
        };
    }

    private static ClassTransform inMethod(String name, CodeTransform edit) {
        return ClassTransform.transformingMethodBodies(method -> method.methodName().equalsString(name), edit);
    }

    private static boolean calls(InvokeInstruction call, String owner, String name) {
        return call.owner().asInternalName().equals(owner) && call.name().equalsString(name);
    }

    private static ClassDesc desc(Class<?> type) {
        return type.describeConstable().orElseThrow();
    }
}
