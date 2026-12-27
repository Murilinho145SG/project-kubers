package net.neoforged.neoforge.transfer;

import net.neoforged.neoforge.transfer.resource.Resource;
import net.neoforged.neoforge.transfer.transaction.TransactionContext;

public final class ResourceHandlerUtil {
    public static <T extends Resource> int insertStacking(
            ResourceHandler<T> into, T resource, int count, TransactionContext transaction) {
        return 0;
    }

    public static <T extends Resource> int getRedstoneSignalFromResourceHandler(ResourceHandler<T> resourceHandler) {
        return 0;
    }
}
