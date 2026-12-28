package kubers.bridge;

import java.util.List;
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
import org.objectweb.asm.tree.FieldNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.JumpInsnNode;
import org.objectweb.asm.tree.LabelNode;
import org.objectweb.asm.tree.LookupSwitchInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.TryCatchBlockNode;
import org.objectweb.asm.tree.TypeInsnNode;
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

    /** Changes the game's files as they are read, which mods bring along for that. */
    private static final String MIXSON = "net/ramixin/mixson/Mixson";

    private static final String NETWORK = "net/neoforged/neoforge/network/registration/NetworkRegistry";

    private static final Map<String, Consumer<ClassNode>> EDITS = Map.ofEntries(
            Map.entry(GAME, GameEdits::startClients),
            Map.entry(TAB, GameEdits::restoreTab),
            Map.entry(INTERFACE, GameEdits::restoreRenderers),
            Map.entry(SETTING, GameEdits::answerEarly),
            Map.entry(CREATIVE, GameEdits::numberPages),
            Map.entry("net/neoforged/neoforge/common/CommonHooks", GameEdits::allowEquality),
            Map.entry("net/neoforged/neoforge/registries/RegisterEvent", GameEdits::openConstructor),
            Map.entry("net/neoforged/neoforge/event/AddServerReloadListenersEvent", GameEdits::nameListeners),
            Map.entry("net/neoforged/neoforge/client/event/AddClientReloadListenersEvent", GameEdits::nameListeners),
            Map.entry("net/neoforged/neoforge/registries/RegistryManager", GameEdits::allowLateRegistries),
            Map.entry(NETWORK, GameEdits::allowUnknownPackets),
            Map.entry("net/minecraft/server/players/PlayerList", GameEdits::sendRecipesFirst),
            Map.entry("net/neoforged/neoforge/common/extensions/IEntityExtension", GameEdits::allowOwnParts),
            Map.entry("net/minecraft/server/packs/repository/PackRepository", GameEdits::allowMoreSources),
            Map.entry(MIXSON, GameEdits::allowFailure),
            Map.entry(MIXSON + "Runtime", GameEdits::noteFailure),
            Map.entry("net/minecraft/world/entity/ai/village/poi/PoiTypes", GameEdits::allowSamePoint));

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
        // These add a branch, or change what is caught.
        return Set.of(SETTING, MIXSON).contains(context.node().name)
                ? ComputeFlags.COMPUTE_FRAMES
                : ComputeFlags.COMPUTE_MAXS;
    }

    /**
     * Has the game start the client part of Fabric's mods where Fabric does: right before it asks
     * for its thread. By then mods can ask who plays, and the game has made little of its own.
     */
    private static void startClients(ClassNode game) {
        String folder = "gameDirectory";
        String file = "Ljava/io/File;";
        InsnList constructor = method(game, "<init>").instructions;
        for (AbstractInsnNode instruction : constructor) {
            if (instruction instanceof MethodInsnNode call && call.name.equals("currentThread")) {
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
                constructor.insertBefore(call, start);
                return;
            }
        }
        throw new IllegalStateException("kubers does not know where this Minecraft starts Fabric's mods");
    }

    /**
     * NeoForge wants to hear of new registries early, and only to check that they come. Fabric's
     * mods make theirs when they start, along with what goes in them.
     */
    private static void allowLateRegistries(ClassNode registries) {
        MethodNode check = method(registries, "trackModdedRegistry");
        check.instructions.clear();
        check.localVariables = null;
        check.instructions.add(new InsnNode(Opcodes.RETURN));
    }

    /**
     * NeoForge describes armor in another way than the game, and a mod that is to change it finds
     * nothing it knows. Mixson handles that, but only when reading failed.
     */
    private static void allowFailure(ClassNode mixson) {
        for (TryCatchBlockNode block : method(mixson, "handleEvent").tryCatchBlocks) {
            if ("java/io/IOException".equals(block.type)) {
                block.type = "java/lang/Exception";
            }
        }
    }

    /**
     * Has Mixson only note what failed, also for mods that want it to stop there. The game would
     * then do without any mod's pictures.
     */
    private static void noteFailure(ClassNode runtime) {
        for (AbstractInsnNode instruction : method(runtime, "error").instructions) {
            // By the order of its kinds of answers: nothing, a note and an end.
            if (instruction instanceof LookupSwitchInsnNode choice && choice.keys.equals(List.of(1, 2))) {
                choice.labels.set(1, choice.labels.get(0));
            }
        }
    }

    /**
     * NeoForge has mods tell of their packets first, and stops at others. The game sends any, and
     * some of Fabric's mods have a way of their own to do so.
     */
    private static void allowUnknownPackets(ClassNode network) {
        for (MethodNode method : network.methods) {
            if (!method.name.equals("checkPacket")) {
                continue;
            }
            for (AbstractInsnNode instruction : method.instructions) {
                if (instruction instanceof MethodInsnNode call && call.name.equals("hasChannel")) {
                    // The name of the packet is wanted once more after the call.
                    method.instructions.insertBefore(call, new InsnNode(Opcodes.DUP_X1));
                    InsnList ask = new InsnList();
                    ask.add(new FieldInsnNode(
                            Opcodes.GETSTATIC, NETWORK, "PAYLOAD_REGISTRATIONS", "Ljava/util/Map;"));
                    ask.add(new MethodInsnNode(
                            Opcodes.INVOKESTATIC, PARTS, "maySend", "(Ljava/lang/Object;ZLjava/util/Map;)Z", false));
                    method.instructions.insert(call, ask);
                }
            }
        }
    }

    /**
     * NeoForge sends the recipes of mods after the game's packet about recipes, Fabric before it.
     * Its mods take that packet for the end of them, and JEI would show none of any mod.
     */
    private static void sendRecipesFirst(ClassNode players) {
        for (MethodNode method : players.methods) {
            AbstractInsnNode packet = null;
            for (AbstractInsnNode instruction : method.instructions) {
                if (!(instruction instanceof MethodInsnNode call)) {
                    continue;
                }
                if (call.name.equals("<init>") && call.owner.endsWith("/ClientboundUpdateRecipesPacket")) {
                    packet = call;
                } else if (call.name.equals("send") && packet != null) {
                    packet = call;
                } else if (call.name.equals("sendRecipes") && packet != null) {
                    moveBefore(method.instructions, call, packet);
                    break;
                }
            }
        }
    }

    /** Moves a call, with the five instructions for what it is given, before the statement of another. */
    private static void moveBefore(InsnList instructions, AbstractInsnNode call, AbstractInsnNode other) {
        InsnList moved = new InsnList();
        AbstractInsnNode next = call;
        for (int left = 6; left > 0; left--) {
            AbstractInsnNode before = next.getPrevious();
            if (next.getOpcode() < 0) {
                // A label or a line, which stays where it is.
                left++;
            } else {
                instructions.remove(next);
                moved.insert(next);
            }
            next = before;
        }
        // The statement starts after the last one that kept something.
        AbstractInsnNode kept = other;
        while (kept.getOpcode() != Opcodes.ASTORE) {
            kept = kept.getPrevious();
        }
        instructions.insert(kept, moved);
    }

    /**
     * NeoForge asks a creature for its parts once it says that it has some. Fabric's mods say so
     * with the same method, but keep parts of their own kind, and see to them themselves.
     */
    private static void allowOwnParts(ClassNode creature) {
        MethodNode parts = method(creature, "getParts");
        for (AbstractInsnNode instruction : parts.instructions) {
            if (instruction.getOpcode() == Opcodes.ACONST_NULL) {
                parts.instructions.insertBefore(instruction, new InsnNode(Opcodes.ICONST_0));
                parts.instructions.set(
                        instruction,
                        new TypeInsnNode(Opcodes.ANEWARRAY, "net/neoforged/neoforge/entity/PartEntity"));
                return;
            }
        }
    }

    /** Mods replace the places that packs come from by others that NeoForge cannot add its own to. */
    private static void allowMoreSources(ClassNode packs) {
        String sources = "sources";
        String set = "Ljava/util/Set;";
        for (FieldNode field : packs.fields) {
            if (field.name.equals(sources)) {
                field.access &= ~Opcodes.ACC_FINAL;
            }
        }
        MethodNode add = method(packs, "addPackFinder");
        add.instructions.clear();
        add.localVariables = null;
        add.instructions.add(new VarInsnNode(Opcodes.ALOAD, 0));
        add.instructions.add(new VarInsnNode(Opcodes.ALOAD, 0));
        add.instructions.add(new FieldInsnNode(Opcodes.GETFIELD, packs.name, sources, set));
        add.instructions.add(new VarInsnNode(Opcodes.ALOAD, 1));
        add.instructions.add(new MethodInsnNode(
                Opcodes.INVOKESTATIC, PARTS, "withSource", "(" + set + "Ljava/lang/Object;)" + set, false));
        add.instructions.add(new FieldInsnNode(Opcodes.PUTFIELD, packs.name, sources, set));
        add.instructions.add(new InsnNode(Opcodes.RETURN));
    }

    /**
     * NeoForge notes the blocks of a point of interest as soon as it is there. The game does so
     * after that, and would take them for those of another.
     */
    private static void allowSamePoint(ClassNode points) {
        for (MethodNode method : points.methods) {
            if (method.name.startsWith("lambda$registerBlockStates$")) {
                for (AbstractInsnNode instruction : method.instructions) {
                    if (instruction instanceof MethodInsnNode call && call.name.equals("put")) {
                        call.setOpcode(Opcodes.INVOKESTATIC);
                        call.owner = PARTS;
                        call.name = "notePoint";
                        call.desc = "(Ljava/util/Map;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
                        call.itf = false;
                    }
                }
            }
        }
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
