package kubers.krs.game;

import kubers.krs.World;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;

/** The world around a player. */
record GameWorld(Level level, Player player) implements World {
    @Override
    public String blockAt(int x, int y, int z) {
        BlockPos pos = new BlockPos(x, y, z);
        if (!isInReach(pos)) {
            return null;
        }
        return BuiltInRegistries.BLOCK
                .getKey(level.getBlockState(pos).getBlock())
                .toString();
    }

    @Override
    public int setBlock(int x, int y, int z, String block) {
        BlockPos pos = new BlockPos(x, y, z);
        Identifier id = Identifier.tryParse(block);
        if (id == null || !BuiltInRegistries.BLOCK.containsKey(id)) {
            return UNKNOWN_BLOCK;
        }
        if (!isInReach(pos)) {
            return OUT_OF_REACH;
        }
        level.setBlockAndUpdate(pos, BuiltInRegistries.BLOCK.getValue(id).defaultBlockState());
        return DONE;
    }

    @Override
    public void say(String text) {
        player.sendSystemMessage(Component.literal(text));
    }

    /** Asking for a place that is not loaded would have the game make it there and then. */
    private boolean isInReach(BlockPos pos) {
        return level.isInWorldBounds(pos) && level.isLoaded(pos);
    }
}
