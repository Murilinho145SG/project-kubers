package net.minecraft.client.main;

import kubers.neoforge.Agent;

/** Takes the place of the game's main class, and hands over to kubers. */
public class Main {
    public static void main(String[] arguments) throws Throwable {
        Agent.launch("Client", arguments);
    }
}
