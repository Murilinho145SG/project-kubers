package net.minecraft.server.players;

import net.minecraft.network.chat.Component;

public abstract class PlayerList {
    public void broadcastSystemMessage(Component message, boolean overlay) {}
}
