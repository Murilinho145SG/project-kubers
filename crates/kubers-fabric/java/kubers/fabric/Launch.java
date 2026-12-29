package kubers.fabric;

import java.lang.reflect.InvocationTargetException;
import java.net.MalformedURLException;
import java.net.URL;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import kubers.fabric.mixin.MixinSetup;
import net.fabricmc.loader.api.entrypoint.PreLaunchEntrypoint;
import net.fabricmc.loader.impl.FabricLoaderImpl;

/** Takes the main class's place: gets the mods ready, then starts the real one among them. */
public final class Launch {
    private Launch() {}

    /** Called by the class that {@link Agent} left in place of the game's. */
    public static void run(String planFile, String mainClass, String[] arguments) throws Throwable {
        Plan plan = Plan.read(Path.of(planFile));
        List<URL> places = gamePlaces();
        for (Plan.PlannedMod mod : plan.mods()) {
            places.add(mod.path().toUri().toURL());
        }
        ClassTweaks tweaks = new ClassTweaks();
        GameClassLoader loader = new GameClassLoader(places, new GameHooks(plan.side()), tweaks, new MarkedSides(plan.side()));
        Thread.currentThread().setContextClassLoader(loader);

        FabricLoaderImpl fabric = FabricLoaderImpl.start(plan, loader, arguments);
        System.err.printf(
                "kubers: loading Minecraft %s with %d mods%n",
                plan.minecraft(), plan.mods().size());
        fabric.mods().forEach(tweaks::read);
        // From here on, classes are loaded the way the mods want them.
        loader.changeWith(MixinSetup.start(loader, plan.side(), fabric.mods()));
        fabric.invokeEntrypoints("preLaunch", PreLaunchEntrypoint.class, PreLaunchEntrypoint::onPreLaunch);

        try {
            loader.loadClass(mainClass).getMethod("main", String[].class).invoke(null, (Object) arguments);
        } catch (InvocationTargetException failure) {
            throw failure.getCause();
        }
    }

    /** The game and its libraries, where the launcher put them. */
    private static List<URL> gamePlaces() throws MalformedURLException {
        List<URL> places = new ArrayList<>();
        for (String entry : System.getProperty("java.class.path").split(java.io.File.pathSeparator)) {
            Path path = Path.of(entry);
            if (!entry.isEmpty() && Files.exists(path)) {
                places.add(path.toUri().toURL());
            }
        }
        return places;
    }
}
