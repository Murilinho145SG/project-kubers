package net.minecraft.client.gui.screens;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Locale;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.network.chat.Component;

/**
 * Sees to it that the title and the pause screen have one button for the mods: that of a mod which
 * brings a list of its own, or else kubers', in the place of NeoForge's.
 */
final class KubersMenu {
    /** The side of the small buttons, and the most there may be between two of them. */
    private static final int SMALL = 20;
    private static final int GAP = 8;
    private static final int WIDE = 200;

    private KubersMenu() {}

    /**
     * Called whenever a screen has put its parts in place, and mods theirs. When the size of the window
     * changes that is twice in a row, and some mods come only between the two.
     */
    static void place(Screen screen) {
        if (screen instanceof TitleScreen || screen instanceof PauseScreen) {
            try {
                arrange(screen);
            } catch (RuntimeException | LinkageError error) {
                System.err.println("kubers: the button for the mods stays as it is: " + error);
            }
        }
    }

    /** Opens another screen. What does it has moved since 26.1. */
    static void open(Screen screen) {
        Minecraft minecraft = Minecraft.getInstance();
        try {
            minecraft.gui.setScreen(screen);
        } catch (NoSuchMethodError before) {
            minecraft.setScreen(screen);
        }
    }

    static boolean isNeoForge() {
        return KubersMenu.class.getClassLoader().getResource("net/neoforged/fml/ModList.class") != null;
    }

    private static void arrange(Screen screen) {
        List<AbstractWidget> others = new ArrayList<>();
        Button placed = null;
        boolean hasModsOwn = false;
        for (GuiEventListener each : screen.children()) {
            if (each instanceof Button button && (button instanceof KubersButton || isNeoForges(button))) {
                placed = button;
            } else if (each instanceof AbstractWidget widget) {
                others.add(widget);
                hasModsOwn |= isAModsOwn(widget);
            }
        }
        if (placed != null) {
            if (hasModsOwn) {
                screen.removeWidget(placed);
                close(others, placed);
            } else if (!(placed instanceof KubersButton)) {
                screen.removeWidget(placed);
                screen.addRenderableWidget(new KubersButton(
                        placed.getX(), placed.getY(), placed.getWidth(), placed.getHeight(), screen));
            }
        } else if (!hasModsOwn && !isNeoForge()) {
            add(screen, others);
        }
    }

    private static boolean isNeoForges(Button button) {
        return !isAModsOwn(button) && button.getMessage().equals(Component.translatable(KubersButton.KEY));
    }

    /** Such as Mod Menu's, by its class or by what is written on it. */
    private static boolean isAModsOwn(AbstractWidget widget) {
        String type = widget.getClass().getName();
        boolean isNeoForges = type.startsWith("net.neoforged.")
                || widget.getMessage().equals(Component.translatable(KubersButton.KEY));
        return type.contains(".modmenu.")
                || !isNeoForges && widget.getMessage().getString().toLowerCase(Locale.ROOT).matches("mods\\b.*");
    }

    /** Leaves no gap where a button was. */
    private static void close(List<AbstractWidget> others, AbstractWidget gone) {
        List<AbstractWidget> row = new ArrayList<>(others);
        row.removeIf(each -> each.getY() != gone.getY());
        if (gone.getWidth() <= SMALL) {
            List<AbstractWidget> small = new ArrayList<>(row);
            small.add(gone);
            small = beside(small, gone);
            int middle = middle(small);
            small.remove(gone);
            center(small, middle);
        } else if (row.isEmpty()) {
            int height = gone.getHeight() + 4;
            for (AbstractWidget each : others) {
                // What is at the edge of the screen is no part of the menu.
                if (each.getHeight() == gone.getHeight()) {
                    each.setY(each.getY() + (each.getY() < gone.getY() ? height - height / 3 : -height / 3));
                }
            }
        }
    }

    /** Puts the button first among the small ones, or beside the last wide one where there are none. */
    private static void add(Screen screen, List<AbstractWidget> others) {
        AbstractWidget wide = null;
        for (AbstractWidget each : others) {
            List<AbstractWidget> small = each.getWidth() == SMALL ? beside(others, each) : List.of();
            if (small.size() > 1) {
                int middle = middle(small);
                KubersButton button = new KubersButton(0, each.getY(), SMALL, SMALL, screen);
                small.addFirst(button);
                center(small, middle);
                screen.addRenderableWidget(button);
                return;
            }
            if (each.getWidth() >= WIDE && each.getHeight() == SMALL) {
                wide = each;
            }
        }
        if (wide != null) {
            screen.addRenderableWidget(
                    new KubersButton(wide.getRight() + 4, wide.getY(), SMALL, SMALL, screen));
        }
    }

    /** The small buttons that stand together with one, from left to right. */
    private static List<AbstractWidget> beside(List<AbstractWidget> all, AbstractWidget one) {
        List<AbstractWidget> together = new ArrayList<>();
        boolean hasOne = false;
        for (AbstractWidget each : all.stream()
                .filter(each -> each.getY() == one.getY() && each.getWidth() == SMALL)
                .sorted(Comparator.comparingInt(AbstractWidget::getX))
                .toList()) {
            if (!together.isEmpty() && each.getX() - together.getLast().getRight() > GAP) {
                if (hasOne) {
                    break;
                }
                together.clear();
            }
            together.add(each);
            hasOne |= each == one;
        }
        return together;
    }

    private static int middle(List<AbstractWidget> row) {
        return (row.getFirst().getX() + row.getLast().getRight()) / 2;
    }

    private static void center(List<AbstractWidget> row, int middle) {
        int x = middle - (row.size() * (SMALL + 4) - 4) / 2;
        for (AbstractWidget each : row) {
            each.setX(x);
            x += SMALL + 4;
        }
    }
}
