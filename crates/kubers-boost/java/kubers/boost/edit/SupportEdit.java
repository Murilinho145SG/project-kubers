package kubers.boost.edit;

import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.Label;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/**
 * Has a block state's support shape worked out once instead of 18 times. See {@code SupportShape}.
 */
final class SupportEdit {
    static final String STATE = "net/minecraft/world/level/block/state/BlockBehaviour$BlockStateBase";
    static final String CACHE = STATE + "$Cache";
    private static final String SUPPORT_TYPE = "net/minecraft/world/level/block/SupportType";
    private static final String GET_SHAPE = "getBlockSupportShape";
    private static final String OBJECT = "Ljava/lang/Object;";

    private SupportEdit() {}

    static boolean fitsCache(ClassOutline outline) {
        return outline.callsOnce("<init>", SUPPORT_TYPE, "isSupporting");
    }

    static boolean fitsState(ClassOutline outline) {
        return outline.callsOnce(GET_SHAPE, "net/minecraft/world/level/block/Block", GET_SHAPE);
    }

    /** Says which state it is about, as the first thing after the call of {@code super}. */
    static ClassVisitor inCache(ClassVisitor next) {
        return new OneMethod(next, "<init>") {
            @Override
            MethodVisitor edit(MethodVisitor code) {
                return new MethodVisitor(Opcodes.ASM9, code) {
                    private boolean begun;

                    @Override
                    public void visitMethodInsn(
                            int opcode, String owner, String name, String descriptor, boolean isInterface) {
                        super.visitMethodInsn(opcode, owner, name, descriptor, isInterface);
                        if (!begun && opcode == Opcodes.INVOKESPECIAL && name.equals("<init>")) {
                            begun = true;
                            mv.visitVarInsn(Opcodes.ALOAD, 1);
                            helper(mv, "begin", "(" + OBJECT + ")V");
                        }
                    }

                    @Override
                    public void visitInsn(int opcode) {
                        if (opcode == Opcodes.RETURN) {
                            helper(mv, "end", "()V");
                        }
                        super.visitInsn(opcode);
                    }
                };
            }
        };
    }

    /** Looks for the shape first, and keeps the one found otherwise. */
    static ClassVisitor inState(ClassVisitor next) {
        return new OneMethod(next, GET_SHAPE) {
            @Override
            MethodVisitor edit(MethodVisitor code) {
                return new MethodVisitor(Opcodes.ASM9, code) {
                    @Override
                    public void visitCode() {
                        super.visitCode();
                        Label unknown = new Label();
                        question();
                        helper(mv, "known", "(" + OBJECT + OBJECT + OBJECT + ")" + OBJECT);
                        mv.visitInsn(Opcodes.DUP);
                        mv.visitJumpInsn(Opcodes.IFNULL, unknown);
                        mv.visitTypeInsn(Opcodes.CHECKCAST, "net/minecraft/world/phys/shapes/VoxelShape");
                        mv.visitInsn(Opcodes.ARETURN);
                        mv.visitLabel(unknown);
                        mv.visitFrame(Opcodes.F_SAME1, 0, null, 1, new Object[] {"java/lang/Object"});
                        mv.visitInsn(Opcodes.POP);
                    }

                    @Override
                    public void visitInsn(int opcode) {
                        if (opcode == Opcodes.ARETURN) {
                            mv.visitInsn(Opcodes.DUP);
                            question();
                            helper(mv, "found", "(" + OBJECT + OBJECT + OBJECT + OBJECT + ")V");
                        }
                        super.visitInsn(opcode);
                    }

                    /** The state, and the world and the place that it is asked about. */
                    private void question() {
                        for (int variable = 0; variable < 3; variable++) {
                            mv.visitVarInsn(Opcodes.ALOAD, variable);
                        }
                    }
                };
            }
        };
    }

    private static void helper(MethodVisitor code, String name, String descriptor) {
        code.visitMethodInsn(Opcodes.INVOKESTATIC, "kubers/boost/SupportShape", name, descriptor, false);
    }

    private abstract static class OneMethod extends ClassVisitor {
        private final String method;

        OneMethod(ClassVisitor next, String method) {
            super(Opcodes.ASM9, next);
            this.method = method;
        }

        abstract MethodVisitor edit(MethodVisitor code);

        @Override
        public MethodVisitor visitMethod(
                int access, String name, String descriptor, String signature, String[] exceptions) {
            MethodVisitor code = super.visitMethod(access, name, descriptor, signature, exceptions);
            return name.equals(method) ? edit(code) : code;
        }
    }
}
