package net.minecraft.server;

import kubers.neoforge.Agent;

/** Takes the place of the main class of dedicated servers, and hands over to kubers. */
public class Main {
    public static void main(String[] arguments) throws Throwable {
        Agent.launch("Server", arguments);
    }
}
