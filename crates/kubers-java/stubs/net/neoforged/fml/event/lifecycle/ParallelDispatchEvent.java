package net.neoforged.fml.event.lifecycle;

import java.util.concurrent.CompletableFuture;
import java.util.function.Supplier;

public abstract class ParallelDispatchEvent extends ModLifecycleEvent {
    public CompletableFuture<Void> enqueueWork(Runnable runnable) {
        return null;
    }

    public <T> CompletableFuture<T> enqueueWork(Supplier<T> supplier) {
        return null;
    }
}
