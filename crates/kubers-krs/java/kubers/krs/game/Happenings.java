package kubers.krs.game;

import com.mojang.brigadier.Command;
import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.arguments.StringArgumentType;
import java.util.List;
import java.util.function.Function;
import java.util.function.Predicate;
import kubers.krs.Event;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.RegisterCommandsEvent;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;
import net.neoforged.neoforge.event.level.block.BreakBlockEvent;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import net.neoforged.neoforge.event.tick.ServerTickEvent;

/** Tells mods what happens in the world apart from their own blocks and items. */
record Happenings(List<KrsMod> mods, Turns turns) {
    private static final int SECOND = 20;

    void follow() {
        NeoForge.EVENT_BUS.addListener(ServerTickEvent.Post.class, event -> {
            turns.endTick();
            if (event.getServer().getTickCount() % SECOND == 0) {
                wakeAll(event.getServer().overworld(), Event.everySecond());
            }
        });
        NeoForge.EVENT_BUS.addListener(PlayerEvent.PlayerLoggedInEvent.class, event -> {
            if (event.getEntity() instanceof ServerPlayer player) {
                wakeAll(player.level(), Event.playerJoined(KrsMod.who(player)));
            }
        });
        // Last, for other mods may still keep it alive.
        NeoForge.EVENT_BUS.addListener(EventPriority.LOWEST, LivingDeathEvent.class, event -> {
            LivingEntity dead = event.getEntity();
            if (dead.level() instanceof ServerLevel level
                    && event.getSource().getEntity() instanceof ServerPlayer player
                    && player != dead) {
                String kind = BuiltInRegistries.ENTITY_TYPE.getKey(dead.getType()).toString();
                wakeAll(level, Event.mobKilled(kind, GameWorld.place(dead.blockPosition()), KrsMod.who(player)));
            }
        });
        NeoForge.EVENT_BUS.addListener(LivingDamageEvent.Post.class, event -> {
            // Not what they shot, nor what the mods' programs do.
            if (event.getEntity() instanceof Mob hit
                    && event.getSource().getEntity() instanceof ServerPlayer player
                    && event.getSource().getDirectEntity() == player) {
                withHeld(
                        player,
                        item -> Event.itemHit(
                                item,
                                MobKind.told(hit),
                                GameWorld.place(hit.blockPosition()),
                                event.getHealthDamage(),
                                KrsMod.who(player)));
            }
        });
        // Last, for other mods may still keep it whole.
        NeoForge.EVENT_BUS.addListener(EventPriority.LOWEST, BreakBlockEvent.class, event -> {
            if (event.getPlayer() instanceof ServerPlayer player) {
                String block = BuiltInRegistries.BLOCK
                        .getKey(event.getState().getBlock())
                        .toString();
                withHeld(
                        player,
                        item -> Event.itemMined(item, block, GameWorld.place(event.getPos()), KrsMod.who(player)));
            }
        });
        NeoForge.EVENT_BUS.addListener(RegisterCommandsEvent.class, event -> {
            for (KrsMod mod : mods) {
                mod.about().commands().forEach(about -> add(event.getDispatcher(), mod, about));
            }
        });
    }

    /** Tells the mod whose item a player holds. */
    private void withHeld(ServerPlayer player, Function<String, Event> event) {
        for (KrsMod mod : mods) {
            String item = mod.ownItem(player.getMainHandItem());
            if (item != null) {
                mod.tell(player.level(), event.apply(item), player);
            }
        }
    }

    private void wakeAll(ServerLevel level, Event event) {
        mods.forEach(mod -> mod.wake(level, event));
    }

    private void add(CommandDispatcher<CommandSourceStack> commands, KrsMod mod, Content.CommandAbout about) {
        String name = about.id();
        if (commands.getRoot().getChild(name) != null) {
            name = mod.id() + ":" + name;
            mod.log().warn("There is a command {} already, so the one of {} is {}", about.id(), mod.name(), name);
        }
        Predicate<CommandSourceStack> isOp = Commands.hasPermission(Commands.LEVEL_GAMEMASTERS);
        commands.register(Commands.literal(name)
                .requires(source -> !about.op() || isOp.test(source))
                .executes(context -> use(mod, about, "", context.getSource()))
                .then(Commands.argument("words", StringArgumentType.greedyString())
                        .executes(context -> use(
                                mod, about, StringArgumentType.getString(context, "words"), context.getSource()))));
    }

    /**
     * At the end of the tick, for a command that is run by another would not be done when the mod
     * goes on.
     */
    private int use(KrsMod mod, Content.CommandAbout about, String words, CommandSourceStack source) {
        ServerPlayer player = source.getPlayer();
        if (player == null) {
            return 0;
        }
        Event event = Event.commandUsed(about.id(), words, KrsMod.who(player));
        turns.later(() -> mod.tell(player.level(), event, player));
        return Command.SINGLE_SUCCESS;
    }
}
