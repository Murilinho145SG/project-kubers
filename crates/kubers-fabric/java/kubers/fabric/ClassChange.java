package kubers.fabric;

/** Changes a class before it is loaded. */
public interface ClassChange {
    /**
     * @param name the class's name, with dots
     * @param bytes the class so far, or null when there is none and one may be made up
     */
    byte[] apply(String name, byte[] bytes);
}
