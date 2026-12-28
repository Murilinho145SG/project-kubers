package net.minecraft.client.gui.components;

import java.util.function.Consumer;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

public class EditBox extends AbstractWidget {
    public EditBox(Font font, int x, int y, int width, int height, Component message) {
        super(x, y, width, height, message);
    }

    public void setValue(String text) {}

    public void setHint(Component hint) {}

    public void setResponder(Consumer<String> responder) {}

    @Override
    public void updateWidgetNarration(NarrationElementOutput output) {}
}
