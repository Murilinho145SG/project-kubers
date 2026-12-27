package net.neoforged.neoforge.event.level.block;

import net.minecraft.world.entity.player.Player;
import net.neoforged.neoforge.event.level.BlockEvent;

public class BreakBlockEvent extends BlockEvent {
    public Player getPlayer() {
        return null;
    }

    public void setCanceled(boolean flag) {}
}
