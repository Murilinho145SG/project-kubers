package net.minecraft.client;

import java.io.File;

/** Has what kubers looks for in the real one, in the same order. */
public class Minecraft {
    public final File gameDirectory;
    private final Thread gameThread;

    public Minecraft(File gameDirectory) {
        System.out.println("game starts");
        this.gameDirectory = gameDirectory;
        this.gameThread = Thread.currentThread();
        System.out.printf("Backend library: %s%n", gameThread.getName());
    }

    public String greeting() {
        return "plain";
    }

    private String secret() {
        return "told";
    }
}
