package net.minecraft.server;

import java.nio.file.Path;
import java.util.Collection;
import java.util.concurrent.CompletableFuture;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.packs.repository.PackRepository;
import net.minecraft.server.players.PlayerList;
import net.minecraft.util.thread.BlockableEventLoop;
import net.minecraft.world.level.storage.LevelResource;

public abstract class MinecraftServer extends BlockableEventLoop<TickTask> {
    public final ServerLevel overworld() {
        return null;
    }

    public PlayerList getPlayerList() {
        return null;
    }

    public PackRepository getPackRepository() {
        return null;
    }

    public CompletableFuture<Void> reloadResources(Collection<String> packs) {
        return null;
    }

    public Path getWorldPath(LevelResource resource) {
        return null;
    }

    public int getTickCount() {
        return 0;
    }

    public Commands getCommands() {
        return null;
    }

    public CommandSourceStack createCommandSourceStack() {
        return null;
    }
}
