package net.neoforged.neoforge.client.gui;

import java.util.Optional;
import net.minecraft.client.gui.screens.Screen;
import net.neoforged.fml.ModContainer;
import net.neoforged.neoforgespi.language.IModInfo;

public interface IConfigScreenFactory {
    Screen createScreen(ModContainer mod, Screen parent);

    static Optional<IConfigScreenFactory> getForMod(IModInfo mod) {
        return null;
    }
}
