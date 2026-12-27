package kubers.krs.game;

import java.util.ArrayList;
import java.util.List;
import java.util.stream.Stream;
import kubers.krs.Answer;
import kubers.krs.Event;
import kubers.krs.Value;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.Entity;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;

/**
 * What the methods call that have a hook in them. {@code HookEdits} makes them do so. It is for all
 * classes of the game to see, and so public.
 *
 * <p>There is one game, and the calls come from its classes, which cannot be handed anything: hence
 * the static fields.
 */
public final class Hooks {
    private static final Logger LOG = LogManager.getLogger("kubers");

    /** Where {@code HookEdits} leaves which hooks have no place, each in a line. */
    private static final String LOST = "kubers.krs.hooks.lost";

    private static volatile Open open;
    private static List<KrsMod> mods = List.of();
    private static Turns turns;

    private record Open(MinecraftServer server, Thread thread) {}

    private Hooks() {}

    static void follow(List<KrsMod> mods, Turns turns) {
        Hooks.mods = mods;
        Hooks.turns = turns;
        NeoForge.EVENT_BUS.addListener(PlayerEvent.PlayerLoggedInEvent.class, event -> System.getProperty(LOST, "")
                .lines()
                .forEach(line -> event.getEntity()
                        .sendSystemMessage(Component.literal(line).withStyle(ChatFormatting.RED))));
    }

    static void open(MinecraftServer server) {
        for (KrsMod mod : mods) {
            for (Content.HookAbout hook : mod.about().hooks()) {
                try {
                    // The hooks go in now, so that it shows at once which have no place.
                    Class.forName(hook.type(), false, Hooks.class.getClassLoader());
                } catch (ClassNotFoundException | LinkageError error) {
                    String line = mod.name() + ": there is no class " + hook.type() + " for the hook " + hook.id();
                    LOG.error(line, error);
                    System.setProperty(LOST, System.getProperty(LOST, "") + line + "\n");
                }
            }
        }
        open = new Open(server, Thread.currentThread());
    }

    static void close() {
        open = null;
    }

    /**
     * Whether anyone is to know of a call. Programs only run in the server's thread, one at a time,
     * and only while a world is open.
     */
    public static boolean listen() {
        Open now = open;
        return now != null && now.thread() == Thread.currentThread() && !turns.isTaken();
    }

    /**
     * Before a method does anything.
     *
     * @param hooks the hooks in it, as {@code mod:hook}, with a comma between them
     * @param self what it belongs to, or null
     * @param types what it takes, and then what it gives
     * @param values what it takes, which may change here, and then room for what it gives
     * @return whether it is over, and gives what has been put there
     */
    public static boolean start(String hooks, Object self, Class<?>[] types, Object[] values) {
        for (String hook : hooks.split(",")) {
            Answer answer = ask(hook, self, values, false);
            if (answer == null) {
                continue;
            }
            Value gives = answer.gives();
            if (gives != null) {
                if (put(hook, self, types, values, values.length - 1, gives)) {
                    return true;
                }
                continue;
            }
            List<Value> takes = answer.takes();
            if (takes.size() != values.length - 1) {
                lament(hook, "it gave " + takes.size() + " values to take, not " + (values.length - 1));
                continue;
            }
            for (int index = 0; index < takes.size(); index++) {
                put(hook, self, types, values, index, takes.get(index));
            }
        }
        return false;
    }

    /** After a method has done all, with what it gives at the end of the values. */
    public static void end(String hooks, Object self, Class<?>[] types, Object[] values) {
        for (String hook : hooks.split(",")) {
            Answer answer = ask(hook, self, values, true);
            Value gives = answer == null ? null : answer.gives();
            if (gives != null) {
                put(hook, self, types, values, values.length - 1, gives);
            }
        }
    }

    private static Answer ask(String hook, Object self, Object[] values, boolean isDone) {
        String[] parts = hook.split(":");
        KrsMod mod = mod(parts[0]);
        if (mod == null) {
            return null;
        }
        List<Value> told = new ArrayList<>();
        for (Object value : values) {
            told.add(Values.told(value));
        }
        Value gives = told.removeLast();
        return mod.ask(
                level(self, values),
                Event.hooked(parts[1], Values.told(self), told, isDone ? gives : null));
    }

    private static boolean put(
            String hook, Object self, Class<?>[] types, Object[] values, int index, Value value) {
        if (types[index] == void.class) {
            return true;
        }
        try {
            values[index] = Values.meant(value, values[index], types[index], level(self, values));
            return true;
        } catch (Values.Unfit unfit) {
            lament(hook, unfit.getMessage());
            return false;
        }
    }

    private static void lament(String hook, String what) {
        String[] parts = hook.split(":");
        KrsMod mod = mod(parts[0]);
        if (mod != null) {
            mod.log().warn("The answer to the hook {} is passed over: {}", parts[1], what);
        }
    }

    private static KrsMod mod(String id) {
        return mods.stream().filter(mod -> mod.id().equals(id)).findFirst().orElse(null);
    }

    /** The world that it is about, as far as that can be told. */
    private static ServerLevel level(Object self, Object[] values) {
        return Stream.concat(Stream.of(values), Stream.ofNullable(self))
                .map(value -> value instanceof Entity entity ? entity.level() : value)
                .filter(ServerLevel.class::isInstance)
                .map(ServerLevel.class::cast)
                .findFirst()
                .orElseGet(() -> open.server().overworld());
    }
}
