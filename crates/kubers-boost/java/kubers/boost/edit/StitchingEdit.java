package kubers.boost.edit;

import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/**
 * Has each part of a sheet of textures remember what it had no room for.
 *
 * <p>{@code add} first looks at what the part holds, and gives false when that is not null. So the
 * look is made to see something in a part that would refuse, too.
 */
final class StitchingEdit extends ClassVisitor {
    static final String REGION = "net/minecraft/client/renderer/texture/Stitcher$Region";
    private static final String TEXTURE = "net/minecraft/client/renderer/texture/Stitcher$Holder";
    private static final String REFUSED = "kubers$refused";

    StitchingEdit(ClassVisitor next) {
        super(Opcodes.ASM9, next);
    }

    static boolean fits(ClassOutline outline) {
        return outline.readsOnce("add", REGION, "holder")
                && outline.readsOnce("add", TEXTURE, "width")
                && outline.readsOnce("add", TEXTURE, "height");
    }

    @Override
    public MethodVisitor visitMethod(
            int access, String name, String descriptor, String signature, String[] exceptions) {
        MethodVisitor code = super.visitMethod(access, name, descriptor, signature, exceptions);
        return name.equals("add") ? new Add(code) : code;
    }

    @Override
    public void visitEnd() {
        super.visitField(Opcodes.ACC_PRIVATE | Opcodes.ACC_SYNTHETIC, REFUSED, "J", null, null)
                .visitEnd();
        super.visitEnd();
    }

    private static final class Add extends MethodVisitor {
        private boolean refusing;

        Add(MethodVisitor code) {
            super(Opcodes.ASM9, code);
        }

        @Override
        public void visitFieldInsn(int opcode, String owner, String name, String descriptor) {
            super.visitFieldInsn(opcode, owner, name, descriptor);
            refusing = false;
            if (opcode == Opcodes.GETFIELD && owner.equals(REGION) && name.equals("holder")) {
                mv.visitVarInsn(Opcodes.ALOAD, 0);
                mv.visitFieldInsn(Opcodes.GETFIELD, REGION, REFUSED, "J");
                size();
                helper("taken", "(Ljava/lang/Object;JII)Ljava/lang/Object;");
            }
        }

        @Override
        public void visitInsn(int opcode) {
            if (opcode == Opcodes.IRETURN && refusing) {
                mv.visitVarInsn(Opcodes.ALOAD, 0);
                size();
                helper("size", "(II)J");
                mv.visitFieldInsn(Opcodes.PUTFIELD, REGION, REFUSED, "J");
            }
            refusing = opcode == Opcodes.ICONST_0;
            super.visitInsn(opcode);
        }

        /** The size of the texture that looks for a place. */
        private void size() {
            for (String side : new String[] {"width", "height"}) {
                mv.visitVarInsn(Opcodes.ALOAD, 1);
                mv.visitFieldInsn(Opcodes.GETFIELD, TEXTURE, side, "I");
            }
        }

        private void helper(String name, String descriptor) {
            mv.visitMethodInsn(Opcodes.INVOKESTATIC, "kubers/boost/Stitching", name, descriptor, false);
        }
    }
}
