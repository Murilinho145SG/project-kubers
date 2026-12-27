package net.minecraft.server.players;

import java.util.List;
import java.util.UUID;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;

public abstract class PlayerList {
    public ServerPlayer getPlayer(UUID id) {
        return null;
    }

    public void broadcastSystemMessage(Component message, boolean overlay) {}

    public List<ServerPlayer> getPlayers() {
        return null;
    }
}
