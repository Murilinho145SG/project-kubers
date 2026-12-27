package net.minecraft.commands;

import net.minecraft.network.chat.Component;

public interface CommandSource {
    void sendSystemMessage(Component message);

    boolean acceptsSuccess();

    boolean acceptsFailure();

    boolean shouldInformAdmins();
}
