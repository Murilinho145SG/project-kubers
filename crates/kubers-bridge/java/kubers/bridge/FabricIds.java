package kubers.bridge;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/**
 * Has Fabric's mods find each other under the names they gave themselves. NeoForge allows no
 * dashes in them, but mods look for their own files by such a name.
 */
public final class FabricIds implements ClassFileTransformer {
    /** What the port of Fabric Loader tells about a mod with. NeoForge lets no one edit it. */
    private static final String METADATA = "net/fabricmc/loader/impl/FMLModMetadata";

    private static final String TEXT = "Ljava/lang/String;";

    FabricIds() {}

    /** Called by the port. */
    public static String of(String id) {
        return Agent.plan().fabricIds().getOrDefault(id, id);
    }

    @Override
    public byte[] transform(ClassLoader loader, String name, Class<?> old, ProtectionDomain domain, byte[] bytes) {
        if (!METADATA.equals(name)) {
            return null;
        }
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(reader, 0);
        reader.accept(new Editor(writer), 0);
        return writer.toByteArray();
    }

    private static final class Editor extends ClassVisitor {
        Editor(ClassVisitor next) {
            super(Opcodes.ASM9, next);
        }

        @Override
        public MethodVisitor visitMethod(int access, String name, String type, String signature, String[] errors) {
            MethodVisitor next = super.visitMethod(access, name, type, signature, errors);
            if (!name.equals("getId")) {
                return next;
            }
            return new MethodVisitor(Opcodes.ASM9, next) {
                @Override
                public void visitInsn(int code) {
                    if (code == Opcodes.ARETURN) {
                        visitMethodInsn(
                                Opcodes.INVOKESTATIC,
                                "kubers/bridge/FabricIds",
                                "of",
                                "(" + TEXT + ")" + TEXT,
                                false);
                    }
                    super.visitInsn(code);
                }
            };
        }
    }
}
