package kubers.skins.edit;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Label;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/**
 * Has the game find a skin for the player where Mojang gave them none.
 *
 * <p>The edit is made to Mojang's library for accounts, whose names are the same with every version
 * of the game and every loader. What it calls is added to the same class, so that nothing of kubers
 * has to be seen from there.
 */
public final class SkinEdit implements ClassFileTransformer {
    private static final String LIBRARY = "com/mojang/authlib/";
    private static final String PROFILE = "com/mojang/authlib/GameProfile";
    private static final String PROPERTY = "com/mojang/authlib/properties/Property";
    private static final String STRING = "java/lang/String";

    /** What the game asks for the textures of any player. */
    private static final String ASKED = "getPackedTextures";

    private static final String ASKED_TYPE = "(L" + PROFILE + ";)L" + PROPERTY + ";";
    private static final String OWN = "kubers$orOwn";
    private static final String OWN_TYPE = "(L" + PROPERTY + ";L" + PROFILE + ";)L" + PROPERTY + ";";

    private final String player;
    private final String textures;

    public SkinEdit(String player, String textures) {
        this.player = player;
        this.textures = textures;
    }

    @Override
    public byte[] transform(
            ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
        // The class has had several names, but always this end.
        if (name == null || !name.startsWith(LIBRARY) || !name.endsWith("SessionService")) {
            return null;
        }
        try {
            ClassReader reader = new ClassReader(bytes);
            if ((reader.getAccess() & Opcodes.ACC_INTERFACE) != 0) {
                return null;
            }
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            Edit edit = new Edit(writer, name);
            reader.accept(edit, 0);
            return edit.isMade ? writer.toByteArray() : null;
        } catch (Throwable error) {
            System.err.println("kubers: left " + name + " as it was: " + error);
            return null;
        }
    }

    private final class Edit extends ClassVisitor {
        private final String type;
        private boolean isMade;

        Edit(ClassVisitor next, String type) {
            super(Opcodes.ASM9, next);
            this.type = type;
        }

        @Override
        public MethodVisitor visitMethod(
                int access, String name, String descriptor, String signature, String[] thrown) {
            MethodVisitor code = super.visitMethod(access, name, descriptor, signature, thrown);
            if (!name.equals(ASKED) || !descriptor.equals(ASKED_TYPE)) {
                return code;
            }
            isMade = true;
            return new MethodVisitor(Opcodes.ASM9, code) {
                @Override
                public void visitInsn(int opcode) {
                    if (opcode == Opcodes.ARETURN) {
                        visitVarInsn(Opcodes.ALOAD, 1);
                        visitMethodInsn(Opcodes.INVOKESTATIC, type, OWN, OWN_TYPE, false);
                    }
                    super.visitInsn(opcode);
                }
            };
        }

        @Override
        public void visitEnd() {
            if (isMade) {
                writeOwn();
            }
            super.visitEnd();
        }

        /** Gives what was found, or the player's own skin if it is about them and there is none. */
        private void writeOwn() {
            int access = Opcodes.ACC_PRIVATE | Opcodes.ACC_STATIC | Opcodes.ACC_SYNTHETIC;
            MethodVisitor code = super.visitMethod(access, OWN, OWN_TYPE, null, null);
            Label found = new Label();
            code.visitCode();
            code.visitVarInsn(Opcodes.ALOAD, 0);
            code.visitJumpInsn(Opcodes.IFNONNULL, found);
            // The method that gives the UUID has changed its name, but it was always in the text.
            code.visitVarInsn(Opcodes.ALOAD, 1);
            code.visitMethodInsn(
                    Opcodes.INVOKESTATIC, STRING, "valueOf", "(Ljava/lang/Object;)L" + STRING + ";", false);
            code.visitLdcInsn(player);
            code.visitMethodInsn(
                    Opcodes.INVOKEVIRTUAL, STRING, "contains", "(Ljava/lang/CharSequence;)Z", false);
            code.visitJumpInsn(Opcodes.IFEQ, found);
            code.visitTypeInsn(Opcodes.NEW, PROPERTY);
            code.visitInsn(Opcodes.DUP);
            code.visitLdcInsn("textures");
            code.visitLdcInsn(textures);
            code.visitMethodInsn(
                    Opcodes.INVOKESPECIAL, PROPERTY, "<init>", "(L" + STRING + ";L" + STRING + ";)V", false);
            code.visitInsn(Opcodes.ARETURN);
            code.visitLabel(found);
            code.visitFrame(Opcodes.F_SAME, 0, null, 0, null);
            code.visitVarInsn(Opcodes.ALOAD, 0);
            code.visitInsn(Opcodes.ARETURN);
            code.visitMaxs(0, 0);
            code.visitEnd();
        }
    }
}
