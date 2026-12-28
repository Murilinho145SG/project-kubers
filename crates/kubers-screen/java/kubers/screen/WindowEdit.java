package kubers.screen;

import java.io.IOException;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Shows kubers the game's window until 26.1. Since then it is opened by SDL, which is told in another
 * way what kubers wants of it: by {@code kubers-launch}.
 */
final class WindowEdit {
    static final String CLASS = "com/mojang/blaze3d/platform/Window";

    private static final String OURS = "com/mojang/blaze3d/platform/KubersWindow";
    private static final String GLFW = "org/lwjgl/glfw/GLFW";

    private WindowEdit() {}

    /** Gives the edited class, or null when there is nothing to change. */
    static byte[] apply(byte[] bytes) throws IOException {
        ClassReader reader = new ClassReader(bytes);
        ClassNode type = new ClassNode();
        reader.accept(type, 0);
        if (!isGlfws(type) || !tellOpened(type) || !Ours.bring(type, Ours.read("KubersWindow"))) {
            return null;
        }
        ClassWriter writer = new ClassWriter(reader, 0);
        type.accept(writer);
        return writer.toByteArray();
    }

    private static boolean isGlfws(ClassNode type) {
        for (MethodNode method : type.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (each instanceof MethodInsnNode call && call.owner.equals(GLFW)) {
                    return true;
                }
            }
        }
        return false;
    }

    private static boolean tellOpened(ClassNode type) {
        boolean found = false;
        for (MethodNode method : type.methods) {
            if (!method.name.equals("<init>")) {
                continue;
            }
            for (AbstractInsnNode each : method.instructions) {
                if (each.getOpcode() == Opcodes.PUTFIELD
                        && each instanceof FieldInsnNode field
                        && field.owner.equals(CLASS)
                        && field.name.equals("handle")
                        && field.desc.equals("J")) {
                    method.instructions.insertBefore(
                            field, new MethodInsnNode(Opcodes.INVOKESTATIC, OURS, "opened", "(J)J"));
                    found = true;
                }
            }
        }
        return found;
    }
}
