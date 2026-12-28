package net.minecraft.client.gui.screens;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.components.StringWidget;
import net.minecraft.network.chat.Component;

/**
 * kubers' list of the mods, of whichever loader. It is put together from the game's own parts, for
 * what a screen draws itself is told in another way since 26.4. Its words are the game's too, so
 * they are in every language that the game has.
 */
final class KubersMods extends Screen {
    private static final int EDGE = 8;
    private static final int TOP = 24;
    private static final int BUTTON = 20;

    private final Screen back;
    private final List<KubersMod> mods;
    /** What tells of the mod that is picked. */
    private final List<AbstractWidget> about = new ArrayList<>();

    private String sought = "";
    private KubersMod picked;
    private EditBox search;
    private KubersRows rows;

    KubersMods(Screen back) {
        super(Component.literal("Mods"));
        this.back = back;
        List<KubersMod> all = KubersMenu.isNeoForge() ? KubersFromNeoForge.all() : KubersFromFabric.all();
        mods = all.stream()
                .sorted(Comparator.comparing(KubersMod::name, String.CASE_INSENSITIVE_ORDER))
                .toList();
        picked = mods.isEmpty() ? null : mods.getFirst();
    }

    @Override
    protected void init() {
        about.clear();
        Component title = Component.literal("Mods (" + mods.size() + ")");
        StringWidget top = addRenderableWidget(new StringWidget(title, font));
        top.setX((width - font.width(title)) / 2);
        top.setY(EDGE);

        Component hint = Component.translatable("gui.recipebook.search_hint");
        search = new EditBox(font, EDGE, TOP, listWidth(), BUTTON, hint);
        search.setHint(hint);
        search.setValue(sought);
        search.setResponder(this::seek);
        addRenderableWidget(search);

        int below = TOP + BUTTON + 4;
        rows = new KubersRows(minecraft, EDGE, below, listWidth(), bottom() - below, this::tellOf);
        addRenderableWidget(rows);
        seek(sought);

        addRenderableWidget(Button.builder(Component.translatable("gui.done"), button -> onClose())
                .bounds(width / 2 - 100, height - BUTTON - 6, 200, BUTTON)
                .build());
    }

    @Override
    protected void setInitialFocus() {
        setInitialFocus(search);
    }

    @Override
    public void onClose() {
        KubersMenu.open(back);
    }

    private int listWidth() {
        return Math.clamp(width * 2L / 5, 120, 240);
    }

    /** Where the list and the description end. */
    private int bottom() {
        return height - BUTTON - 12;
    }

    private void seek(String text) {
        sought = text;
        List<KubersMod> found = mods.stream().filter(mod -> mod.isSought(text)).toList();
        if (!found.contains(picked) && !found.isEmpty()) {
            picked = found.getFirst();
        }
        rows.show(found, picked);
    }

    private void tellOf(KubersMod mod) {
        picked = mod;
        about.forEach(this::removeWidget);
        about.clear();
        int left = EDGE + listWidth() + EDGE;
        int room = width - EDGE - left;
        add(new KubersHead(left, TOP, room, mod));

        int top = TOP + KubersHead.HEIGHT + 6;
        List<Button.Builder> buttons = new ArrayList<>();
        if (mod.settings() != null) {
            buttons.add(Button.builder(Component.translatable("options.title"), button -> openSettings(mod)));
        }
        if (mod.site() != null) {
            buttons.add(Button.builder(
                    Component.translatable("chat.link.open"),
                    button -> ConfirmLinkScreen.confirmLinkNow(this, mod.site())));
        }
        for (int i = 0; i < buttons.size(); i++) {
            int each = (room - 4) / 2;
            add(buttons.get(i).bounds(left + i * (each + 4), top, each, BUTTON).build());
        }
        if (!buttons.isEmpty()) {
            top += BUTTON + 6;
        }
        if (!mod.description().isEmpty()) {
            Component text = Component.literal(mod.description().replace("\r", "").replace("\t", "  "));
            add(new KubersText(left, top, room, bottom() - top, text, font));
        }
    }

    private void add(AbstractWidget widget) {
        about.add(widget);
        addRenderableWidget(widget);
    }

    /** What makes this screen is the mod's, and may fail. */
    private void openSettings(KubersMod mod) {
        try {
            KubersMenu.open(mod.settings().apply(this));
        } catch (RuntimeException | LinkageError error) {
            System.err.println("kubers: the settings of " + mod.id() + " do not open: " + error);
        }
    }
}
