package net.minecraft.commands;

import com.mojang.brigadier.arguments.ArgumentType;
import com.mojang.brigadier.builder.LiteralArgumentBuilder;
import com.mojang.brigadier.builder.RequiredArgumentBuilder;
import net.minecraft.server.permissions.PermissionCheck;
import net.minecraft.server.permissions.PermissionProviderCheck;
import net.minecraft.server.permissions.PermissionSetSupplier;

public abstract class Commands {
    public static final PermissionCheck LEVEL_GAMEMASTERS = null;

    public void performPrefixedCommand(CommandSourceStack source, String command) {}

    public static LiteralArgumentBuilder<CommandSourceStack> literal(String name) {
        return null;
    }

    public static <T> RequiredArgumentBuilder<CommandSourceStack, T> argument(String name, ArgumentType<T> type) {
        return null;
    }

    public static <T extends PermissionSetSupplier> PermissionProviderCheck<T> hasPermission(PermissionCheck check) {
        return null;
    }
}
