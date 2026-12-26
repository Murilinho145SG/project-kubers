package kubers.boost;

import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;
import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassFile.ClassHierarchyResolverOption;
import java.lang.classfile.ClassHierarchyResolver;
import java.lang.classfile.ClassModel;
import java.lang.classfile.ClassTransform;
import java.lang.classfile.CodeModel;
import java.lang.classfile.CodeTransform;
import java.lang.classfile.MethodModel;
import java.lang.classfile.instruction.InvokeInstruction;
import java.lang.constant.ClassDesc;
import java.lang.constant.ConstantDescs;
import java.lang.constant.MethodTypeDesc;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.lang.reflect.AccessFlag;
import java.security.ProtectionDomain;
import java.util.List;
import java.util.Map;

/**
 * The edits made to the game and its loader, each to one class as it is loaded.
 *
 * <p>They come after the mods' own changes. Each one first looks for all that it relies on, and
 * leaves the class alone when something is not there: another version of the game, or a mod that got
 * there first.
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

    private static final ClassDesc ACCESS_ENGINE =
            ClassDesc.of("net.neoforged.accesstransformer.api.AccessTransformerEngine");
    private static final ClassDesc ASM_TYPE = ClassDesc.of("org.objectweb.asm.Type");

    private interface Edit {
        /** Gives the change to make to a class, or null to leave it alone. */
        ClassTransform on(ClassModel model, ClassLoader loader) throws IOException;
    }

    private static final Map<String, Edit> EDITS = Map.of(
            "net/minecraft/server/packs/FilePackResources", GameEdits::listZipsOnce,
            "net/neoforged/neoforge/registries/NeoForgeRegistryCallbacks$BlockCallbacks",
                    GameEdits::prepareBlocksOnWorkers,
            "net/neoforged/fml/common/asm/AccessTransformerService", GameEdits::askForOneClass,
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
            ClassTransform change = edit.on(model, loader);
            return change == null ? null : file.transformClass(model, change);
        } catch (Throwable error) {
            System.err.println("kubers: left " + name + " as it was: " + error);
            return null;
        }
    }

    /**
     * {@code listResources} goes through every file of a mod to find the few in one folder, hundreds
     * of times while loading. The loop stays as it is, but is given only the files it is after.
     */
    private static ClassTransform listZipsOnce(ClassModel model, ClassLoader loader) {
        if (!hasMethod(model, "addPrefix") || !calls(model, "listResources", ZIP_FILE, "entries")) {
            return null;
        }
        return inMethod("listResources", (code, element) -> {
            if (element instanceof InvokeInstruction call && calls(call, ZIP_FILE, "entries")) {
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

    /**
     * {@code onBake} works out the shape of every block, one by one. From Minecraft 26.3 on it does
     * so in a lambda.
     */
    private static ClassTransform prepareBlocksOnWorkers(ClassModel model, ClassLoader loader) {
        List<String> methods = model.methods().stream()
                .filter(method -> !method.flags().has(AccessFlag.STATIC))
                .map(method -> method.methodName().stringValue())
                .filter(name -> name.equals("onBake") || name.startsWith("lambda$onBake$"))
                .filter(name -> calls(model, name, SET, "iterator"))
                .toList();
        if (methods.size() != 1) {
            return null;
        }
        return inMethod(methods.getFirst(), (code, element) -> {
            if (element instanceof InvokeInstruction call && calls(call, SET, "iterator")) {
                code.aload(0)
                        .invokestatic(
                                desc(BlockPreparation.class), "prepare", MethodTypeDesc.of(ITERATOR, SET, OBJECT));
            } else {
                code.with(element);
            }
        });
    }

    /**
     * For every class it loads, the loader puts together the set of all those with access
     * transformers, only to see whether that one is in it. The engine can tell without the set.
     */
    private static ClassTransform askForOneClass(ClassModel model, ClassLoader loader) throws IOException {
        if (!calls(model, "handlesClass", ACCESS_ENGINE, "getTargets")
                || !calls(model, "handlesClass", SET, "contains")
                || !hasMethod(read(loader, ACCESS_ENGINE), "containsClassTarget")) {
            return null;
        }
        return inMethod("handlesClass", (code, element) -> {
            if (element instanceof InvokeInstruction call && calls(call, SET, "contains")) {
                code.invokeinterface(
                        ACCESS_ENGINE, "containsClassTarget", MethodTypeDesc.of(ConstantDescs.CD_boolean, ASM_TYPE));
            } else if (!(element instanceof InvokeInstruction call && calls(call, ACCESS_ENGINE, "getTargets"))) {
                code.with(element);
            }
        });
    }

    /** FerriteCore shares equal shapes through a map meant for a single thread. */
    private static ClassTransform lockFerriteCoreCache(ClassModel model, ClassLoader loader) {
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

    private static boolean calls(InvokeInstruction call, ClassDesc owner, String name) {
        return call.owner().asSymbol().equals(owner) && call.name().equalsString(name);
    }

    /** Whether the method makes the call, and only once: more would be code no edit was made for. */
    private static boolean calls(ClassModel model, String method, ClassDesc owner, String name) {
        return model.methods().stream()
                        .filter(candidate -> candidate.methodName().equalsString(method))
                        .flatMap(candidate -> candidate.code().stream())
                        .flatMap(CodeModel::elementStream)
                        .filter(element -> element instanceof InvokeInstruction call && calls(call, owner, name))
                        .count()
                == 1;
    }

    private static boolean hasMethod(ClassModel model, String name) {
        return model.methods().stream().anyMatch(method -> method.methodName().equalsString(name));
    }

    /** Reads a class without loading it, which could be too early for the game. */
    private static ClassModel read(ClassLoader loader, ClassDesc type) throws IOException {
        String path = type.packageName().replace('.', '/') + "/" + type.displayName() + ".class";
        try (InputStream bytes = loader.getResourceAsStream(path)) {
            if (bytes == null) {
                throw new FileNotFoundException(path);
            }
            return ClassFile.of().parse(bytes.readAllBytes());
        }
    }

    private static ClassDesc desc(Class<?> type) {
        return type.describeConstable().orElseThrow();
    }
}
