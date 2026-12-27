package net.minecraft.client.gui.components;

import net.minecraft.network.chat.Component;

public abstract class Button extends AbstractWidget {
    public static Builder builder(Component text, OnPress press) {
        return null;
    }

    public interface OnPress {
        void onPress(Button button);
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
