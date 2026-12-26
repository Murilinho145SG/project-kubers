package kubers.fabric;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import java.util.Set;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/**
 * Where the JVM starts kubers: before the launcher, which may well tell which class to run only
 * later and by its own means. So the game's main class is made to hand over to {@link Launch}.
 */
public final class Agent {
    private static final Set<String> MAIN_CLASSES =
            Set.of("net/minecraft/client/main/Main", "net/minecraft/server/Main");

    private Agent() {}

    /** @param plan the file that says what to load */
    public static void premain(String plan, Instrumentation instrumentation) {
        instrumentation.addTransformer(new ClassFileTransformer() {
            @Override
            public byte[] transform(
                    ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
                // The one that kubers loads itself is the real thing.
                if (name == null || !MAIN_CLASSES.contains(name) || loader instanceof GameClassLoader) {
                    return null;
                }
                return handOver(bytes, name, plan);
            }
        });
    }

    private static byte[] handOver(byte[] bytes, String name, String plan) {
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(ClassWriter.COMPUTE_MAXS);
        // Nothing else of the class may stay: it would be loaded, and with it parts of the game.
        reader.accept(
                new ClassVisitor(Opcodes.ASM9) {
                    @Override
                    public void visit(
                            int version, int access, String type, String signature, String parent, String[] interfaces) {
                        writer.visit(version, access, type, null, "java/lang/Object", null);
                    }
                },
                ClassReader.SKIP_CODE);
        MethodVisitor main = writer.visitMethod(
                Opcodes.ACC_PUBLIC | Opcodes.ACC_STATIC,
                "main",
                "([Ljava/lang/String;)V",
                null,
                new String[] {"java/lang/Throwable"});
        main.visitCode();
        main.visitLdcInsn(plan);
        main.visitLdcInsn(name.replace('/', '.'));
        main.visitVarInsn(Opcodes.ALOAD, 0);
        main.visitMethodInsn(
                Opcodes.INVOKESTATIC,
                "kubers/fabric/Launch",
                "run",
                "(Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;)V",
                false);
        main.visitInsn(Opcodes.RETURN);
        main.visitMaxs(0, 0);
        main.visitEnd();
        writer.visitEnd();
        return writer.toByteArray();
    }
}
