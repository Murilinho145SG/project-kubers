package kubers.krs.game;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.storage.LevelResource;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.AddPackFindersEvent;
import net.neoforged.neoforge.event.level.LevelEvent;
import net.neoforged.neoforge.event.server.ServerAboutToStartEvent;
import net.neoforged.neoforge.event.server.ServerStoppedEvent;
import net.neoforged.neoforge.registries.RegisterEvent;

/** Brings kubers' own mods into the game. */
@Mod("kubers_krs")
public final class KrsMods {
    private record Added(Identifier id, Block block) {}

    /** What the creative inventory shows, in order. */
    private final List<ItemLike> shown = new ArrayList<>();

    private final List<KrsMod> mods = new ArrayList<>();
    private final List<Added> blocks = new ArrayList<>();
    private final Turns turns = new Turns();
    private MinecraftServer server;

    public KrsMods(IEventBus bus) throws IOException {
        Path list = Path.of(System.getProperty("kubers.krs"));
        Reloads reloads = new Reloads(list.resolveSibling("reload"));
        for (String jar : Files.readAllLines(list)) {
            Content content = Content.ofJar(Path.of(jar));
            KrsMod mod = new KrsMod(content, turns);
            mod.start();
            mods.add(mod);
            reloads.add(mod, content);
        }
        bus.addListener(RegisterEvent.class, this::register);
        bus.addListener(AddPackFindersEvent.class, event -> event.addRepositorySource(reloads::offer));
        followWorlds(reloads);
        new Happenings(mods, turns).follow();
        reloads.watch();
    }

    /** What mods remember belongs to a world, and goes with it. */
    private void followWorlds(Reloads reloads) {
        NeoForge.EVENT_BUS.addListener(ServerAboutToStartEvent.class, event -> {
            server = event.getServer();
            Path world = server.getWorldPath(LevelResource.ROOT);
            mods.forEach(mod -> mod.open(world));
            reloads.setServer(server);
        });
        NeoForge.EVENT_BUS.addListener(LevelEvent.Save.class, event -> {
            // Every dimension is saved, one after the other.
            if (server != null && event.getLevel() == server.overworld()) {
                mods.forEach(KrsMod::save);
            }
        });
        NeoForge.EVENT_BUS.addListener(ServerStoppedEvent.class, event -> {
            reloads.setServer(null);
            turns.clear();
            server = null;
        });
    }

    private void register(RegisterEvent event) {
        if (event.getRegistryKey().equals(Registries.BLOCK)) {
            for (KrsMod mod : mods) {
                for (Content.BlockAbout about : mod.about().blocks()) {
                    Identifier id = Identifier.fromNamespaceAndPath(mod.id(), about.id());
                    Block block = KrsBlock.of(mod, id, about);
                    event.register(Registries.BLOCK, id, () -> block);
                    blocks.add(new Added(id, block));
                }
            }
        } else if (event.getRegistryKey().equals(Registries.ITEM)) {
            for (Added added : blocks) {
                event.register(Registries.ITEM, added.id(), () -> item(added));
                shown.add(added.block());
            }
            for (KrsMod mod : mods) {
                for (Content.ItemAbout about : mod.about().items()) {
                    Identifier id = Identifier.fromNamespaceAndPath(mod.id(), about.id());
                    boolean isUsed = about.usable() || about.food() != null;
                    Item item = isUsed ? new KrsItem(mod, id, about) : new Item(KrsItem.properties(id, about));
                    event.register(Registries.ITEM, id, () -> item);
                    shown.add(item);
                }
            }
        } else if (event.getRegistryKey().equals(Registries.CREATIVE_MODE_TAB) && !shown.isEmpty()) {
            event.register(
                    Registries.CREATIVE_MODE_TAB, Identifier.fromNamespaceAndPath("kubers_krs", "mods"), this::tab);
        }
    }

    private static Item item(Added added) {
        return new BlockItem(
                added.block(),
                new Item.Properties()
                        .setId(ResourceKey.create(Registries.ITEM, added.id()))
                        .useBlockDescriptionPrefix());
    }

    private CreativeModeTab tab() {
        return CreativeModeTab.builder()
                .title(Component.translatable("kubers_krs.tab"))
                .icon(() -> new ItemStack(shown.getFirst()))
                .displayItems((parameters, output) -> shown.forEach(output::accept))
                .build();
    }
}
