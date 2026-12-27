package net.minecraft.world.entity;

import java.util.UUID;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.damagesource.DamageSources;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.Vec3;

public abstract class Entity {
    public UUID getUUID() {
        return null;
    }

    public Component getName() {
        return null;
    }

    public BlockPos blockPosition() {
        return null;
    }

    public Level level() {
        return null;
    }

    public EntityType<?> getType() {
        return null;
    }

    public float getYRot() {
        return 0;
    }

    public float getXRot() {
        return 0;
    }

    public boolean isShiftKeyDown() {
        return false;
    }

    public DamageSources damageSources() {
        return null;
    }

    public int tickCount;

    public final void discard() {}

    public void onRemoval(RemovalReason reason) {}

    public enum RemovalReason {
        KILLED;

        public boolean shouldDestroy() {
            return false;
        }
    }

    public boolean isAlive() {
        return false;
    }

    public void setCustomName(Component name) {}

    public void teleportTo(double x, double y, double z) {}

    public double distanceToSqr(Vec3 to) {
        return 0;
    }

    public void handleEntityEvent(byte event) {}

    public void refreshDimensions() {}
}
