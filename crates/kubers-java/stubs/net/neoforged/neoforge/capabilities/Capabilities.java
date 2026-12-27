package net.neoforged.neoforge.capabilities;

import net.minecraft.core.Direction;
import net.neoforged.neoforge.transfer.ResourceHandler;
import net.neoforged.neoforge.transfer.access.ItemAccess;
import net.neoforged.neoforge.transfer.energy.EnergyHandler;
import net.neoforged.neoforge.transfer.fluid.FluidResource;
import net.neoforged.neoforge.transfer.item.ItemResource;

public final class Capabilities {
    public static final class Item {
        public static final BlockCapability<ResourceHandler<ItemResource>, Direction> BLOCK = new BlockCapability<>();
    }

    public static final class Energy {
        public static final BlockCapability<EnergyHandler, Direction> BLOCK = new BlockCapability<>();
        public static final ItemCapability<EnergyHandler, ItemAccess> ITEM = new ItemCapability<>();
    }

    public static final class Fluid {
        public static final BlockCapability<ResourceHandler<FluidResource>, Direction> BLOCK = null;
    }
}
