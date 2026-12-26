package kubers.bridge.game;

import java.util.Collection;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.Container;
import net.minecraft.world.WorldlyContainer;
import net.minecraft.world.WorldlyContainerHolder;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.ChestBlock;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.neoforge.capabilities.Capabilities;
import net.neoforged.neoforge.capabilities.RegisterCapabilitiesEvent;
import net.neoforged.neoforge.transfer.ResourceHandler;
import net.neoforged.neoforge.transfer.item.ItemResource;
import net.neoforged.neoforge.transfer.item.VanillaContainerWrapper;
import net.neoforged.neoforge.transfer.item.WorldlyContainerWrapper;

/**
 * Lets NeoForge's mods into the containers of Fabric's.
 *
 * <p>With Fabric a block that holds a container needs to do nothing more for others to use it. With
 * NeoForge it has to say so, and one that does not may have a reason. That is why the port of
 * Fabric's API leaves containers out, and why this is only about the blocks of Fabric's mods.
 */
final class ContainerBridge {
    private ContainerBridge() {}

    static void offer(RegisterCapabilitiesEvent event, Collection<Block> blocks) {
        for (Block block : blocks) {
            event.registerBlock(Capabilities.Item.BLOCK, ContainerBridge::find, block);
        }
    }

    /** Looks where the game's own hoppers do. */
    private static ResourceHandler<ItemResource> find(
            Level level, BlockPos pos, BlockState state, BlockEntity entity, Direction side) {
        Block block = state.getBlock();
        if (block instanceof WorldlyContainerHolder holder) {
            return wrap(holder.getContainer(state, level, pos), side);
        }
        if (block instanceof ChestBlock chest) {
            return wrap(ChestBlock.getContainer(chest, state, level, pos, true), side);
        }
        return entity instanceof Container container ? wrap(container, side) : null;
    }

    private static ResourceHandler<ItemResource> wrap(Container container, Direction side) {
        if (container instanceof WorldlyContainer sided) {
            return new WorldlyContainerWrapper(sided, side);
        }
        return container == null ? null : VanillaContainerWrapper.of(container);
    }
}
