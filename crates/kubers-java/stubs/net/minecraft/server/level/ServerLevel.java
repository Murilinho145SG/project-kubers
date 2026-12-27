package net.minecraft.server.level;

import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.server.MinecraftServer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.Level;

public abstract class ServerLevel extends Level {
    public MinecraftServer getServer() {
        return null;
    }

    public <T extends ParticleOptions> int sendParticles(
            T kind, double x, double y, double z, int count, double dx, double dy, double dz, double speed) {
        return 0;
    }

    public boolean addFreshEntity(Entity entity) {
        return false;
    }
}
