package net.neoforged.neoforge.transfer.fluid;

import net.minecraft.core.BlockPos;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.player.Player;
import net.neoforged.neoforge.transfer.ResourceHandler;

public final class FluidUtil {
    public static boolean interactWithFluidHandler(
            Player player, InteractionHand interactionHand, BlockPos blockPos, ResourceHandler<FluidResource> resourceHandler) {
        return false;
    }
}
