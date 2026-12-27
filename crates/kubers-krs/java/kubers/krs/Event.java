package kubers.krs;

import java.util.UUID;
import kubers.krs.World.Place;

/**
 * Something that happened, for a mod to know. The other half is {@code event.rs} in the crate {@code
 * kubers-mod}. New kinds may be added, and more at the end of what is told of each: mods built before
 * pass over both.
 */
public final class Event {
    /** A player, as mods get to know them. */
    public record Who(UUID id, String name) {}

    private final int kind;
    private final byte[] about;

    private Event(int kind, Wire.Writer about) {
        this.kind = kind;
        this.about = about.bytes();
    }

    /** A player used a block. */
    public static Event blockUsed(String block, Place place, Who player) {
        return new Event(1, new Wire.Writer().text(block).place(place).player(player));
    }

    /** A player put a block somewhere. */
    public static Event blockPlaced(String block, Place place, Who player) {
        return new Event(2, new Wire.Writer().text(block).place(place).player(player));
    }

    /** A player is breaking a block. */
    public static Event blockBroken(String block, Place place, Who player) {
        return new Event(3, new Wire.Writer().text(block).place(place).player(player));
    }

    /** The time that a block was to wait is over. */
    public static Event blockTimer(String block, Place place) {
        return new Event(4, new Wire.Writer().text(block).place(place));
    }

    /**
     * A player used an item.
     *
     * @param place the block it was used on, or null
     */
    public static Event itemUsed(String item, Who player, Place place) {
        Wire.Writer about = new Wire.Writer().text(item).player(player).number(place == null ? 0 : 1);
        return new Event(5, place == null ? about : about.place(place));
    }

    /** A player ate an item. */
    public static Event itemEaten(String item, Who player) {
        return new Event(6, new Wire.Writer().text(item).player(player));
    }

    /** A player is walking over a block. */
    public static Event blockSteppedOn(String block, Place place, Who player) {
        return new Event(7, new Wire.Writer().text(block).place(place).player(player));
    }

    /** Something beside a block has changed. */
    public static Event blockUpdated(String block, Place place) {
        return new Event(8, new Wire.Writer().text(block).place(place));
    }

    /** A player used a command, with these words after it. */
    public static Event commandUsed(String command, String words, Who player) {
        return new Event(9, new Wire.Writer().text(command).text(words).player(player));
    }

    /** A player entered the world. */
    public static Event playerJoined(Who player) {
        return new Event(10, new Wire.Writer().player(player));
    }

    /** A player killed a creature. */
    public static Event mobKilled(String mob, Place place, Who player) {
        return new Event(11, new Wire.Writer().text(mob).place(place).player(player));
    }

    /** Another second has passed. */
    public static Event everySecond() {
        return new Event(12, new Wire.Writer());
    }

    int kind() {
        return kind;
    }

    byte[] about() {
        return about;
    }
}
