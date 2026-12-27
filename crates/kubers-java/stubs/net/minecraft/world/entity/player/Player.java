package net.minecraft.world.entity.player;

import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.LivingEntity;

public abstract class Player extends LivingEntity {
    public Inventory getInventory() {
        return null;
    }

    public void sendSystemMessage(Component message) {}

    public void sendOverlayMessage(Component message) {}

    public boolean isCreative() {
        return false;
    }
}
