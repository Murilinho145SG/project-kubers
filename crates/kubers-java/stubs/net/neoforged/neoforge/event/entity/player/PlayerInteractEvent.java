package net.neoforged.neoforge.event.entity.player;

import net.minecraft.core.BlockPos;
import net.minecraft.world.InteractionResult;

public abstract class PlayerInteractEvent extends PlayerEvent {
    public BlockPos getPos() {
        return null;
    }

    public static class RightClickBlock extends PlayerInteractEvent {
        public void setCanceled(boolean flag) {}

        public void setCancellationResult(InteractionResult interactionResult) {}
    }
}
