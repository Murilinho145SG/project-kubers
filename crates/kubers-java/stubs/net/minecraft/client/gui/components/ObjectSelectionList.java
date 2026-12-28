package net.minecraft.client.gui.components;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

public abstract class ObjectSelectionList<E extends ObjectSelectionList.Entry<E>> extends AbstractSelectionList<E> {
    public ObjectSelectionList(Minecraft minecraft, int width, int height, int y, int entryHeight) {
        super(minecraft, width, height, y, entryHeight);
    }

    @Override
    public void updateWidgetNarration(NarrationElementOutput output) {}

    public abstract static class Entry<E extends Entry<E>> extends AbstractSelectionList.Entry<E> {
        public abstract Component getNarration();
    }
}
