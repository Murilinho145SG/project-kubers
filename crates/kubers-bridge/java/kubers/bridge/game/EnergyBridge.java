package kubers.bridge.game;

import java.util.function.Supplier;
import net.fabricmc.fabric.impl.transfer.compat.FabricItemAccess;
import net.fabricmc.fabric.impl.transfer.compat.NeoContainerItemContext;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.capabilities.Capabilities;
import net.neoforged.neoforge.capabilities.RegisterCapabilitiesEvent;
import net.neoforged.neoforge.transfer.energy.EnergyHandler;
import team.reborn.energy.api.EnergyStorage;

/**
 * Lets machines of one kind power those of the other. Mods that exist for both loaders count one
 * unit of either energy as one of the other, and so does this.
 */
final class EnergyBridge {
    /**
     * Whether an answer is being looked for on the other side. Both sides ask each other for what
     * they do not know, and would go on doing so forever.
     */
    private static final ThreadLocal<Boolean> ASKING = ThreadLocal.withInitial(() -> false);

    private EnergyBridge() {}

    static void build(IEventBus bus) {
        // Last, for a mod's own answer comes before one from the other side.
        bus.addListener(EventPriority.LOWEST, RegisterCapabilitiesEvent.class, EnergyBridge::offerToNeoForge);
        offerToFabric();
    }

    private static void offerToNeoForge(RegisterCapabilitiesEvent event) {
        for (Block block : BuiltInRegistries.BLOCK) {
            event.registerBlock(
                    Capabilities.Energy.BLOCK,
                    (level, pos, state, entity, side) ->
                            toNeoForge(ask(() -> EnergyStorage.SIDED.find(level, pos, state, entity, side))),
                    block);
        }
        for (Item item : BuiltInRegistries.ITEM) {
            event.registerItem(
                    Capabilities.Energy.ITEM,
                    (stack, access) -> access == null
                            ? null
                            : toNeoForge(
                                    ask(() -> EnergyStorage.ITEM.find(stack, new NeoContainerItemContext(access)))),
                    item);
        }
    }

    private static void offerToFabric() {
        EnergyStorage.SIDED.registerFallback((level, pos, state, entity, side) ->
                toFabric(ask(() -> Capabilities.Energy.BLOCK.getCapability(level, pos, state, entity, side))));
        EnergyStorage.ITEM.registerFallback((stack, context) ->
                toFabric(ask(() -> Capabilities.Energy.ITEM.getCapability(stack, new FabricItemAccess(context)))));
    }

    private static <T> T ask(Supplier<T> other) {
        if (ASKING.get()) {
            return null;
        }
        ASKING.set(true);
        try {
            return other.get();
        } finally {
            ASKING.set(false);
        }
    }

    private static EnergyHandler toNeoForge(EnergyStorage storage) {
        return storage == null ? null : new FabricEnergy(storage);
    }

    private static EnergyStorage toFabric(EnergyHandler handler) {
        return handler == null ? null : new NeoForgeEnergy(handler);
    }
}
