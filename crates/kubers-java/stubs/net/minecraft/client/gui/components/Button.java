package net.minecraft.client.gui.components;

import java.util.function.Supplier;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.client.input.InputWithModifiers;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MutableComponent;

public abstract class Button extends AbstractButton {
    protected static final CreateNarration DEFAULT_NARRATION = Supplier::get;

    protected Button(
            int x, int y, int width, int height, Component message, OnPress press, CreateNarration narration) {
        super(x, y, width, height, message);
    }

    public static Builder builder(Component text, OnPress press) {
        return null;
    }

    @Override
    public void onPress(InputWithModifiers input) {}

    @Override
    public void updateWidgetNarration(NarrationElementOutput output) {}

    public interface OnPress {
        void onPress(Button button);
    }

    public interface CreateNarration {
        MutableComponent createNarrationMessage(Supplier<MutableComponent> usual);
    }

    public static class Builder {
        public Builder bounds(int x, int y, int width, int height) {
            return null;
        }

        public Builder tooltip(Tooltip tooltip) {
            return null;
        }

        public Button build() {
            return null;
        }
    }
}
