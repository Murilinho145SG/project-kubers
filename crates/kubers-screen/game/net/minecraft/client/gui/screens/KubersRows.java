package net.minecraft.client.gui.screens;

import java.util.List;
import java.util.function.Consumer;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.ObjectSelectionList;

/** The mods, one under the other. */
final class KubersRows extends ObjectSelectionList<KubersRow> {
    private final Consumer<KubersMod> chosen;

    /** @param chosen gets the mod that the player picks */
    KubersRows(Minecraft minecraft, int x, int y, int width, int height, Consumer<KubersMod> chosen) {
        super(minecraft, width, height, y, KubersRow.HEIGHT);
        this.chosen = chosen;
        setX(x);
    }

    /** Shows some mods, and picks one of them. */
    void show(List<KubersMod> mods, KubersMod picked) {
        List<KubersRow> rows = mods.stream().map(KubersRow::new).toList();
        replaceEntries(rows);
        setScrollAmount(0);
        for (KubersRow row : rows) {
            if (row.mod == picked) {
                setSelected(row);
                centerScrollOn(row);
            }
        }
    }

    @Override
    public void setSelected(KubersRow row) {
        super.setSelected(row);
        if (row != null) {
            chosen.accept(row.mod);
        }
    }

    @Override
    public int getRowWidth() {
        return getWidth() - 14;
    }

    @Override
    protected int scrollBarX() {
        return getRight() - 6;
    }
}
