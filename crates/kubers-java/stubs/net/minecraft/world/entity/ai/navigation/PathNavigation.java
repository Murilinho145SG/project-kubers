package net.minecraft.world.entity.ai.navigation;

public abstract class PathNavigation {
    public boolean moveTo(double x, double y, double z, double speed) {
        return false;
    }

    public void stop() {}
}
