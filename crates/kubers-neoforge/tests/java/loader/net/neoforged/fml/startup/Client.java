package net.neoforged.fml.startup;

/** Stands in for the class that starts NeoForge. */
public class Client {
    public static void main(String[] arguments) {
        System.out.println("NeoForge " + String.join(" ", arguments));
        throw new IllegalStateException("thrown as it is");
    }
}
