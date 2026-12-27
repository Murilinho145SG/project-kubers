package kubers.screen;

import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.commons.ClassRemapper;
import org.objectweb.asm.commons.SimpleRemapper;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/**
 * Has the game's loading screen draw kubers'. Only calls are replaced and added, so all else, such as
 * how it fades and when it ends, stays the game's.
 */
final class OverlayEdit {
    static final String CLASS = "net/minecraft/client/gui/screens/LoadingOverlay";

    private static final String DOOR = "kubers/screen/Door";
    private static final String OURS = "net/minecraft/client/gui/screens/KubersScreen";
    private static final String GRAPHICS = "net/minecraft/client/gui/GuiGraphicsExtractor";
    private static final String TEXTURES = "net/minecraft/client/renderer/texture/TextureManager";
    /** What our classes call the type that was renamed since. */
    private static final String PIPELINE = "com/mojang/blaze3d/pipeline/RenderPipeline";

    private final ClassNode screen = new ClassNode();
    private final List<MethodInsnNode> colors = new ArrayList<>();
    private final List<MethodInsnNode> logos = new ArrayList<>();
    private final List<MethodInsnNode> bars = new ArrayList<>();
    private final List<MethodInsnNode> textures = new ArrayList<>();

    private OverlayEdit(byte[] bytes) {
        new ClassReader(bytes).accept(screen, 0);
        for (MethodNode method : screen.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (each instanceof MethodInsnNode call) {
                    sort(call);
                }
            }
        }
    }

    /** Gives the edited class, or null when it is not as expected. */
    static byte[] apply(byte[] bytes) throws IOException {
        OverlayEdit edit = new OverlayEdit(bytes);
        if (edit.colors.isEmpty()) {
            return null;
        }
        if (edit.canDraw()) {
            edit.draw();
        }
        // Without the pictures, the game's logo at least is on the color of what came before.
        edit.colors.forEach(call -> replace(call, DOOR, "background"));

        ClassWriter writer = new ClassWriter(0);
        edit.screen.accept(writer);
        return writer.toByteArray();
    }

    private void sort(MethodInsnNode call) {
        if (call.owner.equals("java/util/function/IntSupplier")) {
            colors.add(call);
        } else if (call.owner.equals(GRAPHICS) && call.name.equals("blit") && call.desc.endsWith(";IIFFIIIIIII)V")) {
            logos.add(call);
        } else if (call.owner.equals(CLASS) && call.name.equals("extractProgressBar")) {
            bars.add(call);
        } else if (call.owner.equals(TEXTURES) && call.name.equals("registerAndLoad")) {
            textures.add(call);
        }
    }

    /** The logo comes in two halves. */
    private boolean canDraw() {
        return logos.size() == 2
                && logos.getFirst().desc.equals(logos.getLast().desc)
                && bars.size() == 1
                && bars.getFirst().desc.equals("(L" + GRAPHICS + ";IIIIF)V")
                && textures.size() == 1
                && method("registerTextures") != null
                && method("<clinit>") != null
                && screen.fields.stream().anyMatch(field -> field.name.equals("currentProgress"));
    }

    private void draw() throws IOException {
        String pipeline = Type.getArgumentTypes(logos.getFirst().desc)[0].getInternalName();
        Door.prepare(ours("KubersPicture", pipeline), ours("KubersScreen", pipeline));
        logos.forEach(call -> replace(call, OURS, "logo"));
        bars.forEach(call -> replace(call, OURS, "bar"));
        screen.fields.stream()
                .filter(field -> field.name.equals("currentProgress"))
                .forEach(field -> field.access &= ~Opcodes.ACC_PRIVATE);
        InsnList register = new InsnList();
        register.add(new VarInsnNode(Opcodes.ALOAD, 0));
        register.add(new MethodInsnNode(Opcodes.INVOKESTATIC, OURS, "register", "(L" + TEXTURES + ";)V"));
        method("registerTextures").instructions.insert(register);

        InsnList open = new InsnList();
        open.add(new MethodInsnNode(
                Opcodes.INVOKESTATIC,
                "java/lang/invoke/MethodHandles",
                "lookup",
                "()Ljava/lang/invoke/MethodHandles$Lookup;"));
        open.add(new MethodInsnNode(Opcodes.INVOKESTATIC, DOOR, "open", "(Ljava/lang/invoke/MethodHandles$Lookup;)V"));
        method("<clinit>").instructions.insert(open);
    }

    private MethodNode method(String name) {
        return screen.methods.stream()
                .filter(method -> method.name.equals(name))
                .findFirst()
                .orElse(null);
    }

    /** Has ours called instead, which gets the object as well as what was passed to it. */
    private static void replace(MethodInsnNode call, String owner, String name) {
        call.desc = "(L" + call.owner + ";" + call.desc.substring(1);
        call.setOpcode(Opcodes.INVOKESTATIC);
        call.owner = owner;
        call.name = name;
        call.itf = false;
    }

    // The way that took its place is not in the ASM that NeoForge has.
    @SuppressWarnings("deprecation")
    private static byte[] ours(String name, String pipeline) throws IOException {
        try (InputStream stream = OverlayEdit.class.getResourceAsStream("game/" + name)) {
            ClassWriter writer = new ClassWriter(0);
            new ClassReader(stream).accept(new ClassRemapper(writer, new SimpleRemapper(PIPELINE, pipeline)), 0);
            return writer.toByteArray();
        }
    }
}
