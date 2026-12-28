package kubers.boost.edit;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.lang.instrument.UnmodifiableClassException;
import java.security.ProtectionDomain;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/**
 * The edits made to the game and its loader, each to one class as it is loaded.
 *
 * <p>They come after the mods' own changes. Each one first looks for all that it relies on, and
 * leaves the class alone when something is not there: another version of the game, or a mod that got
 * there first.
 */
public final class GameEdits implements ClassFileTransformer {
    private static final String STRING = "Ljava/lang/String;";
    private static final String SET = "java/util/Set";
    private static final String ZIP_FILE = "java/util/zip/ZipFile";
    private static final String PACK = "net/minecraft/server/packs/FilePackResources";
    private static final String ACCESS_ENGINE = "net/neoforged/accesstransformer/api/AccessTransformerEngine";
    private static final String CONTAINS_TARGET = "(Lorg/objectweb/asm/Type;)Z";

    private static final String MODULE_RESOLVER = "java/lang/module/Resolver";
    private static final String MAP = "java/util/Map";

    private interface Edit {
        /** Gives the change to make to a class, or null to leave it alone. */
        Change on(ClassOutline outline, ClassLoader loader);
    }

    private interface Change {
        ClassVisitor writingTo(ClassVisitor next);
    }

    private static final Map<String, Edit> EDITS = Map.of(
            MODULE_RESOLVER, GameEdits::finishModulesOnce,
            PACK, GameEdits::listZipsOnce,
            SupportEdit.CACHE, (outline, loader) -> SupportEdit.fitsCache(outline) ? SupportEdit::inCache : null,
            SupportEdit.STATE, (outline, loader) -> SupportEdit.fitsState(outline) ? SupportEdit::inState : null,
            StitchingEdit.REGION, (outline, loader) -> StitchingEdit.fits(outline) ? StitchingEdit::new : null,
            "net/neoforged/neoforge/registries/NeoForgeRegistryCallbacks$BlockCallbacks",
                    GameEdits::prepareBlocksOnWorkers,
            "net/neoforged/fml/common/asm/AccessTransformerService", GameEdits::askForOneClass,
            "malte0811/ferritecore/impl/BlockStateCacheImpl", (outline, loader) -> locking("deduplicateCachePost"),
            "net/minecraft/core/HolderSet$Named", (outline, loader) -> locking("addInvalidationListener"));

    private GameEdits() {}

    /** Edits classes from here on, and the one that Java itself has loaded by now. */
    public static void install(Instrumentation instrumentation) throws ClassNotFoundException {
        instrumentation.addTransformer(new GameEdits(), true);
        Class<?> resolver = Class.forName(MODULE_RESOLVER.replace('/', '.'), false, null);
        try {
            instrumentation.retransformClasses(resolver);
        } catch (UnmodifiableClassException | RuntimeException | LinkageError error) {
            System.err.println("kubers: left " + MODULE_RESOLVER + " as it was: " + error);
        }
    }

    @Override
    public byte[] transform(
            ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
        Edit edit = name == null ? null : EDITS.get(name);
        if (edit == null) {
            return null;
        }
        try {
            ClassReader reader = new ClassReader(bytes);
            Change change = edit.on(ClassOutline.of(reader), loader);
            if (change == null) {
                return null;
            }
            // The stack frames stay as they are, for hardly any edit adds a branch, and one that does
            // brings its frame. Working them out again would take loading classes that are not ready.
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            reader.accept(change.writingTo(writer), 0);
            return writer.toByteArray();
        } catch (Throwable error) {
            System.err.println("kubers: left " + name + " as it was: " + error);
            return null;
        }
    }

    /**
     * The last thing {@code makeGraph} goes through is what each module reads. Versions of Java that
     * already leave some out do not call {@code values} for it.
     */
    private static Change finishModulesOnce(ClassOutline outline, ClassLoader loader) {
        int last = 3;
        if (outline.countCalls("makeGraph", MAP, "values") != last) {
            return null;
        }
        return replacing("makeGraph", (code, call) -> {
            if (!call.is(MAP, "values") || call.nth() != last) {
                return false;
            }
            helper(code, "ModuleGraph", "unfinished", "(L" + MAP + ";)Ljava/util/Collection;");
            return true;
        });
    }

    /**
     * {@code listResources} goes through every file of a mod to find the few in one folder, hundreds
     * of times while loading. The loop stays as it is, but is given only the files it is after.
     */
    private static Change listZipsOnce(ClassOutline outline, ClassLoader loader) {
        // Before Minecraft 1.20.2 there were no prefixes to add.
        if (!outline.has("addPrefix") || !outline.callsOnce("listResources", ZIP_FILE, "entries")) {
            return null;
        }
        return replacing("listResources", (code, call) -> {
            if (!call.is(ZIP_FILE, "entries")) {
                return false;
            }
            code.visitVarInsn(Opcodes.ALOAD, 0);
            code.visitVarInsn(Opcodes.ALOAD, 1);
            code.visitMethodInsn(
                    Opcodes.INVOKEVIRTUAL,
                    "net/minecraft/server/packs/PackType",
                    "getDirectory",
                    "()" + STRING,
                    false);
            code.visitVarInsn(Opcodes.ALOAD, 2);
            code.visitVarInsn(Opcodes.ALOAD, 3);
            helper(code, "ZipListing", "folder", "(" + STRING + STRING + STRING + ")" + STRING);
            code.visitMethodInsn(Opcodes.INVOKEVIRTUAL, PACK, "addPrefix", "(" + STRING + ")" + STRING, false);
            helper(code, "ZipListing", "entries", "(L" + ZIP_FILE + ";" + STRING + ")Ljava/util/Enumeration;");
            return true;
        });
    }

    /** What {@code onBake} calls for each block; only Minecraft 1.21.1 asks for the loot table. */
    private static final List<String> BLOCK_LOOP = List.of(
            "java/util/Iterator.hasNext",
            "java/util/Iterator.next",
            "net/minecraft/world/level/block/Block.getStateDefinition",
            "net/minecraft/world/level/block/state/StateDefinition.getPossibleStates",
            "com/google/common/collect/ImmutableList.forEach");

    private static final String LOOT_TABLE = "net/minecraft/world/level/block/Block.getLootTable";

    /**
     * {@code onBake} works out the shape of every block, one by one. From Minecraft 26.3 on it does
     * so in a lambda.
     *
     * <p>Any call but these is a mod's, and the loop is left to it. ModernFix may have put the work
     * off until a block is used: doing it all ahead of time would then only be slower.
     */
    private static Change prepareBlocksOnWorkers(ClassOutline outline, ClassLoader loader) {
        List<String> methods = outline.methods(name -> name.equals("onBake") || name.startsWith("lambda$onBake$"))
                .filter(name -> !outline.isStatic(name) && isBlockLoop(outline, name))
                .toList();
        if (methods.size() != 1) {
            return null;
        }
        return replacing(methods.getFirst(), (code, call) -> {
            if (!call.is(SET, "iterator")) {
                return false;
            }
            code.visitVarInsn(Opcodes.ALOAD, 0);
            helper(code, "BlockPreparation", "prepare", "(Ljava/util/Set;Ljava/lang/Object;)Ljava/util/Iterator;");
            return true;
        });
    }

    private static boolean isBlockLoop(ClassOutline outline, String method) {
        if (!outline.callsOnce(method, SET, "iterator") || !outline.callsOnce(method, SET, "clear")) {
            return false;
        }
        List<String> loop = new ArrayList<>(outline.callsBetween(method, SET + ".iterator", SET + ".clear"));
        // ModernFix shows a progress bar, which it also takes away after the loop.
        loop.removeIf(call -> call.contains("$modernfix$") && call.contains("BakeProgress"));
        if (!loop.isEmpty() && loop.getLast().equals(LOOT_TABLE)) {
            loop.removeLast();
        }
        return loop.equals(BLOCK_LOOP);
    }

    /**
     * For every class it loads, the loader puts together the set of all those with access
     * transformers, only to see whether that one is in it. The engine can tell without the set.
     */
    private static Change askForOneClass(ClassOutline outline, ClassLoader loader) {
        if (!outline.callsOnce("handlesClass", ACCESS_ENGINE, "getTargets")
                || !outline.callsOnce("handlesClass", SET, "contains")
                || !ClassOutline.read(loader, ACCESS_ENGINE).has("containsClassTarget")) {
            return null;
        }
        return replacing("handlesClass", (code, call) -> {
            if (call.is(SET, "contains")) {
                code.visitMethodInsn(
                        Opcodes.INVOKEINTERFACE, ACCESS_ENGINE, "containsClassTarget", CONTAINS_TARGET, true);
                return true;
            }
            return call.is(ACCESS_ENGINE, "getTargets");
        });
    }

    /**
     * Lets one thread at a time into a method that was written for a single one, but is called from
     * several. It must not wait for anything itself, or the threads could end up waiting for each
     * other.
     *
     * <p>FerriteCore shares equal shapes through a plain map. NeoForge adds to a plain list while the
     * game reads its data on many threads, which now and then keeps a world from opening.
     */
    private static Change locking(String method) {
        return next -> new ClassVisitor(Opcodes.ASM9, next) {
            @Override
            public MethodVisitor visitMethod(
                    int access, String name, String descriptor, String signature, String[] exceptions) {
                int locked = name.equals(method) ? access | Opcodes.ACC_SYNCHRONIZED : access;
                return super.visitMethod(locked, name, descriptor, signature, exceptions);
            }
        };
    }

    /** @param nth which of the method's calls to the same place this is, from one */
    private record Call(String owner, String name, int nth) {
        boolean is(String owner, String name) {
            return this.owner.equals(owner) && this.name.equals(name);
        }
    }

    private interface Replacement {
        /** Writes what takes the call's place, or gives false to keep the call. */
        boolean write(MethodVisitor code, Call call);
    }

    private static Change replacing(String method, Replacement replacement) {
        return next -> new ClassVisitor(Opcodes.ASM9, next) {
            @Override
            public MethodVisitor visitMethod(
                    int access, String name, String descriptor, String signature, String[] exceptions) {
                MethodVisitor code = super.visitMethod(access, name, descriptor, signature, exceptions);
                if (!name.equals(method)) {
                    return code;
                }
                return new MethodVisitor(Opcodes.ASM9, code) {
                    private final Map<String, Integer> made = new HashMap<>();

                    @Override
                    public void visitMethodInsn(
                            int opcode, String owner, String name, String descriptor, boolean isInterface) {
                        int nth = made.merge(owner + "." + name, 1, Integer::sum);
                        if (!replacement.write(mv, new Call(owner, name, nth))) {
                            super.visitMethodInsn(opcode, owner, name, descriptor, isInterface);
                        }
                    }
                };
            }
        };
    }

    /** Calls a static method of the classes that every part of the game can see. */
    private static void helper(MethodVisitor code, String type, String name, String descriptor) {
        code.visitMethodInsn(Opcodes.INVOKESTATIC, "kubers/boost/" + type, name, descriptor, false);
    }
}
