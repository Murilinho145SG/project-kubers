package net.minecraft.server;

/** Has what kubers looks for in the main class of the real server, in the same order. */
public class Main {
    public static void main(String[] arguments) {
        bootStrap();
        startTimerHackThread();
        System.out.println(String.join(" ", "reading", "server.properties"));
        after();
    }

    private static void bootStrap() {
        System.out.println("registries are there");
    }

    /** Fabric's API closes the registries right before this one. */
    private static void startTimerHackThread() {
        System.out.println("registries close");
    }

    private static void after() {}
}
