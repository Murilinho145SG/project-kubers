package kubers.krs;

import kubers.krs.World.Place;

/**
 * What a mod's program can do with fluids, in thousandths of a bucket. What moves something answers
 * with how much, or with one of the numbers of {@link World} below zero.
 */
public interface Fluids {
    /** So much of a fluid. */
    record Amount(String fluid, int amount) {}

    /**
     * What is in a tank of one of the mod's blocks, which is nothing of no name when it is empty.
     * Null when there is no such tank.
     */
    Amount inTank(Place place, String tank);

    /** Puts a fluid in a tank of one of the mod's blocks: all of it, or none. */
    int fill(Place place, String tank, String fluid, int amount);

    /** Takes a fluid from a tank of one of the mod's blocks: all of it, or none. */
    int drain(Place place, String tank, String fluid, int amount);

    /** Puts a fluid in whatever is in a place, of any mod, as a pipe from that side would. */
    int offer(Place place, int side, String fluid, int amount);

    /** Takes a fluid from whatever is in a place, of any mod, as a pipe from that side would. */
    int request(Place place, int side, String fluid, int amount);
}
