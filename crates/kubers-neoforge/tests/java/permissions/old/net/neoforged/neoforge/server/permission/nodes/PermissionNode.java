package net.neoforged.neoforge.server.permission.nodes;

import java.util.UUID;
import net.minecraft.server.level.ServerPlayer;

public final class PermissionNode {
    public interface PermissionResolver<T> {
        T resolve(ServerPlayer who, UUID id, PermissionDynamicContext<?>... context);
    }
}
