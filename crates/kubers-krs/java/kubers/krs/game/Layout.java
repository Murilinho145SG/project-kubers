package kubers.krs.game;

import java.util.List;

/**
 * What a screen looks like, as the Rust side has worked it out. All places are in pixels from its
 * upper left corner.
 *
 * @param id the block it belongs to, or its own name
 * @param inventory how far down what the player carries is, or null when it is not shown
 */
record Layout(
        String id,
        int width,
        int height,
        Integer inventory,
        List<SlotsAt> slots,
        List<TankAt> tanks,
        List<Bar> bars,
        List<Button> buttons,
        List<Text> texts) {
    record SlotsAt(String id, int x, int y, int columns) {}

    record TankAt(String id, int x, int y, int width, int height) {}

    /**
     * @param kind how it fills: {@code arrow}, {@code right} or {@code up}
     * @param energy whether it shows the energy of the block, and not what the program says
     */
    record Bar(String id, int x, int y, int width, int height, String kind, int color, boolean energy) {}

    /** @param item what is drawn on it in place of its name, or null */
    record Button(String id, int x, int y, int width, int height, String item) {}

    /** @param given whether it says something before the program does */
    record Text(String id, int x, int y, int color, boolean given) {}

    boolean hasBar(String id) {
        return bars.stream().anyMatch(bar -> bar.id().equals(id));
    }

    boolean hasText(String id) {
        return texts.stream().anyMatch(text -> text.id().equals(id));
    }
}
