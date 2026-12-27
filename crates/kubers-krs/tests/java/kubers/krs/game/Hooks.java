package kubers.krs.game;

import java.util.Arrays;

/** Stands for the real one, which needs the game: prints what it is asked, and has a say in some. */
public final class Hooks {
    public static boolean isOn;

    private Hooks() {}

    public static boolean listen() {
        return isOn;
    }

    public static boolean start(String hooks, Object self, Class<?>[] types, Object[] values) {
        System.out.println(hooks + " starts " + (self != null) + Arrays.toString(types) + Arrays.deepToString(values));
        if (hooks.contains("stops")) {
            values[values.length - 1] = "stopped";
            return true;
        }
        if (values[0] instanceof Integer number) {
            values[0] = number * 10;
        }
        return false;
    }

    public static void end(String hooks, Object self, Class<?>[] types, Object[] values) {
        System.out.println(hooks + " ends " + Arrays.deepToString(values));
        if (values[values.length - 1] instanceof Double number) {
            values[values.length - 1] = number + 0.5;
        }
    }
}
