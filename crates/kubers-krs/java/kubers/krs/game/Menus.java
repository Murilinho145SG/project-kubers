package kubers.krs.game;

import java.util.List;
import java.util.Set;
import java.util.stream.Collectors;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.capabilities.Capabilities;
import net.neoforged.neoforge.capabilities.RegisterCapabilitiesEvent;
import net.neoforged.neoforge.client.event.RegisterMenuScreensEvent;
import net.neoforged.neoforge.common.extensions.IMenuTypeExtension;
import net.neoforged.neoforge.network.event.RegisterPayloadHandlersEvent;
import net.neoforged.neoforge.registries.RegisterEvent;
import net.neoforged.neoforge.transfer.item.WorldlyContainerWrapper;

/** What the game has to know once for all blocks that hold something, and all screens. */
final class Menus {
    private static final Identifier STORAGE = Identifier.fromNamespaceAndPath("kubers_krs", "storage");
    private static final Identifier SCREEN = Identifier.fromNamespaceAndPath("kubers_krs", "screen");

    private final List<KrsMod> mods;
    private BlockEntityType<Storage> storage;
    private MenuType<KrsMenu> menu;

    /** @param mods all of them, which need not be there yet */
    Menus(List<KrsMod> mods) {
        this.mods = mods;
    }

    KrsMod mod(String id) {
        return mods.stream().filter(mod -> mod.id().equals(id)).findFirst().orElseThrow();
    }

    BlockEntityType<Storage> storage() {
        return storage;
    }

    MenuType<KrsMenu> type() {
        return menu;
    }

    void follow(IEventBus bus) {
        bus.addListener(RegisterCapabilitiesEvent.class, this::offer);
        bus.addListener(RegisterPayloadHandlersEvent.class, event -> event.registrar("1")
                .playToClient(
                        KrsMenu.NewText.TYPE,
                        KrsMenu.NewText.CODEC,
                        (text, context) -> text.show(context.player())));
    }

    /** Apart, for a server does not have these classes. */
    static final class OnClient {
        private OnClient() {}

        static void follow(IEventBus bus, Menus menus) {
            bus.addListener(RegisterMenuScreensEvent.class, event -> event.register(menus.type(), KrsScreen::new));
        }
    }

    /** @param blocks those of all mods, which are there by now */
    void register(RegisterEvent event, List<Block> blocks) {
        if (event.getRegistryKey().equals(Registries.BLOCK_ENTITY_TYPE)) {
            Set<Block> holding = blocks.stream()
                    .filter(block -> block instanceof KrsBlock own && own.storage() != null)
                    .collect(Collectors.toSet());
            storage = new BlockEntityType<>((pos, state) -> new Storage(storage, pos, state), holding);
            event.register(Registries.BLOCK_ENTITY_TYPE, STORAGE, () -> storage);
        } else if (event.getRegistryKey().equals(Registries.MENU)) {
            menu = IMenuTypeExtension.create((id, inventory, from) -> KrsMenu.shown(this, id, inventory, from));
            event.register(Registries.MENU, SCREEN, () -> menu);
        }
    }

    /** Lets the pipes and cables of other mods in. */
    private void offer(RegisterCapabilitiesEvent event) {
        event.registerBlockEntity(
                Capabilities.Item.BLOCK,
                storage,
                (Storage there, Direction side) ->
                        there.getContainerSize() == 0 ? null : new WorldlyContainerWrapper(there, side));
        event.registerBlockEntity(
                Capabilities.Fluid.BLOCK,
                storage,
                (Storage there, Direction side) ->
                        there.tanks().size() == 0 ? null : there.tanks().forPipes());
        event.registerBlockEntity(
                Capabilities.Energy.BLOCK, storage, (Storage there, Direction side) -> there.energyHandler());
    }
}
