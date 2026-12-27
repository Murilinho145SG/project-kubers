package kubers.krs;

import java.util.List;
import java.util.Map;
import java.util.UUID;
import kubers.krs.World.Place;

/**
 * What a mod's program can do with what blocks hold, and with the screens that show it. What moves
 * something answers with how much, or with one of the numbers of {@link World} below zero.
 */
public interface Stores {
    /** So many of an item. */
    record Stack(String item, int count) {}

    /**
     * What is in some of the slots of one of the mod's blocks, with null for each empty one. Null
     * when there are no such slots.
     */
    List<Stack> contents(Place place, String slots);

    /** Puts items in slots of one of the mod's blocks: all of them, or none. */
    int insert(Place place, String slots, String item, int count);

    /** Takes items from slots of one of the mod's blocks: all of them, or none. */
    int extract(Place place, String slots, String item, int count);

    /** How much energy one of the mod's blocks holds, or -1 when it cannot hold any. */
    int energy(Place place);

    /** Gives one of the mod's blocks as much energy as still fits. */
    int addEnergy(Place place, int amount);

    /** Uses up energy of one of the mod's blocks: all of it, or none. */
    int useEnergy(Place place, int amount);

    /** Puts items in whatever is in a place, of any mod, as a pipe from that side would. */
    int offerItem(Place place, int side, String item, int count);

    /** Takes items from whatever is in a place, of any mod, as a pipe from that side would. */
    int requestItem(Place place, int side, String item, int count);

    /** Gives energy to whatever is in a place, of any mod, as a cable from that side would. */
    int offerEnergy(Place place, int side, int amount);

    /** Has a bar on the screen of one of the mod's blocks be so full, in thousandths. */
    int setBar(Place place, String bar, int thousandths);

    /** Writes something on the screen of one of the mod's blocks. */
    int setText(Place place, String text, String content);

    /** Shows a player the screen of one of the mod's blocks. */
    int openBlock(UUID player, Place place);

    /** Shows a player one of the mod's screens that belong to no block, with these texts on it. */
    int openScreen(UUID player, String screen, Map<String, String> texts);
}
