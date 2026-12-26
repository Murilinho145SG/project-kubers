package net.minecraft.client.main;

import java.io.File;
import net.minecraft.client.ClientBrandRetriever;
import net.minecraft.client.Minecraft;

/** Stands in for the game's main class. */
public class Main {
    public static void main(String[] arguments) {
        Minecraft game = new Minecraft(new File(arguments[1]));
        System.out.println("greeting=" + game.greeting());
        System.out.println("brand=" + ClientBrandRetriever.getClientModName());
    }
}
