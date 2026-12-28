package net.neoforged.neoforge.client.gui.widget;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.ScaledWidgetSprites;

/** kubers' logo on the button that opens the list of mods. Drawn dot by dot, it needs no picture. */
final class KubersLogo {
    /** Each letter is one of {@link #COLORS}, by its place in {@link #LETTERS}. */
    private static final String[] ROWS = {
        "......TT......",
        "....TTTTTT....",
        "..TTTTTTTTTT..",
        "TTTTTTTTTTTTTT",
        "llTTTTTTTTTTdd",
        "llllTTTTTTdddd",
        "CCllllTTddddCC",
        "ccCCllldddCCss",
        "ccccCCldCCssss",
        "OOccccCCssssOO",
        "ooOOcccsssOObb",
        "ooooOOcsOObbbb",
        "..ooooOObbbb..",
        "....ooobbb....",
        "......ob......",
    };

    private static final String LETTERS = "TldCcsOob";
    private static final int[] COLORS = {
        0x7FF0E4, 0x34CBBB, 0x1F9C90, 0xF6E9CB, 0xDCC69C, 0xB8A37C, 0xF29A5E, 0xE5742F, 0xBD5518,
    };

    private KubersLogo() {}

    /** Called for the picture of the button, instead of what would draw theirs. */
    static void draw(ScaledWidgetSprites theirs, AbstractWidget button, GuiGraphicsExtractor graphics) {
        int left = button.getX() + (button.getWidth() - ROWS[0].length()) / 2;
        int top = button.getY() + (button.getHeight() - ROWS.length) / 2 + 1;
        int alpha = Math.round(button.getAlpha() * 255) << 24;
        for (int y = 0; y < ROWS.length; y++) {
            String row = ROWS[y];
            for (int from = 0, to; from < row.length(); from = to) {
                char letter = row.charAt(from);
                to = from + 1;
                while (to < row.length() && row.charAt(to) == letter) {
                    to++;
                }
                int color = LETTERS.indexOf(letter);
                if (color >= 0) {
                    graphics.fill(left + from, top + y, left + to, top + y + 1, alpha | COLORS[color]);
                }
            }
        }
    }
}
