package net.minecraft.server.level;

import net.minecraft.server.permissions.PermissionSetSupplier;

public final class ServerPlayer implements PermissionSetSupplier {
    @Override
    public ServerPlayer player() {
        return this;
    }

    @Override
    public String toString() {
        return "player";
    }
}
