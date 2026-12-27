package net.neoforged.neoforge.event.level;

import net.minecraft.world.level.LevelAccessor;
import net.neoforged.bus.api.Event;

public abstract class LevelEvent extends Event {
    public LevelAccessor getLevel() {
        return null;
    }

    public static class Save extends LevelEvent {}
}
