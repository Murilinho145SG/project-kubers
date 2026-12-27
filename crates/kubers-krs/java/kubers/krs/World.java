package kubers.krs;

/** What a mod's program can reach of the game. */
public interface World {
    /** The block was put there. */
    int DONE = 0;
    /** There is no block of that name. */
    int UNKNOWN_BLOCK = 1;
    /** The place is not in the world, or not loaded. */
    int OUT_OF_REACH = 2;

    /** The name of the block in a place, such as {@code minecraft:stone}, or null when it is out of reach. */
    String blockAt(int x, int y, int z);

    /** Puts a block in a place, and tells how that went in one of the numbers above. */
    int setBlock(int x, int y, int z, String block);

    /** Tells the player something. */
    void say(String text);
}
