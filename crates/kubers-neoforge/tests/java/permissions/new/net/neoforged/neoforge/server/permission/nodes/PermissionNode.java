package net.neoforged.neoforge.server.permission.nodes;

import java.util.UUID;
import net.minecraft.server.permissions.PermissionSetSupplier;

public final class PermissionNode {
    public interface PermissionResolver<T> {
        T resolve(PermissionSetSupplier who, UUID id, PermissionDynamicContext<?>... context);
    }
}
