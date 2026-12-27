package net.minecraft.util.thread;

public abstract class BlockableEventLoop<R extends Runnable> {
    public void execute(Runnable task) {}

    public boolean isSameThread() {
        return false;
    }
}
