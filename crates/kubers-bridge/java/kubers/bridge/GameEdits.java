package kubers.bridge;

import java.util.Map;
import java.util.Set;
import java.util.function.Consumer;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.JumpInsnNode;
import org.objectweb.asm.tree.LabelNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/** What has to change in the game and in NeoForge for Fabric's mods to feel at home. */
public final class GameEdits implements ClassProcessor {
    private static final String GAME = "net/minecraft/client/Minecraft";

    private static final String TAB = "net/minecraft/world/item/CreativeModeTab";

    private static final String INTERFACE = "net/minecraft/client/gui/render/GuiRenderer";

    private static final String CREATIVE = "net/minecraft/client/gui/screens/inventory/CreativeModeInventoryScreen";

    /** Holds what the edits call. */
    private static final String PARTS = "kubers/bridge/game/GameParts";

    private static final String SETTING = "net/neoforged/neoforge/common/ModConfigSpec$ConfigValue";

    private static final Map<String, Consumer<ClassNode>> EDITS = Map.of(
            GAME, GameEdits::startClients,
            TAB, GameEdits::restoreTab,
            INTERFACE, GameEdits::restoreRenderers,
            SETTING, GameEdits::answerEarly,
            CREATIVE, GameEdits::numberPages,
            "net/neoforged/neoforge/common/CommonHooks", GameEdits::allowEquality,
            "net/neoforged/neoforge/registries/RegisterEvent", GameEdits::openConstructor,
            "net/neoforged/neoforge/event/AddServerReloadListenersEvent", GameEdits::nameListeners,
            "net/neoforged/neoforge/client/event/AddClientReloadListenersEvent", GameEdits::nameListeners);

    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "game_edits");
    }

    /** Mods look for what is added here with mixins. */
    @Override
    public Set<ProcessorName> runsBefore() {
        return Set.of(ClassProcessorIds.MIXIN);
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        return !context.empty() && EDITS.containsKey(context.type().getInternalName());
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        EDITS.get(context.node().name).accept(context.node());
        // The only edit that adds a branch.
        return context.node().name.equals(SETTING) ? ComputeFlags.COMPUTE_FRAMES : ComputeFlags.COMPUTE_MAXS;
    }

    /**
     * Has the game start the client part of Fabric's mods where Fabric does: once the game can be
     * asked for, which NeoForge's mods come too early for, and before it makes anything of its own.
     */
    private static void startClients(ClassNode game) {
        String folder = "gameDirectory";
        String file = "Ljava/io/File;";
        InsnList constructor = method(game, "<init>").instructions;
        for (AbstractInsnNode instruction : constructor) {
            if (instruction instanceof FieldInsnNode field
                    && field.getOpcode() == Opcodes.PUTFIELD
                    && field.name.equals(folder)) {
                InsnList start = new InsnList();
                start.add(new VarInsnNode(Opcodes.ALOAD, 0));
                start.add(new FieldInsnNode(Opcodes.GETFIELD, GAME, folder, file));
                start.add(new VarInsnNode(Opcodes.ALOAD, 0));
                start.add(new MethodInsnNode(
                        Opcodes.INVOKESTATIC,
                        "net/fabricmc/loader/impl/game/minecraft/Hooks",
                        "startClient",
                        "(" + file + "Ljava/lang/Object;)V",
                        false));
                constructor.insert(field, start);
                return;
            }
        }
        throw new IllegalStateException("kubers does not know where this Minecraft starts Fabric's mods");
    }

    /**
     * NeoForge vouches for some of the game's classes that cannot be compared, and stops when they
     * can. Fabric's mods add that to a few of them, which does no harm.
     */
    private static void allowEquality(ClassNode hooks) {
        InsnList instructions = method(hooks, "markComponentClassAsValid").instructions;
        for (AbstractInsnNode instruction : instructions) {
            if (instruction instanceof MethodInsnNode call && call.name.equals("overridesEqualsAndHashCode")) {
                InsnList no = new InsnList();
                no.add(new InsnNode(Opcodes.POP));
                no.add(new InsnNode(Opcodes.ICONST_0));
                instructions.insert(call, no);
                instructions.remove(call);
                return;
            }
        }
    }

    /**
     * Gives creative tabs back the constructor that Minecraft makes them with, in place of which
     * NeoForge has one that takes a builder.
     */
    private static void restoreTab(ClassNode tab) {
        String row = "L" + TAB + "$Row;";
        String type = "L" + TAB + "$Type;";
        String name = "Lnet/minecraft/network/chat/Component;";
        String icon = "Ljava/util/function/Supplier;";
        String items = "L" + TAB + "$DisplayItemsGenerator;";
        String builder = TAB + "$Builder";
        MethodNode constructor = new MethodNode(
                Opcodes.ACC_PUBLIC, "<init>", "(" + row + "I" + type + name + icon + items + ")V", null, null);
        constructor.visitVarInsn(Opcodes.ALOAD, 0);
        constructor.visitTypeInsn(Opcodes.NEW, builder);
        constructor.visitInsn(Opcodes.DUP);
        constructor.visitVarInsn(Opcodes.ALOAD, 1);
        constructor.visitVarInsn(Opcodes.ILOAD, 2);
        constructor.visitMethodInsn(Opcodes.INVOKESPECIAL, builder, "<init>", "(" + row + "I)V", false);
        String[][] parts = {{"type", type}, {"title", name}, {"icon", icon}, {"displayItems", items}};
        for (int i = 0; i < parts.length; i++) {
            constructor.visitVarInsn(Opcodes.ALOAD, 3 + i);
            constructor.visitMethodInsn(
                    Opcodes.INVOKEVIRTUAL, builder, parts[i][0], "(" + parts[i][1] + ")L" + builder + ";", false);
        }
        constructor.visitMethodInsn(Opcodes.INVOKESPECIAL, TAB, "<init>", "(L" + builder + ";)V", false);
        constructor.visitInsn(Opcodes.RETURN);
        tab.methods.add(constructor);
    }

    /** Gives the interface back a map that mods read to make an interface of their own. */
    private static void restoreRenderers(ClassNode renderer) {
        String name = "pictureInPictureRenderers";
        String map = "Ljava/util/Map;";
        renderer.visitField(Opcodes.ACC_PRIVATE, name, map, null, null);
        InsnList constructor = method(renderer, "<init>").instructions;
        for (AbstractInsnNode instruction : constructor) {
            if (instruction.getOpcode() == Opcodes.RETURN) {
                InsnList fill = new InsnList();
                fill.add(new VarInsnNode(Opcodes.ALOAD, 0));
                // The last of what the constructor is given.
                fill.add(new VarInsnNode(Opcodes.ALOAD, 5));
                fill.add(new MethodInsnNode(
                        Opcodes.INVOKESTATIC,
                        PARTS,
                        "pictureRenderers",
                        "(Ljava/util/List;)" + map,
                        false));
                fill.add(new FieldInsnNode(Opcodes.PUTFIELD, INTERFACE, name, map));
                constructor.insertBefore(instruction, fill);
            }
        }
    }

    /**
     * Tells the number of the page that creative tabs are on. It is the one question of Fabric's API
     * about them that its port leaves without an answer, and asking it ends the game.
     */
    private static void numberPages(ClassNode screen) {
        String pages = "Ljava/util/List;";
        String page = "Lnet/neoforged/neoforge/client/gui/CreativeTabsScreenPage;";
        MethodNode number = new MethodNode(Opcodes.ACC_PUBLIC, "getCurrentPage", "()I", null, null);
        number.visitVarInsn(Opcodes.ALOAD, 0);
        number.visitFieldInsn(Opcodes.GETFIELD, CREATIVE, "pages", pages);
        number.visitVarInsn(Opcodes.ALOAD, 0);
        number.visitFieldInsn(Opcodes.GETFIELD, CREATIVE, "currentPage", page);
        number.visitMethodInsn(Opcodes.INVOKESTATIC, PARTS, "numberOf", "(" + pages + "Ljava/lang/Object;)I", false);
        number.visitInsn(Opcodes.IRETURN);
        screen.methods.add(number);
    }

    /** {@code GuestMods} gives a registry a second turn. */
    private static void openConstructor(ClassNode event) {
        method(event, "<init>").access = Opcodes.ACC_PUBLIC;
    }

    /** NeoForge stops when a mod adds a listener with a mixin, as Fabric's do. */
    private static void nameListeners(ClassNode event) {
        String name = "Lnet/minecraft/resources/Identifier;";
        String listener = "Lnet/minecraft/server/packs/resources/PreparableReloadListener;";
        InsnList instructions = method(event, "lookupName").instructions;
        for (AbstractInsnNode instruction : instructions) {
            if (instruction instanceof MethodInsnNode call && call.name.equals("getNameForClass")) {
                InsnList orOurs = new InsnList();
                orOurs.add(new VarInsnNode(Opcodes.ALOAD, 0));
                orOurs.add(new MethodInsnNode(
                        Opcodes.INVOKESTATIC, PARTS, "nameOf", "(" + name + listener + ")" + name, false));
                instructions.insert(call, orOurs);
                return;
            }
        }
    }

    /**
     * Recipes of Fabric's mods ask items what they can do before a world's settings are read, and
     * NeoForge's mods answer from those. Until then a setting is what it is by default. That is not
     * kept, so that the player's own choice counts from the moment it is known.
     */
    private static void answerEarly(ClassNode setting) {
        MethodNode get = method(setting, "get");
        for (AbstractInsnNode instruction : get.instructions) {
            if (instruction instanceof MethodInsnNode call && call.name.equals("getRaw")) {
                String settings = "Lnet/neoforged/neoforge/common/ModConfigSpec;";
                LabelNode known = new LabelNode();
                InsnList early = new InsnList();
                early.add(new VarInsnNode(Opcodes.ALOAD, 0));
                early.add(new FieldInsnNode(Opcodes.GETFIELD, SETTING, "spec", settings));
                early.add(new MethodInsnNode(Opcodes.INVOKESTATIC, PARTS, "isUnread", "(" + settings + ")Z", false));
                early.add(new JumpInsnNode(Opcodes.IFEQ, known));
                early.add(new VarInsnNode(Opcodes.ALOAD, 0));
                early.add(new MethodInsnNode(
                        Opcodes.INVOKEVIRTUAL, SETTING, "getDefault", "()Ljava/lang/Object;", false));
                early.add(new InsnNode(Opcodes.ARETURN));
                early.add(known);
                // Both what the value is stored in and what it is asked from are loaded before the call.
                get.instructions.insertBefore(call.getPrevious().getPrevious(), early);
                return;
            }
        }
    }

    private static MethodNode method(ClassNode type, String name) {
        for (MethodNode method : type.methods) {
            if (method.name.equals(name)) {
                return method;
            }
        }
        throw new IllegalStateException(type.name + " has no " + name);
    }
}
