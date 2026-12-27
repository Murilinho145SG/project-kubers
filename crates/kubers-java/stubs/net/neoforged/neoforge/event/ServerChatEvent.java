package net.neoforged.neoforge.event;

import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.neoforged.bus.api.Event;
import net.neoforged.bus.api.ICancellableEvent;

public class ServerChatEvent extends Event implements ICancellableEvent {
    public ServerPlayer getPlayer() {
        return null;
    }

    public Component getMessage() {
        return null;
    }

    public void setMessage(Component component) {}
}
