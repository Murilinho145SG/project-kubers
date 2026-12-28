package kubers.bridge.game;

import java.io.IOException;
import java.net.URI;
import java.nio.file.FileSystemAlreadyExistsException;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import net.fabricmc.api.DedicatedServerModInitializer;
import net.fabricmc.api.EnvType;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.impl.object.builder.FabricBlockEntityTypeImpl;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.api.metadata.ModOrigin;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.ModList;
import net.neoforged.fml.common.Mod;
import net.neoforged.neoforge.capabilities.RegisterCapabilitiesEvent;
import net.neoforged.neoforge.event.entity.EntityAttributeModificationEvent;
import net.neoforged.neoforge.registries.GameData;
import net.neoforged.neoforge.registries.RegisterEvent;

/** Runs the Fabric mods' code when its time has come. */
@Mod("kubers_bridge")
public final class GuestMods {
    /** The blocks of Fabric's mods. */
    private final List<Block> blocks = new ArrayList<>();

    public GuestMods(IEventBus bus) {
        openJars();
        bus.addListener(EventPriority.LOWEST, RegisterEvent.class, event -> {
            if (event.getRegistryKey().identifier().equals(lastRegistry())) {
                Set<Block> others = new HashSet<>();
                BuiltInRegistries.BLOCK.forEach(others::add);
                start();
                for (Block block : BuiltInRegistries.BLOCK) {
                    if (!others.contains(block)) {
                        blocks.add(block);
                    }
                }
            }
        });
        // Last, for a mod's own answer comes first.
        bus.addListener(
                EventPriority.LOWEST, RegisterCapabilitiesEvent.class, event -> ContainerBridge.offer(event, blocks));
        bus.addListener(EventPriority.LOWEST, EntityAttributeModificationEvent.class, CreatureBridge::modify);
        // The energy that Fabric's mods share is not part of its API: one of them brings it.
        if (FabricLoader.getInstance().isModLoaded("team_reborn_energy")) {
            EnergyBridge.build(bus);
        }
    }

    /**
     * Opens the jars of all mods for as long as the game runs, as Fabric Loader does. Its port tells
     * where a mod's file is, but only in a jar that is open. Mod Menu closed the game without its icons.
     */
    private static void openJars() {
        FabricLoader.getInstance().getAllMods().stream()
                .map(ModContainer::getOrigin)
                .filter(origin -> origin.getKind() == ModOrigin.Kind.PATH)
                .flatMap(origin -> origin.getPaths().stream())
                .distinct()
                .filter(Files::isRegularFile)
                .toList()
                .parallelStream()
                .forEach(GuestMods::openJar);
    }

    private static void openJar(Path jar) {
        try {
            FileSystems.newFileSystem(URI.create("jar:" + jar.toUri()), Map.of());
        } catch (FileSystemAlreadyExistsException error) {
            // A mod was faster.
        } catch (IOException error) {
            System.err.println("kubers: cannot open " + jar.getFileName() + " for its mod: " + error);
        }
    }

    /**
     * Fabric's mods add to all registries at once, whereas NeoForge's do so one registry at a time.
     * With the last one it is all still open, all of NeoForge's things are there, and what
     * NeoForge does next with every block and item covers Fabric's too.
     */
    private static Identifier lastRegistry() {
        Identifier last = null;
        for (Identifier registry : GameData.getRegistrationOrder()) {
            last = registry;
        }
        return last;
    }

    /**
     * Mods may give a kind of block entity more blocks. The port of Fabric's API only has that take
     * effect once the game is there, but mods count on it right away.
     */
    private static void addBlocksToTypes() {
        for (BlockEntityType<?> type : BuiltInRegistries.BLOCK_ENTITY_TYPE) {
            ((FabricBlockEntityTypeImpl) type).modifyValidBlocks();
        }
    }

    /**
     * The port of Fabric's API keeps new kinds of command arguments until their registry's turn,
     * which was before any of Fabric's mods started. So it gets another turn, for what came since.
     */
    private static void addArguments() {
        Registry<?> arguments = BuiltInRegistries.COMMAND_ARGUMENT_TYPE;
        ModList.get()
                .getModContainerById("fabric_command_api_v2")
                .ifPresent(api -> api.getEventBus().post(new RegisterEvent(arguments.key(), arguments)));
    }

    /** Clients start the rest later, from {@code Hooks}. */
    private static void start() {
        FabricLoader fabric = FabricLoader.getInstance();
        fabric.invokeEntrypoints("main", ModInitializer.class, ModInitializer::onInitialize);
        addBlocksToTypes();
        addArguments();
        if (fabric.getEnvironmentType() == EnvType.SERVER) {
            fabric.invokeEntrypoints(
                    "server", DedicatedServerModInitializer.class, DedicatedServerModInitializer::onInitializeServer);
        }
    }
}
