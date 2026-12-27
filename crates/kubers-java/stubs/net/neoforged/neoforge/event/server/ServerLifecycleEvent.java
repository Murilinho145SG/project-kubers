package net.neoforged.neoforge.event.server;

import net.minecraft.server.MinecraftServer;
import net.neoforged.bus.api.Event;

public abstract class ServerLifecycleEvent extends Event {
    public MinecraftServer getServer() {
        return null;
    }
}
