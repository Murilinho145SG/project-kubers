package net.neoforged.neoforge.event.tick;

import net.minecraft.server.MinecraftServer;
import net.neoforged.bus.api.Event;

public abstract class ServerTickEvent extends Event {
    public MinecraftServer getServer() {
        return null;
    }

    public abstract static class Post extends ServerTickEvent {}
}
