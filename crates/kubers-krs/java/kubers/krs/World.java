package kubers.krs;

import java.util.List;
import java.util.UUID;

/**
 * What a mod's program can reach of the game: the world where what it is dealing with happened, and
 * the players. What changes something answers with one of the numbers here.
 */
public interface World {
    /** It was done. */
    int DONE = 0;
    /** The game has nothing of that name. */
    int UNKNOWN_NAME = 1;
    /** The place is not in the world or not loaded, or the player has left. */
    int OUT_OF_REACH = 2;
    /** The block is not one of the mod's, or has no such look. */
    int NOT_YOURS = 3;
    /** The player does not have that many. */
    int NOT_ENOUGH = 4;
    /** It is more than the game gives at once. */
    int TOO_MANY = 5;
    /** It does not fit. */
    int NO_ROOM = 6;

    /** A place a block in size. */
    record Place(int x, int y, int z) {}

    /** The name of the block in a place, such as {@code minecraft:stone}, or null when it is out of reach. */
    String blockAt(Place place);

    /** Puts a block in a place. */
    int setBlock(Place place, String block);

    /** Has the mod told of the block in a place when so many ticks have passed. */
    int wakeAfter(Place place, int ticks);

    /** Plays a sound in a place. */
    int playSound(Place place, String sound);

    /** Tells every player something. */
    void announce(String text);

    /** Tells a player something in the chat. */
    void say(UUID player, String text);

    /** Shows a player something for a moment. */
    void show(UUID player, String text);

    /** Where a player stands, or null when that is in another world. */
    Place placeOf(UUID player);

    /** The name of the item that a player holds, or null. */
    String held(UUID player);

    /** How many of an item a player carries. */
    int count(UUID player, String item);

    /** Gives a player items. */
    int give(UUID player, String item, int count);

    /** Takes items from a player: all of them, or none. */
    int take(UUID player, String item, int count);

    /** How many ticks the world has gone through. */
    long now();

    /** Which of the game's worlds this is, such as {@code minecraft:the_nether}. */
    String dimension();

    /** Whether it is light outside. */
    boolean isDay();

    boolean isRaining();

    /** Runs a command of the game, and gives what went wrong, or null. */
    String command(String command);

    /** Everyone in the game. */
    List<Event.Who> players();

    /** How the block in a place looks, or null when it is not one with looks. */
    String lookAt(Place place);

    /** Has one of the mod's blocks look another way. */
    int setLook(Place place, String look);

    /** Where the front of a block is, by the game's order of the six ways, or -1. */
    int front(Place place);

    /** Whether redstone gives a block power. */
    boolean isPowered(Place place);

    /** How light it is, from 0 to 15. */
    int light(Place place);

    /** Breaks a block, which leaves something or not. */
    int breakBlock(Place place, boolean drops);

    /** Has items lie in a place. */
    int dropItem(Place place, String item, int count);

    /** Shows particles in a place. */
    int particles(Place place, String kind, int count);

    /** Sets off an explosion. */
    int explode(Place place, float power);

    /** Shows a player something large, and something smaller below. */
    void title(UUID player, String text, String below);

    /** Takes a player to a place in this world. */
    int teleport(UUID player, Place place);

    boolean isSneaking(UUID player);

    boolean isCreative(UUID player);

    /** In half hearts, 0 for those who are not there. */
    float health(UUID player);

    /** Heals a player by so many half hearts. */
    void heal(UUID player, float halfHearts);

    /** Hurts a player by so many half hearts. */
    void hurt(UUID player, float halfHearts);

    /** Gives a player an effect. */
    int effect(UUID player, String effect, int seconds, int level);

    /** Gives a player experience. */
    void experience(UUID player, int points);

    /** Whether a player has a piece of armor on. */
    boolean wears(UUID player, String item);

    /** Uses up what a player holds a little, which breaks it in the end. */
    void wearHeld(UUID player, int uses);

    /** What can be done with creatures. */
    Mobs mobs();

    /** The fluids in blocks. */
    Fluids fluids();

    /** What blocks hold, and the screens that show it. */
    Stores stores();
}
