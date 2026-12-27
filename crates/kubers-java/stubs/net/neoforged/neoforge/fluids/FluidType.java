package net.neoforged.neoforge.fluids;

import net.minecraft.sounds.SoundEvent;
import net.neoforged.neoforge.common.SoundAction;

public class FluidType {
    public FluidType(Properties properties) {}

    public static final class Properties {
        public static Properties create() {
            return null;
        }

        public Properties descriptionId(String text) {
            return null;
        }

        public Properties motionScale(double number) {
            return null;
        }

        public Properties canSwim(boolean flag) {
            return null;
        }

        public Properties canExtinguish(boolean flag) {
            return null;
        }

        public Properties canDrown(boolean flag) {
            return null;
        }

        public Properties supportsBoating(boolean flag) {
            return null;
        }

        public Properties sound(SoundAction soundAction, SoundEvent soundEvent) {
            return null;
        }

        public Properties lightLevel(int number) {
            return null;
        }

        public Properties density(int number) {
            return null;
        }

        public Properties temperature(int number) {
            return null;
        }

        public Properties viscosity(int number) {
            return null;
        }
    }
}
