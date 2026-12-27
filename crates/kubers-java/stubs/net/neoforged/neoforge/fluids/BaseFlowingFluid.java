package net.neoforged.neoforge.fluids;

import java.util.function.Supplier;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.LiquidBlock;
import net.minecraft.world.level.material.FlowingFluid;
import net.minecraft.world.level.material.Fluid;

public abstract class BaseFlowingFluid extends FlowingFluid {
    public static class Source extends BaseFlowingFluid {
        public Source(Properties properties) {}
    }

    public static class Properties {
        public Properties(
                Supplier<? extends FluidType> supplier, Supplier<? extends Fluid> supplier2, Supplier<? extends Fluid> supplier3) {}

        public Properties bucket(Supplier<? extends Item> supplier) {
            return null;
        }

        public Properties block(Supplier<? extends LiquidBlock> supplier) {
            return null;
        }

        public Properties slopeFindDistance(int number) {
            return null;
        }

        public Properties levelDecreasePerBlock(int number) {
            return null;
        }

        public Properties tickRate(int number) {
            return null;
        }

        public Properties explosionResistance(float number) {
            return null;
        }
    }

    public static class Flowing extends BaseFlowingFluid {
        public Flowing(Properties properties) {}
    }
}
