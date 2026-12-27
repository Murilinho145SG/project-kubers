package net.fabricmc.fabric.api.event;

public abstract class Event<T> {
    public final T invoker() {
        return null;
    }
}
