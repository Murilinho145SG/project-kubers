package kubers.krs;

import java.util.List;
import java.util.UUID;
import kubers.krs.World.Place;

/**
 * Something that happened, for a mod to know. The other half is {@code dispatch.rs} in the crate {@code
 * kubers-mod}. New kinds may be added, and more at the end of what is told of each: mods built before
 * pass over both.
 */
public final class Event {
    /** A player, as mods get to know them. */
    public record Who(UUID id, String name) {}

    /** A creature, and which kind it is, such as {@code minecraft:pig}. */
    public record Mob(UUID id, String kind) {}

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

    /**
     * A player pressed a button on a screen.
     *
     * @param screen the name of the block, or of the screen when it belongs to none
     * @param place where the block is, or null
     */
    public static Event buttonPressed(String screen, String button, Who player, Place place) {
        Wire.Writer about = new Wire.Writer()
                .text(screen)
                .text(button)
                .player(player)
                .number(place == null ? 0 : 1);
        return new Event(13, place == null ? about : about.place(place));
    }

    /** Someone or something put items in a block, or took some out. */
    public static Event contentsChanged(String block, Place place) {
        return new Event(14, new Wire.Writer().text(block).place(place));
    }

    /** A player used one of the mod's creatures. */
    public static Event mobUsed(Mob mob, Place place, Who player) {
        return new Event(15, new Wire.Writer().mob(mob).place(place).player(player));
    }

    /**
     * One of the mod's creatures was hurt, and lives.
     *
     * @param halfHearts how much it lost
     * @param player who did it, or null
     */
    public static Event mobHurt(Mob mob, Place place, float halfHearts, Who player) {
        Wire.Writer about =
                new Wire.Writer().mob(mob).place(place).decimal(halfHearts).number(player == null ? 0 : 1);
        return new Event(16, player == null ? about : about.player(player));
    }

    /** One of the mod's creatures died. */
    public static Event mobDied(Mob mob, Place place) {
        return new Event(17, new Wire.Writer().mob(mob).place(place));
    }

    /** One of the mod's creatures may do something, once a second. */
    public static Event mobThinks(Mob mob, Place place) {
        return new Event(18, new Wire.Writer().mob(mob).place(place));
    }

    /** A player hit a creature with one of the mod's items in their hand. */
    public static Event itemHit(String item, Mob mob, Place place, float halfHearts, Who player) {
        return new Event(
                19,
                new Wire.Writer()
                        .text(item)
                        .mob(mob)
                        .place(place)
                        .decimal(halfHearts)
                        .player(player));
    }

    /** A player is breaking a block with one of the mod's items in their hand. */
    public static Event itemMined(String item, String block, Place place, Who player) {
        return new Event(
                20, new Wire.Writer().text(item).text(block).place(place).player(player));
    }

    /** A player goes about breaking a block, of any mod. The program may be against it. */
    public static Event mayBreak(String block, Place place, Who player) {
        return new Event(21, new Wire.Writer().text(block).place(place).player(player));
    }

    /** The same for placing one. */
    public static Event mayPlace(String block, Place place, Who player) {
        return new Event(22, new Wire.Writer().text(block).place(place).player(player));
    }

    /** The same for using one. */
    public static Event mayUse(String block, Place place, Who player) {
        return new Event(23, new Wire.Writer().text(block).place(place).player(player));
    }

    /** A creature is about to come by itself. */
    public static Event maySpawn(String mob, Place place) {
        return new Event(24, new Wire.Writer().text(mob).place(place));
    }

    /**
     * Someone is about to be hurt. The answer is by how much.
     *
     * @param whom a {@link Who} or a {@link Mob}
     * @param by the same, or null when it was nobody
     */
    public static Event hurting(Object whom, Place place, float halfHearts, String cause, Object by) {
        Wire.Writer about = new Wire.Writer();
        being(about, whom).place(place).decimal(halfHearts).text(cause);
        return new Event(25, being(about, by));
    }

    private static Wire.Writer being(Wire.Writer about, Object being) {
        return switch (being) {
            case Who player -> about.number(1).player(player);
            case Mob mob -> about.number(2).mob(mob);
            case null, default -> about.number(0);
        };
    }

    /** A player is about to say something. The answer is what they say, or none for nothing. */
    public static Event chat(String text, Who player) {
        return new Event(26, new Wire.Writer().text(text).player(player));
    }

    /**
     * A method that the mod has a hook in is being called. The answer is what comes of it.
     *
     * @param self what it belongs to
     * @param gives what it is about to give, or null when it has yet to be done
     */
    public static Event hooked(String hook, Value self, List<Value> takes, Value gives) {
        Wire.Writer about = new Wire.Writer().text(hook);
        self.write(about);
        about.number(takes.size());
        takes.forEach(value -> value.write(about));
        about.number(gives == null ? 0 : 1);
        if (gives != null) {
            gives.write(about);
        }
        return new Event(27, about);
    }

    /** A block is not there any more, whatever took it away. */
    public static Event blockGone(String block, Place place) {
        return new Event(28, new Wire.Writer().text(block).place(place));
    }

    /** One of the mod's creatures will never come back. It may have died before. */
    public static Event mobGone(Mob mob) {
        return new Event(29, new Wire.Writer().mob(mob));
    }

    int kind() {
        return kind;
    }

    byte[] about() {
        return about;
    }
}
