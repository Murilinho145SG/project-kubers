package kubers.screen;

import java.io.IOException;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/** Takes NeoForge's own marks off the title screen, and puts kubers' logo where its fox was. */
final class MenuEdit {
    static final String NOTES = "net/neoforged/neoforge/client/ClientHooks";
    static final String BUTTON = "net/neoforged/neoforge/client/gui/widget/ModsButton";

    private static final String LOGO = "net/neoforged/neoforge/client/gui/widget/KubersLogo";
    private static final String SPRITES = "net/minecraft/client/gui/components/ScaledWidgetSprites";

    private MenuEdit() {}

    /** Gives the edited class, or null when there is nothing to change. */
    static byte[] apply(String name, byte[] bytes) throws IOException {
        ClassReader reader = new ClassReader(bytes);
        ClassNode type = new ClassNode();
        reader.accept(type, 0);
        if (!(name.equals(NOTES) ? dropNotes(type) : drawLogo(type))) {
            return null;
        }
        ClassWriter writer = new ClassWriter(reader, 0);
        type.accept(writer);
        return writer.toByteArray();
    }

    /**
     * That NeoForge is a beta, or that there is a newer one, is nothing that the player could do
     * anything about: kubers chooses it.
     */
    private static boolean dropNotes(ClassNode type) {
        boolean found = false;
        for (MethodNode method : type.methods) {
            if (method.name.equals("renderMainMenu") && method.desc.endsWith(")V")) {
                method.instructions.clear();
                method.tryCatchBlocks.clear();
                method.localVariables = null;
                method.instructions.add(new InsnNode(Opcodes.RETURN));
                found = true;
            }
        }
        return found;
    }

    /** The button of some versions has only a word on it, and stays. */
    private static boolean drawLogo(ClassNode type) throws IOException {
        String theirs = "(Lnet/minecraft/client/gui/components/AbstractWidget;"
                + "Lnet/minecraft/client/gui/GuiGraphicsExtractor;)V";
        boolean found = false;
        for (MethodNode method : type.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (each instanceof MethodInsnNode call
                        && call.owner.equals(SPRITES)
                        && call.name.equals("extractCenteredSprite")
                        && call.desc.equals(theirs)) {
                    Ours.callInstead(call, LOGO, "draw");
                    found = true;
                }
            }
        }
        return found && Ours.bring(type, Ours.read("KubersLogo"));
    }
}
