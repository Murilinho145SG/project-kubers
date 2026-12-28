package kubers.screen;

import java.io.IOException;
import java.util.List;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/** Takes NeoForge's own marks off the title screen, and has kubers' list of mods in the menus. */
final class MenuEdit {
    static final String NOTES = "net/neoforged/neoforge/client/ClientHooks";
    static final String SCREEN = "net/minecraft/client/gui/screens/Screen";

    private static final String MENU = "net/minecraft/client/gui/screens/KubersMenu";
    private static final String NEOFORGE = "net/neoforged/fml/ModList.class";
    /** Java looks for those that one stands on, or hands on as something else, when it gets it. */
    private static final List<String> OURS = List.of(
            "KubersMod$Icon", "KubersMod", "KubersIcons", "KubersRow", "KubersRows", "KubersHead", "KubersText",
            "KubersMods", "KubersButton", "KubersMenu");

    private MenuEdit() {}

    /** Gives the edited class, or null when there is nothing to change. */
    static byte[] apply(String name, byte[] bytes, ClassLoader game) throws IOException {
        ClassReader reader = new ClassReader(bytes);
        ClassNode type = new ClassNode();
        reader.accept(type, 0);
        if (!(name.equals(NOTES) ? dropNotes(type) : placeButton(type, game))) {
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

    /** Has it called at the very end, for mods add their buttons once a screen is done with its own. */
    private static boolean placeButton(ClassNode type, ClassLoader game) throws IOException {
        byte[][] ours = new byte[OURS.size() + 1][];
        // The other one names classes that are not there.
        ours[0] = Ours.read(game.getResource(NEOFORGE) == null ? "KubersFromFabric" : "KubersFromNeoForge");
        for (int i = 1; i < ours.length; i++) {
            ours[i] = Ours.read(OURS.get(i - 1));
        }
        if (!Ours.bring(type, ours)) {
            return false;
        }
        for (MethodNode method : type.methods) {
            boolean isDone = method.name.equals("init") && method.desc.equals("(II)V")
                    || method.name.equals("rebuildWidgets") && method.desc.equals("()V");
            if (!isDone) {
                continue;
            }
            for (AbstractInsnNode each : method.instructions) {
                if (each.getOpcode() == Opcodes.RETURN) {
                    InsnList place = new InsnList();
                    place.add(new VarInsnNode(Opcodes.ALOAD, 0));
                    place.add(new MethodInsnNode(Opcodes.INVOKESTATIC, MENU, "place", "(L" + SCREEN + ";)V"));
                    method.instructions.insertBefore(each, place);
                }
            }
        }
        return true;
    }
}
