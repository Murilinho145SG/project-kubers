package net.minecraft.commands;

import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.server.permissions.PermissionSetSupplier;

public class CommandSourceStack implements PermissionSetSupplier {
    public CommandSourceStack withSource(CommandSource source) {
        return null;
    }

    public CommandSourceStack withLevel(ServerLevel level) {
        return null;
    }

    public ServerPlayer getPlayer() {
        return null;
    }
}
