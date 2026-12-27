package net.neoforged.neoforge.event.level;

import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.bus.api.Event;
import net.neoforged.bus.api.ICancellableEvent;

public abstract class BlockEvent extends Event {
    public BlockPos getPos() {
        return null;
    }

    public BlockState getState() {
        return null;
    }

    public static class EntityPlaceEvent extends BlockEvent implements ICancellableEvent {
        public Entity getEntity() {
            return null;
        }

        public BlockState getPlacedBlock() {
            return null;
        }
    }
}
