package net.neoforged.neoforge.event.entity.player;

import net.minecraft.world.entity.player.Player;
import net.neoforged.neoforge.event.entity.living.LivingEvent;

public abstract class PlayerEvent extends LivingEvent {
    @Override
    public Player getEntity() {
        return null;
    }

    public abstract static class PlayerLoggedInEvent extends PlayerEvent {}
}
