package kubers.fabric;

import net.fabricmc.api.EnvType;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.LdcInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/** Has the game start the mods, at the very point where Fabric does. */
public final class GameHooks implements ClassChange {
    private static final String CLIENT = "net/minecraft/client/Minecraft";
    private static final String HOOKS = "kubers/fabric/GameHooks";
    private static final String STARTS = "net/fabricmc/loader/impl/game/minecraft/Hooks";
    private static final String FILE = "Ljava/io/File;";

    private final EnvType side;

    GameHooks(EnvType side) {
        this.side = side;
    }

    /** What the game calls itself. Servers and mods tell by it that there are mods. */
    public static String brand(String brand) {
        return ("vanilla".equals(brand) ? "kubers" : brand) + ",fabric";
    }

    @Override
    public byte[] apply(String name, byte[] bytes) {
        return switch (name) {
            case "net.minecraft.client.Minecraft" -> side == EnvType.CLIENT ? edit(bytes, GameHooks::startMods) : bytes;
            case "net.minecraft.server.Main" ->
                side == EnvType.SERVER ? edit(bytes, GameHooks::startServerMods) : bytes;
            case "net.minecraft.client.ClientBrandRetriever" -> edit(bytes, type -> tellBrand(type, "getClientModName"));
            case "net.minecraft.server.MinecraftServer" -> edit(bytes, type -> tellBrand(type, "getServerModName"));
            default -> bytes;
        };
    }

    private interface Edit {
        void on(ClassNode type);
    }

    private static byte[] edit(byte[] bytes, Edit edit) {
        ClassReader reader = new ClassReader(bytes);
        ClassNode type = new ClassNode();
        reader.accept(type, 0);
        edit.on(type);
        ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
        type.accept(writer);
        return writer.toByteArray();
    }

    /** The place is right before the constructor asks for its thread, ahead of logging LWJGL's version. */
    private static void startMods(ClassNode type) {
        MethodNode constructor = method(type, "<init>");
        AbstractInsnNode place = null;
        String folder = null;
        for (AbstractInsnNode code : constructor.instructions) {
            if (code instanceof FieldInsnNode field
                    && field.getOpcode() == Opcodes.PUTFIELD
                    && field.desc.equals(FILE)
                    && folder == null) {
                folder = field.name;
            } else if (code instanceof MethodInsnNode call && call.name.equals("currentThread")) {
                place = call;
            } else if (code instanceof LdcInsnNode text
                    && text.cst instanceof String string
                    && string.startsWith("Backend library: ")) {
                break;
            }
        }
        if (place == null || folder == null) {
            throw new IllegalStateException("kubers does not know where this Minecraft starts its mods");
        }
        InsnList start = new InsnList();
        start.add(new VarInsnNode(Opcodes.ALOAD, 0));
        start.add(new FieldInsnNode(Opcodes.GETFIELD, CLIENT, folder, FILE));
        start.add(new VarInsnNode(Opcodes.ALOAD, 0));
        start.add(new MethodInsnNode(
                Opcodes.INVOKESTATIC,
                STARTS,
                "startClient",
                "(" + FILE + "Ljava/lang/Object;)V",
                false));
        constructor.instructions.insertBefore(place, start);
    }

    /**
     * The place is right before the last thing done ahead of reading the settings. Fabric's API closes
     * the registries at that very call, so mods have to be done by then.
     */
    private static void startServerMods(ClassNode type) {
        MethodNode main = method(type, "main");
        AbstractInsnNode last = null;
        AbstractInsnNode place = null;
        for (AbstractInsnNode code : main.instructions) {
            if (code instanceof MethodInsnNode call
                    && call.getOpcode() == Opcodes.INVOKESTATIC
                    && call.desc.equals("()V")) {
                last = call;
            } else if (code instanceof LdcInsnNode text && "server.properties".equals(text.cst)) {
                place = last;
                break;
            }
        }
        if (place == null) {
            throw new IllegalStateException("kubers does not know where this server starts its mods");
        }
        main.instructions.insertBefore(
                place, new MethodInsnNode(Opcodes.INVOKESTATIC, STARTS, "startServer", "()V", false));
    }

    private static void tellBrand(ClassNode type, String name) {
        MethodNode method = method(type, name);
        for (AbstractInsnNode code : method.instructions) {
            if (code.getOpcode() == Opcodes.ARETURN) {
                method.instructions.insertBefore(
                        code,
                        new MethodInsnNode(
                                Opcodes.INVOKESTATIC,
                                HOOKS,
                                "brand",
                                "(Ljava/lang/String;)Ljava/lang/String;",
                                false));
            }
        }
    }

    private static MethodNode method(ClassNode type, String name) {
        for (MethodNode method : type.methods) {
            if (method.name.equals(name)) {
                return method;
            }
        }
        throw new IllegalStateException("kubers finds no " + name + " in " + type.name);
    }
}
