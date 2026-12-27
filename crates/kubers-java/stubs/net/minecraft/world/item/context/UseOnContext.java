package net.minecraft.world.item.context;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;

public class UseOnContext {
    public Level getLevel() {
        return null;
    }

    public Player getPlayer() {
        return null;
    }

    public BlockPos getClickedPos() {
        return null;
    }

    public Direction getHorizontalDirection() {
        return null;
    }
}
