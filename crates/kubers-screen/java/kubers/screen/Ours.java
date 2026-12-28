package kubers.screen;

import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/** Puts classes of kubers' beside those of the game or of NeoForge, and has them called. */
final class Ours {
    private static final String DOOR = "kubers/screen/Door";

    private Ours() {}

    /** Reads one of the classes that go into the game. */
    static byte[] read(String name) throws IOException {
        try (InputStream stream = Ours.class.getResourceAsStream("game/" + name)) {
            if (stream == null) {
                throw new FileNotFoundException(name);
            }
            return stream.readAllBytes();
        }
    }

    /**
     * Has classes put into the package of one before anything else of it runs. Tells whether that
     * can be done.
     */
    static boolean bring(ClassNode type, byte[]... classes) {
        for (MethodNode method : type.methods) {
            if (method.name.equals("<clinit>")) {
                Door.prepare(type.name.replace('/', '.'), classes);
                InsnList open = new InsnList();
                open.add(new MethodInsnNode(
                        Opcodes.INVOKESTATIC,
                        "java/lang/invoke/MethodHandles",
                        "lookup",
                        "()Ljava/lang/invoke/MethodHandles$Lookup;"));
                open.add(new MethodInsnNode(
                        Opcodes.INVOKESTATIC, DOOR, "open", "(Ljava/lang/invoke/MethodHandles$Lookup;)V"));
                method.instructions.insert(open);
                method.maxStack = Math.max(method.maxStack, 1);
                return true;
            }
        }
        return false;
    }

    /** Has a method of ours called, which gets the object as well as what was passed to it. */
    static void callInstead(MethodInsnNode call, String owner, String name) {
        call.desc = "(L" + call.owner + ";" + call.desc.substring(1);
        call.setOpcode(Opcodes.INVOKESTATIC);
        call.owner = owner;
        call.name = name;
        call.itf = false;
    }
}
