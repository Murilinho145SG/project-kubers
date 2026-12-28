package kubers.screen;

import java.io.IOException;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.commons.ClassRemapper;
import org.objectweb.asm.commons.SimpleRemapper;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.LdcInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/**
 * Has the game's loading screen draw kubers', and fade faster. Only calls and one number are replaced
 * and added, so all else, such as when it starts to fade, stays the game's.
 */
final class OverlayEdit {
    static final String CLASS = "net/minecraft/client/gui/screens/LoadingOverlay";

    private static final String DOOR = "kubers/screen/Door";
    private static final String PACKAGE = "net/minecraft/client/gui/screens/";
    private static final String OURS = PACKAGE + "KubersScreen";
    private static final String GRAPHICS = "net/minecraft/client/gui/GuiGraphicsExtractor";
    private static final String TEXTURES = "net/minecraft/client/renderer/texture/TextureManager";
    /** What our classes call the type that was renamed since. */
    private static final String PIPELINE = "com/mojang/blaze3d/pipeline/RenderPipeline";
    /** What took its place in 26.4. */
    private static final String GUI_PIPELINE = "net/minecraft/client/gui/GuiPipeline";
    private static final String PIPELINES = "net/minecraft/client/renderer/RenderPipelines";
    /** What gives the game our pictures, by the way in which it takes them. */
    private static final Map<String, String> REGISTER =
            Map.of("registerAndLoad", "KubersPicture", "registerProvider", "KubersPictures");

    /**
     * The milliseconds for each of the two halves in which the screen fades. Until both are over, the
     * title takes no clicks, though all is loaded.
     */
    private static final Float FADE = 1000f;

    private static final Float SHORT_FADE = 250f;

    private final ClassNode screen = new ClassNode();
    private final List<MethodInsnNode> colors = new ArrayList<>();
    private final List<MethodInsnNode> logos = new ArrayList<>();
    private final List<MethodInsnNode> bars = new ArrayList<>();
    private final List<MethodInsnNode> textures = new ArrayList<>();
    private final List<LdcInsnNode> fades = new ArrayList<>();

    private OverlayEdit(byte[] bytes) {
        new ClassReader(bytes).accept(screen, 0);
        for (MethodNode method : screen.methods) {
            for (AbstractInsnNode each : method.instructions) {
                if (each instanceof MethodInsnNode call) {
                    sort(call);
                } else if (each instanceof LdcInsnNode number && FADE.equals(number.cst)) {
                    fades.add(number);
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
        if (edit.fades.size() == 1) {
            edit.fades.getFirst().cst = SHORT_FADE;
        }
        // Without the pictures, the game's logo at least is on the color of what came before.
        edit.colors.forEach(call -> Ours.callInstead(call, DOOR, "background"));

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
        } else if (call.owner.equals(TEXTURES) && REGISTER.containsKey(call.name)) {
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
        String pictures = REGISTER.get(textures.getFirst().name);
        Ours.bring(screen, ours(pictures, pipeline), ours("KubersScreen", pipeline));
        logos.forEach(call -> Ours.callInstead(call, OURS, "logo"));
        bars.forEach(call -> Ours.callInstead(call, OURS, "bar"));
        screen.fields.stream()
                .filter(field -> field.name.equals("currentProgress"))
                .forEach(field -> field.access &= ~Opcodes.ACC_PRIVATE);
        InsnList register = new InsnList();
        register.add(new VarInsnNode(Opcodes.ALOAD, 0));
        register.add(new MethodInsnNode(Opcodes.INVOKESTATIC, PACKAGE + pictures, "register", "(L" + TEXTURES + ";)V"));
        method("registerTextures").instructions.insert(register);
    }

    private MethodNode method(String name) {
        return screen.methods.stream()
                .filter(method -> method.name.equals(name))
                .findFirst()
                .orElse(null);
    }

    // The way that took its place is not in the ASM that NeoForge has.
    @SuppressWarnings("deprecation")
    private static byte[] ours(String name, String pipeline) throws IOException {
        Map<String, String> names = new HashMap<>(Map.of(PIPELINE, pipeline));
        if (pipeline.equals(GUI_PIPELINE)) {
            // Its kinds are among its own fields.
            names.put(PIPELINES, pipeline);
            names.put(PIPELINES + ".GUI_TEXTURED", "TEXTURED");
        }
        ClassWriter writer = new ClassWriter(0);
        new ClassReader(Ours.read(name)).accept(new ClassRemapper(writer, new SimpleRemapper(names)), 0);
        return writer.toByteArray();
    }
}
