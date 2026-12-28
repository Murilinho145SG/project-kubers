package kubers.boost;

/**
 * Spares the game from looking through the parts of a sheet of textures that are full already.
 *
 * <p>Each part keeps the size that it last had no room for. Parts only ever fill up, so there is
 * none for that size later on either. Textures come sorted by size, so the next one mostly has it.
 */
public final class Stitching {
    private Stitching() {}

    /**
     * Stands in for what a part holds, which it looks at to tell whether it is taken.
     *
     * @return what it holds, or anything else that is not null when it has no room for the size
     */
    public static Object taken(Object held, long refused, int width, int height) {
        return held == null && refused == size(width, height) ? Stitching.class : held;
    }

    /** Both numbers in one. No texture has a size of 0, which stands for none refused so far. */
    public static long size(int width, int height) {
        return (long) width << Integer.SIZE | height;
    }
}
