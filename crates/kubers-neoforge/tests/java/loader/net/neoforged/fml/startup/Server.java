package net.neoforged.fml.startup;

/** Stands in for the class that starts NeoForge on dedicated servers. */
public class Server {
    public static void main(String[] arguments) {
        System.out.println("NeoForge server " + String.join(" ", arguments));
    }
}
