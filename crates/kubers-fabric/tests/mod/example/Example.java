package example;

import java.util.Arrays;
import java.util.stream.Stream;
import net.fabricmc.api.EnvType;
import net.fabricmc.api.Environment;
import net.fabricmc.api.EnvironmentInterface;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.impl.ModContainerImpl;
import net.minecraft.client.Minecraft;
import org.apache.logging.log4j.LogManager;

@EnvironmentInterface(value = EnvType.CLIENT, itf = Drawn.class)
public class Example implements ModInitializer, Drawn {
    @Environment(EnvType.CLIENT)
    private final long drawnAt = System.nanoTime();

    @Environment(EnvType.CLIENT)
    private static String picture = String.valueOf("picture");

    @Environment(EnvType.SERVER)
    private String door = String.valueOf("door");

    @Environment(EnvType.CLIENT)
    void draw() {
        System.out.println(picture + drawnAt);
    }

    @Override
    public void onInitialize() {
        FabricLoader loader = FabricLoader.getInstance();
        System.out.println("for one side: " + marked());
        System.out.println("main folder=" + loader.getGameDir().getFileName());
        // Otherwise it could not use classes that mods extend it with.
        System.out.println("log is among the mods: "
                + (LogManager.class.getClassLoader() == Example.class.getClassLoader()));
        // Fabric Loader's own classes, which some mods use.
        for (ModContainer mod : loader.getAllMods()) {
            if (mod instanceof ModContainerImpl known && known.getMetadata().getId().equals("inner")) {
                System.out.println("inner is known by Fabric's class");
            }
        }
        loader.getModContainer("inner").ifPresent(inner -> System.out.println("inner "
                + inner.getMetadata().getVersion() + " in "
                + inner.getContainingMod().orElseThrow().getMetadata().getId() + " says "
                + inner.findPath("words.txt").isPresent()));
    }

    /** What is there of all that is marked as being for one side. */
    private static String marked() {
        Class<?> type = Example.class;
        Stream<String> members = Stream.concat(
                Arrays.stream(type.getDeclaredFields()).map(field -> field.getName()),
                Arrays.stream(type.getDeclaredMethods()).map(method -> method.getName()));
        String there = String.join(
                " ",
                members.filter(name -> Arrays.asList("door", "draw", "drawnAt", "picture").contains(name))
                        .sorted()
                        .toList());
        return there + ", drawn=" + Drawn.class.isAssignableFrom(type);
    }

    /** Named by the manifest as a method, not a class. */
    public static void client() throws ReflectiveOperationException {
        Minecraft game = (Minecraft) FabricLoader.getInstance().getGameInstance();
        // Only finds it when it is public.
        System.out.println("client secret=" + Minecraft.class.getMethod("secret").invoke(game));
    }

    public static void server() {
        System.out.println("server on " + FabricLoader.getInstance().getEnvironmentType());
    }

    public static void broken() {
        throw new IllegalStateException("on purpose");
    }
}
