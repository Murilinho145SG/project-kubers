package kubers.krs.game;

import com.google.gson.Gson;
import com.google.gson.annotations.SerializedName;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.FileSystem;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;
import java.util.zip.CRC32C;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.tags.TagKey;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.level.material.Fluid;

/**
 * What the Rust side made of a mod.
 *
 * @param assets tells the files for the player's side of the game from others
 * @param data the same for the files of the world's side
 */
record Content(About about, byte[] program, long assets, long data) {
    /** @param screens those of blocks, and those that belong to none */
    record About(
            String id,
            String name,
            List<BlockAbout> blocks,
            List<ItemAbout> items,
            List<CommandAbout> commands,
            List<Layout> screens,
            List<MobAbout> mobs,
            List<FluidAbout> fluids,
            ChangesAbout changes,
            List<String> asks,
            List<HookAbout> hooks) {
        /** Whether another version has the same for the game to take, which it only does while it opens. */
        boolean addsWhat(About other) {
            return blocks.equals(other.blocks)
                    && items.equals(other.items)
                    && commands.equals(other.commands)
                    && mobs.equals(other.mobs)
                    && fluids.equals(other.fluids)
                    && changes.equals(other.changes)
                    && hooks.equals(other.hooks);
        }
    }

    /**
     * @param boxes what it is made up of, from corner to corner in sixteenths, or null for a cube
     * @param solid whether things bump into it
     * @param clear whether what is behind it can be seen
     */
    record BlockAbout(
            String id,
            float hardness,
            int light,
            String sound,
            boolean front,
            boolean needsTool,
            List<LookAbout> looks,
            List<List<Float>> boxes,
            boolean solid,
            boolean clear,
            StorageAbout storage) {}

    /**
     * What a block holds.
     *
     * @param energy null when it holds none
     */
    record StorageAbout(List<SlotsAbout> slots, List<TankAbout> tanks, EnergyAbout energy) {
        /** Where the tank of that name is among them, or -1. */
        int tank(String id) {
            return tanks.stream().map(TankAbout::id).toList().indexOf(id);
        }

        int size() {
            return slots.stream().mapToInt(SlotsAbout::count).sum();
        }

        /** The first of the slots of that name, or -1. */
        int first(String id) {
            int first = 0;
            for (SlotsAbout each : slots) {
                if (each.id().equals(id)) {
                    return first;
                }
                first += each.count();
            }
            return -1;
        }

        SlotsAbout named(String id) {
            return slots.stream().filter(each -> each.id().equals(id)).findFirst().orElse(null);
        }

        /** Those that a slot is one of. */
        SlotsAbout of(int slot) {
            int left = slot;
            for (SlotsAbout each : slots) {
                if (left < each.count()) {
                    return each;
                }
                left -= each.count();
            }
            throw new IndexOutOfBoundsException(slot);
        }
    }

    /**
     * What holds a part of what is in a block. Who may do what with it goes by its kind, which is
     * {@code storage}, {@code input}, {@code output} or {@code private}.
     */
    private interface Part {
        String kind();

        default boolean letsPipesIn() {
            return kind().equals("storage") || kind().equals("input");
        }

        default boolean letsPipesOut() {
            return kind().equals("storage") || kind().equals("output");
        }
    }

    /**
     * Slots that are for the same.
     *
     * @param takes the items and, with a {@code #}, the tags that go in, or null for all
     */
    record SlotsAbout(String id, int count, String kind, List<String> takes) implements Part {
        /** Whether players may put it in. */
        boolean isFor(ItemStack stack) {
            return !kind.equals("output")
                    && (takes == null || takes.stream().anyMatch(name -> isCalled(stack, name)));
        }
    }

    /**
     * What a fluid goes in.
     *
     * @param holds how much, in thousandths of a bucket
     * @param takes the fluids and, with a {@code #}, the tags that go in, or null for all
     */
    record TankAbout(String id, int holds, String kind, List<String> takes) implements Part {
        /** Whether players may put it in. */
        boolean isFor(Fluid fluid) {
            return !kind.equals("output")
                    && (takes == null || takes.stream().anyMatch(name -> isCalled(fluid, name)));
        }
    }

    private static boolean isCalled(Fluid fluid, String name) {
        return name.startsWith("#")
                ? fluid.is(TagKey.create(Registries.FLUID, Identifier.tryParse(name.substring(1))))
                : BuiltInRegistries.FLUID.getKey(fluid).toString().equals(name);
    }

    /** @param name of an item or, with a {@code #}, of a tag */
    static boolean isCalled(ItemStack stack, String name) {
        return name.startsWith("#")
                ? stack.typeHolder().is(TagKey.create(Registries.ITEM, Identifier.tryParse(name.substring(1))))
                : BuiltInRegistries.ITEM.getKey(stack.getItem()).toString().equals(name);
    }

    /**
     * @param takes how much cables may bring in a tick
     * @param gives how much it gives to what is around it in a tick
     */
    record EnergyAbout(int holds, int takes, int gives) {}

    /** A look besides the plain one. */
    record LookAbout(String id, int light) {}

    /**
     * @param food null when it cannot be eaten
     * @param durability how often it can be used, or 0 when that does not matter
     * @param tool null when it is none
     * @param armor null when it is none
     */
    record ItemAbout(
            String id,
            int stack,
            boolean usable,
            Food food,
            boolean glint,
            boolean tooltip,
            int durability,
            ToolAbout tool,
            ArmorAbout armor) {}

    /**
     * @param wrong the tag of what it cannot break
     * @param bonus what the material adds to the damage
     * @param repair the tag of what mends it
     */
    record ToolAbout(
            String kind,
            String wrong,
            int durability,
            float speed,
            float bonus,
            int enchanting,
            String repair,
            float damage,
            float attacks) {}

    /** @param looks what it looks like when it is worn */
    record ArmorAbout(
            String piece,
            int protects,
            int lasts,
            int enchanting,
            float toughness,
            float steadiness,
            String repair,
            String looks) {}

    /**
     * A kind of creature.
     *
     * @param kind {@code monster} or {@code animal}
     * @param body which of the game's own it is built like, or {@code own}
     * @param box how wide and high it is when its body is {@code own}, or null
     * @param animations what those of its own body are called
     * @param size how large it is beside those
     * @param food what it is fed with, or null
     * @param sounds the creature that it sounds like
     * @param thinks whether the program is told of each one, once a second
     */
    record MobAbout(
            String id,
            String kind,
            String body,
            List<Float> box,
            List<String> animations,
            float health,
            float damage,
            float speed,
            float size,
            int experience,
            String food,
            String sounds,
            boolean thinks) {}

    /**
     * @param thick whether it flows like lava, and not like water
     * @param color what its pictures are colored with
     * @param flows whether it has another picture for where it flows
     */
    record FluidAbout(String id, int light, boolean thick, int color, boolean flows) {}

    /** What is different about things of others, by their whole names. */
    record ChangesAbout(
            Map<String, ItemChange> items, Map<String, BlockChange> blocks, Map<String, MobChange> mobs) {}

    // Null stands for what stays as it is.

    record ItemChange(Integer stack, Integer durability, Food food, Boolean glint) {}

    record BlockChange(Float hardness, Float resistance, Integer light) {}

    record MobChange(Float health, Float damage, Float speed, Float size) {}

    /** @param type the class whose method it is in */
    record HookAbout(String id, @SerializedName("class") String type) {}

    record Food(int hunger, float saturation, boolean always) {
        FoodProperties properties() {
            return new FoodProperties(hunger, saturation, always);
        }
    }

    record CommandAbout(String id, boolean op) {}

    static Content ofJar(Path jar) throws IOException {
        try (FileSystem files = FileSystems.newFileSystem(jar)) {
            return ofFolder(files.getPath("/"));
        }
    }

    static Content ofFolder(Path folder) throws IOException {
        String about = Files.readString(folder.resolve("krs/mod.json"));
        return new Content(
                new Gson().fromJson(about, About.class),
                Files.readAllBytes(folder.resolve("krs/mod.wasm")),
                sum(folder.resolve("assets")),
                sum(folder.resolve("data")));
    }

    private static long sum(Path folder) throws IOException {
        if (!Files.isDirectory(folder)) {
            return 0;
        }
        List<Path> files;
        try (Stream<Path> all = Files.walk(folder)) {
            files = all.filter(Files::isRegularFile).toList();
        }
        // Whatever the order they come in.
        long sum = 0;
        for (Path file : files) {
            CRC32C name = new CRC32C();
            name.update(folder.relativize(file).toString().replace('\\', '/').getBytes(StandardCharsets.UTF_8));
            CRC32C bytes = new CRC32C();
            bytes.update(Files.readAllBytes(file));
            sum += (name.getValue() << 32 | bytes.getValue()) * 0x9E3779B97F4A7C15L;
        }
        return sum;
    }
}
