package net.minecraft.server.permissions;

import net.minecraft.server.level.ServerPlayer;

public interface PermissionSetSupplier {
    default ServerPlayer player() {
        return null;
    }
}
