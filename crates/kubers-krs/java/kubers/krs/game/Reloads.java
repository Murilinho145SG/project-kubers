package kubers.krs.game;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.function.Consumer;
import java.util.stream.Stream;
import kubers.krs.Failure;
import net.minecraft.ChatFormatting;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.packs.PackLocationInfo;
import net.minecraft.server.packs.PackSelectionConfig;
import net.minecraft.server.packs.PathPackResources;
import net.minecraft.server.packs.repository.Pack;
import net.minecraft.server.packs.repository.PackCompatibility;
import net.minecraft.server.packs.repository.PackSource;
import net.minecraft.world.flag.FeatureFlagSet;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.loading.FMLEnvironment;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;

/**
 * Takes over new versions of mods while the game runs. {@code kubers dev} puts each in a folder of
 * its own here, and then writes a file to say that it is all there.
 */
final class Reloads {
    private static final Logger LOG = LogManager.getLogger("kubers");
    private static final long PAUSE = 300;

    private final Path folder;
    private final Path signal;
    private final Map<String, KrsMod> mods = new HashMap<>();
    /** What the game has of each mod now. */
    private final Map<String, Content> known = new HashMap<>();

    private volatile MinecraftServer server;

    Reloads(Path folder) {
        this.folder = folder;
        signal = folder.resolve("changed.txt");
    }

    void add(KrsMod mod, Content content) {
        mods.put(mod.id(), mod);
        known.put(mod.id(), content);
    }

    /** @param server the one of the open world, or null */
    void setServer(MinecraftServer server) {
        this.server = server;
    }

    void watch() {
        Thread.ofPlatform().daemon().name("kubers reloads").start(() -> {
            String last = "";
            try {
                while (true) {
                    Thread.sleep(PAUSE);
                    String now = Files.exists(signal) ? Files.readString(signal) : last;
                    if (!now.equals(last)) {
                        last = now;
                        takeOver();
                    }
                }
            } catch (InterruptedException end) {
                Thread.currentThread().interrupt();
            } catch (IOException error) {
                LOG.error("New versions of mods are not taken over any more", error);
            }
        });
    }

    private List<Path> folders() throws IOException {
        if (!Files.isDirectory(folder)) {
            return List.of();
        }
        try (Stream<Path> all = Files.list(folder)) {
            return all.filter(Files::isDirectory).sorted().toList();
        }
    }

    private void takeOver() throws IOException {
        boolean assets = false;
        boolean data = false;
        for (Path each : folders()) {
            Content next = Content.ofFolder(each);
            Content.About about = next.about();
            KrsMod mod = mods.get(about.id());
            if (mod == null) {
                tell(ChatFormatting.YELLOW, "kubers_krs.new_mod", about.name());
                continue;
            }
            Content last = known.put(mod.id(), next);
            mod.show(about.screens());
            if (!Arrays.equals(next.program(), last.program())) {
                replace(mod, next.program());
            }
            if (!about.addsWhat(last.about()) && !about.addsWhat(mod.about())) {
                tell(ChatFormatting.YELLOW, "kubers_krs.new_blocks", mod.name());
            }
            assets |= next.assets() != last.assets();
            data |= next.data() != last.data();
        }
        if (assets && FMLEnvironment.getDist() == Dist.CLIENT) {
            OnClient.reload();
            tell(ChatFormatting.GREEN, "kubers_krs.new_assets");
        }
        MinecraftServer server = this.server;
        if (data && server != null) {
            server.execute(() -> {
                server.getPackRepository().reload();
                server.reloadResources(server.getPackRepository().getSelectedIds());
            });
        }
    }

    private void replace(KrsMod mod, byte[] program) {
        long start = System.nanoTime();
        try {
            mod.replace(program);
            long took = (System.nanoTime() - start) / 1_000_000;
            mod.log().info("The new version of {} took over in {} ms", mod.name(), took);
            tell(ChatFormatting.GREEN, "kubers_krs.new_version", mod.name());
        } catch (Failure failure) {
            mod.log().error("The new version of {} cannot start: {}", mod.name(), failure.getMessage(), failure);
            tell(ChatFormatting.RED, "kubers_krs.bad_version", mod.name(), failure.getMessage());
        }
    }

    private void tell(ChatFormatting style, String message, Object... values) {
        MinecraftServer server = this.server;
        if (server != null) {
            Component text = Component.translatable(message, values).withStyle(style);
            server.execute(() -> server.getPlayerList().broadcastSystemMessage(text, false));
        }
    }

    /** Offers the files of the new versions to the game, over those that it started with. */
    void offer(Consumer<Pack> packs) {
        try {
            for (Path each : folders()) {
                String id = "kubers_krs/" + each.getFileName();
                packs.accept(new Pack(
                        new PackLocationInfo(id, Component.literal(id), PackSource.BUILT_IN, Optional.empty()),
                        new PathPackResources.PathResourcesSupplier(each),
                        new Pack.Metadata(
                                Component.translatable("kubers_krs.pack"),
                                PackCompatibility.COMPATIBLE,
                                FeatureFlagSet.of(),
                                List.of(),
                                true),
                        new PackSelectionConfig(true, Pack.Position.TOP, true)));
            }
        } catch (IOException error) {
            LOG.error("Cannot read {}", folder, error);
        }
    }

    /** Apart, for a server does not have these classes. */
    private static final class OnClient {
        static void reload() {
            Minecraft game = Minecraft.getInstance();
            game.execute(game::reloadResourcePacks);
        }
    }
}
