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
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.Block;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import net.neoforged.neoforge.registries.RegisterEvent;

/** Brings kubers' own mods into the game. */
@Mod("kubers_krs")
public final class KrsMods {
    private record Added(Identifier id, Block block) {}

    private final List<KrsMod> mods = new ArrayList<>();
    private final List<Added> blocks = new ArrayList<>();

    public KrsMods(IEventBus bus) throws IOException {
        for (String jar : Files.readAllLines(Path.of(System.getProperty("kubers.krs")))) {
            KrsMod mod = KrsMod.read(Path.of(jar));
            mod.start();
            mods.add(mod);
        }
        bus.addListener(RegisterEvent.class, this::register);
    }

    private void register(RegisterEvent event) {
        if (event.getRegistryKey().equals(Registries.BLOCK)) {
            for (KrsMod mod : mods) {
                for (KrsMod.BlockAbout about : mod.about().blocks()) {
                    Identifier id = Identifier.fromNamespaceAndPath(mod.about().id(), about.id());
                    Block block = new KrsBlock(mod, id, about);
                    event.register(Registries.BLOCK, id, () -> block);
                    blocks.add(new Added(id, block));
                }
            }
        } else if (event.getRegistryKey().equals(Registries.ITEM)) {
            for (Added added : blocks) {
                event.register(Registries.ITEM, added.id(), () -> item(added));
            }
        } else if (event.getRegistryKey().equals(Registries.CREATIVE_MODE_TAB) && !blocks.isEmpty()) {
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
                .icon(() -> new ItemStack(blocks.getFirst().block()))
                .displayItems((parameters, output) -> blocks.forEach(added -> output.accept(added.block())))
                .build();
    }
}
