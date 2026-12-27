package kubers.screen;

import java.util.Map;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InvokeDynamicInsnNode;
import org.objectweb.asm.tree.LdcInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Has the game say that it runs with kubers: in the window's title, on the title screen and in what
 * F3 shows. Texts that are not where they are expected stay as they are.
 */
final class NameEdit {
    static final String WINDOW = "net/neoforged/fml/earlydisplay/DisplayWindow";
    static final String GAME = "net/minecraft/client/Minecraft";
    static final String TITLE_SCREEN = "net/minecraft/client/gui/screens/TitleScreen";
    static final String NEOFORGE = "net/neoforged/neoforge/internal/BrandingControl";

    /** Where Java puts a value into a text. */
    private static final String VALUE = "\u0001";

    private NameEdit() {}

    static byte[] apply(String name, byte[] bytes, String version) {
        ClassReader reader = new ClassReader(bytes);
        ClassNode type = new ClassNode();
        reader.accept(type, 0);
        switch (name) {
            case WINDOW -> replace(type, Map.of("Minecraft: NeoForge Loading...", "Minecraft: kubers"));
            case GAME -> nameWindow(type);
            case TITLE_SCREEN -> nameVersion(type, version);
            case NEOFORGE -> {
                tellVersion(type, version);
                // The rest of it is how servers know which mods there may be.
                replace(type, Map.of("NeoForge " + VALUE, "kubers " + VALUE, "neoforge", "kubers,neoforge"));
            }
            default -> throw new IllegalArgumentException(name);
        }
        ClassWriter writer = new ClassWriter(reader, 0);
        type.accept(writer);
        return writer.toByteArray();
    }

    private static void nameWindow(ClassNode type) {
        for (MethodNode method : type.methods) {
            // The game itself has only an asterisk for mods.
            if (method.name.equals("createTitle") && !replace(method, Map.of("NeoForge", "kubers"))) {
                replace(method, Map.of("Minecraft", "Minecraft kubers"));
            }
        }
    }

    /** With NeoForge the screen asks that for the lines instead. */
    private static void nameVersion(ClassNode type, String version) {
        for (MethodNode method : type.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (each instanceof MethodInsnNode call && call.owner.equals(NEOFORGE)) {
                    return;
                }
            }
        }
        String line = "Minecraft " + VALUE;
        replace(type, Map.of(line, line + " \u00b7 kubers " + version));
    }

    private static void tellVersion(ClassNode type, String version) {
        for (MethodNode method : type.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (method.name.equals("computeBranding")
                        && each instanceof MethodInsnNode call
                        && call.name.equals("getVersion")
                        && call.desc.equals("()Ljava/lang/String;")) {
                    method.instructions.set(call, new LdcInsnNode(version));
                }
            }
        }
    }

    private static void replace(ClassNode type, Map<String, String> texts) {
        type.methods.forEach(method -> replace(method, texts));
    }

    /** Tells whether there was anything to replace. */
    private static boolean replace(MethodNode method, Map<String, String> texts) {
        boolean found = false;
        for (AbstractInsnNode each : method.instructions) {
            if (each instanceof LdcInsnNode text && text.cst instanceof String from && texts.containsKey(from)) {
                text.cst = texts.get(from);
                found = true;
            } else if (each instanceof InvokeDynamicInsnNode join
                    && join.name.equals("makeConcatWithConstants")
                    && texts.containsKey((String) join.bsmArgs[0])) {
                join.bsmArgs[0] = texts.get((String) join.bsmArgs[0]);
                found = true;
            }
        }
        return found;
    }
}
