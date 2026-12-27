package kubers.krs.game;

import java.util.List;
import java.util.function.Consumer;
import kubers.krs.Answer;
import kubers.krs.Event;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.ServerChatEvent;
import net.neoforged.neoforge.event.entity.living.FinalizeSpawnEvent;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.level.BlockEvent;
import net.neoforged.neoforge.event.level.block.BreakBlockEvent;

/** Asks mods before something happens, those that want to be. */
record Questions(List<KrsMod> mods) {
    private interface About {
        Event of(String block, kubers.krs.World.Place place, Event.Who player);
    }

    void follow() {
        NeoForge.EVENT_BUS.addListener(BreakBlockEvent.class, event -> {
            if (event.getPlayer() instanceof ServerPlayer player
                    && isAgainst("break", player, Event::mayBreak, event.getState(), event.getPos())) {
                event.setCanceled(true);
            }
        });
        NeoForge.EVENT_BUS.addListener(BlockEvent.EntityPlaceEvent.class, event -> {
            if (event.getEntity() instanceof ServerPlayer player
                    && isAgainst("place", player, Event::mayPlace, event.getPlacedBlock(), event.getPos())) {
                event.setCanceled(true);
            }
        });
        NeoForge.EVENT_BUS.addListener(PlayerInteractEvent.RightClickBlock.class, event -> {
            if (event.getEntity() instanceof ServerPlayer player
                    && isAgainst(
                            "use",
                            player,
                            Event::mayUse,
                            player.level().getBlockState(event.getPos()),
                            event.getPos())) {
                event.setCanceled(true);
                event.setCancellationResult(InteractionResult.FAIL);
            }
        });
        NeoForge.EVENT_BUS.addListener(FinalizeSpawnEvent.class, event -> {
            Mob mob = event.getEntity();
            // New land is made in other threads, where no program may run.
            if (mob.level() instanceof ServerLevel level && level.getServer().isSameThread()) {
                String kind = MobKind.told(mob).kind();
                BlockPos pos = BlockPos.containing(event.getX(), event.getY(), event.getZ());
                each("spawn", level, Event.maySpawn(kind, GameWorld.place(pos)), answer -> {
                    event.setSpawnCancelled(true);
                    event.setCanceled(true);
                });
            }
        });
        NeoForge.EVENT_BUS.addListener(LivingIncomingDamageEvent.class, this::hurting);
        NeoForge.EVENT_BUS.addListener(ServerChatEvent.class, event -> {
            ServerPlayer player = event.getPlayer();
            for (KrsMod mod : asked("chat")) {
                // Each gets to know what the ones before made of it.
                Event chat = Event.chat(event.getMessage().getString(), KrsMod.who(player));
                Answer answer = mod.ask(player.level(), chat);
                if (answer != null && answer.isEmpty()) {
                    event.setCanceled(true);
                    return;
                }
                if (answer != null) {
                    event.setMessage(Component.literal(answer.text()));
                }
            }
        });
    }

    private void hurting(LivingIncomingDamageEvent event) {
        Entity hurt = event.getEntity();
        Object whom = being(hurt);
        if (whom == null || !(hurt.level() instanceof ServerLevel level)) {
            return;
        }
        Object by = being(event.getSource().getEntity());
        String cause = event.getSource().typeHolder().getRegisteredName();
        for (KrsMod mod : asked("hurt")) {
            Event about =
                    Event.hurting(whom, GameWorld.place(hurt.blockPosition()), event.getAmount(), cause, by);
            Answer answer = mod.ask(level, about);
            if (answer != null && !(answer.decimal() > 0)) {
                event.setCanceled(true);
                return;
            }
            if (answer != null) {
                event.setAmount(answer.decimal());
            }
        }
    }

    /** What programs know someone by, or null for what is neither a player nor a creature. */
    static Object being(Entity entity) {
        return switch (entity) {
            case Player player -> KrsMod.who(player);
            case Mob mob -> MobKind.told(mob);
            case null, default -> null;
        };
    }

    private List<KrsMod> asked(String question) {
        return mods.stream()
                .filter(mod -> mod.about().asks().contains(question))
                .toList();
    }

    private boolean isAgainst(String question, ServerPlayer player, About about, BlockState state, BlockPos pos) {
        String block = BuiltInRegistries.BLOCK.getKey(state.getBlock()).toString();
        Event event = about.of(block, GameWorld.place(pos), KrsMod.who(player));
        return asked(question).stream().anyMatch(mod -> mod.ask(player.level(), event) != null);
    }

    private void each(String question, ServerLevel level, Event event, Consumer<Answer> isAgainst) {
        asked(question).stream()
                .map(mod -> mod.ask(level, event))
                .filter(answer -> answer != null)
                .findFirst()
                .ifPresent(isAgainst);
    }
}
