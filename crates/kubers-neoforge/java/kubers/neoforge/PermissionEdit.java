package kubers.neoforge;

import java.util.ArrayList;
import java.util.List;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Handle;
import org.objectweb.asm.Label;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InvokeDynamicInsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Since 26.4.1.4, NeoForge asks mods for permissions of whatever has some, and no longer only of
 * players. The lambdas of older mods still take a player, so each gets one in front of it that
 * finds the player, or gives none, as there was for players who are not there.
 */
final class PermissionEdit {
    static final String RESOLVER =
            "net/neoforged/neoforge/server/permission/nodes/PermissionNode$PermissionResolver";

    private static final String PLAYER = "Lnet/minecraft/server/level/ServerPlayer;";
    private static final String SUPPLIER = "net/minecraft/server/permissions/PermissionSetSupplier";
    private static final String REST =
            "Ljava/util/UUID;[Lnet/neoforged/neoforge/server/permission/nodes/PermissionDynamicContext;";
    private static final String OLD = "(" + PLAYER + REST + ")Ljava/lang/Object;";
    private static final String NEW = "(L" + SUPPLIER + ";" + REST + ")Ljava/lang/Object;";

    private static final String FIND_PLAYER = "kubers$player";

    private PermissionEdit() {}

    /**
     * @param bytes a class that has to do with permissions
     * @param resolver what NeoForge has mods implement
     * @return nothing if the class is fine as it is
     */
    static byte[] apply(byte[] bytes, byte[] resolver) {
        ClassNode asked = new ClassNode();
        new ClassReader(resolver).accept(asked, ClassReader.SKIP_CODE);
        if (asked.methods.stream().noneMatch(each -> each.name.equals("resolve") && each.desc.equals(NEW))) {
            return null;
        }
        ClassReader reader = new ClassReader(bytes);
        ClassNode type = new ClassNode();
        reader.accept(type, 0);
        List<InvokeDynamicInsnNode> old = new ArrayList<>();
        for (MethodNode method : type.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (each instanceof InvokeDynamicInsnNode lambda && isOld(lambda)) {
                    old.add(lambda);
                }
            }
        }
        if (old.isEmpty()) {
            return null;
        }
        for (InvokeDynamicInsnNode lambda : old) {
            Handle inFront = putInFront(type, lambda);
            lambda.bsmArgs[0] = Type.getMethodType(NEW);
            lambda.bsmArgs[1] = inFront;
            lambda.bsmArgs[2] = Type.getMethodType(NEW);
        }
        addFindPlayer(type);
        ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
        type.accept(writer);
        return writer.toByteArray();
    }

    private static boolean isOld(InvokeDynamicInsnNode lambda) {
        return lambda.bsm.getOwner().equals("java/lang/invoke/LambdaMetafactory")
                && lambda.name.equals("resolve")
                && Type.getReturnType(lambda.desc).getInternalName().equals(RESOLVER)
                && lambda.bsmArgs[0].equals(Type.getMethodType(OLD))
                && lambda.bsmArgs[1] instanceof Handle own
                && own.getTag() != Opcodes.H_NEWINVOKESPECIAL
                && own.getDesc().contains(PLAYER + REST + ")L");
    }

    /** Adds the method that is called in place of what the lambda calls, and calls that. */
    private static Handle putInFront(ClassNode type, InvokeDynamicInsnNode lambda) {
        Handle own = (Handle) lambda.bsmArgs[1];
        Type[] taken = Type.getArgumentTypes(lambda.desc);
        StringBuilder desc = new StringBuilder("(");
        for (Type each : taken) {
            desc.append(each.getDescriptor());
        }
        desc.append(NEW.substring(1));
        String name = "kubers$resolve$" + type.methods.size();
        MethodVisitor code = type.visitMethod(
                Opcodes.ACC_PRIVATE | Opcodes.ACC_STATIC | Opcodes.ACC_SYNTHETIC, name, desc.toString(), null, null);
        code.visitCode();
        int at = 0;
        for (Type each : taken) {
            code.visitVarInsn(each.getOpcode(Opcodes.ILOAD), at);
            at += each.getSize();
        }
        code.visitVarInsn(Opcodes.ALOAD, at);
        code.visitMethodInsn(
                Opcodes.INVOKESTATIC, type.name, FIND_PLAYER, "(L" + SUPPLIER + ";)" + PLAYER, isInterface(type));
        code.visitVarInsn(Opcodes.ALOAD, at + 1);
        code.visitVarInsn(Opcodes.ALOAD, at + 2);
        int call = switch (own.getTag()) {
            case Opcodes.H_INVOKESTATIC -> Opcodes.INVOKESTATIC;
            case Opcodes.H_INVOKESPECIAL -> Opcodes.INVOKESPECIAL;
            case Opcodes.H_INVOKEINTERFACE -> Opcodes.INVOKEINTERFACE;
            default -> Opcodes.INVOKEVIRTUAL;
        };
        code.visitMethodInsn(call, own.getOwner(), own.getName(), own.getDesc(), own.isInterface());
        code.visitInsn(Opcodes.ARETURN);
        code.visitMaxs(0, 0);
        code.visitEnd();
        return new Handle(Opcodes.H_INVOKESTATIC, type.name, name, desc.toString(), isInterface(type));
    }

    private static void addFindPlayer(ClassNode type) {
        MethodVisitor code = type.visitMethod(
                Opcodes.ACC_PRIVATE | Opcodes.ACC_STATIC | Opcodes.ACC_SYNTHETIC,
                FIND_PLAYER,
                "(L" + SUPPLIER + ";)" + PLAYER,
                null,
                null);
        Label nobody = new Label();
        code.visitCode();
        code.visitVarInsn(Opcodes.ALOAD, 0);
        code.visitJumpInsn(Opcodes.IFNULL, nobody);
        code.visitVarInsn(Opcodes.ALOAD, 0);
        code.visitMethodInsn(Opcodes.INVOKEINTERFACE, SUPPLIER, "player", "()" + PLAYER, true);
        code.visitInsn(Opcodes.ARETURN);
        code.visitLabel(nobody);
        code.visitFrame(Opcodes.F_SAME, 0, null, 0, null);
        code.visitInsn(Opcodes.ACONST_NULL);
        code.visitInsn(Opcodes.ARETURN);
        code.visitMaxs(0, 0);
        code.visitEnd();
    }

    private static boolean isInterface(ClassNode type) {
        return (type.access & Opcodes.ACC_INTERFACE) != 0;
    }
}
