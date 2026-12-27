package net.minecraft.server.level;

import java.util.Set;
import net.minecraft.server.network.ServerGamePacketListenerImpl;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Relative;
import net.minecraft.world.entity.player.Player;

public class ServerPlayer extends Player {
    public ServerGamePacketListenerImpl connection;

    @Override
    public ServerLevel level() {
        return null;
    }

    public boolean hurtServer(ServerLevel level, DamageSource source, float amount) {
        return false;
    }

    public void giveExperiencePoints(int points) {}

    public boolean teleportTo(
            ServerLevel level,
            double x,
            double y,
            double z,
            Set<Relative> relatives,
            float yRot,
            float xRot,
            boolean resetCamera) {
        return false;
    }
}
