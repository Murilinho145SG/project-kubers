package net.minecraft.client.gui.components;

import java.util.Collection;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;

public abstract class AbstractSelectionList<E extends AbstractSelectionList.Entry<E>> extends AbstractWidget {
    public AbstractSelectionList(Minecraft minecraft, int width, int height, int y, int entryHeight) {
        super(0, y, width, height, null);
    }

    public void setSelected(E entry) {}

    public void replaceEntries(Collection<E> entries) {}

    protected void centerScrollOn(E entry) {}

    public void setScrollAmount(double amount) {}

    public int getRowWidth() {
        return 0;
    }

    protected int scrollBarX() {
        return 0;
    }

    public abstract static class Entry<E extends Entry<E>> {
        /** Until 26.3. */
        public void extractContent(
                GuiGraphicsExtractor graphics, int mouseX, int mouseY, boolean isHovered, float partialTick) {}

        /** Since 26.4. */
        public void extractContent(GuiGraphicsExtractor graphics, boolean isHovered) {}

        public int getContentX() {
            return 0;
        }

        public int getContentY() {
            return 0;
        }

        public int getContentRight() {
            return 0;
        }

        public int getContentHeight() {
            return 0;
        }
    }
}
