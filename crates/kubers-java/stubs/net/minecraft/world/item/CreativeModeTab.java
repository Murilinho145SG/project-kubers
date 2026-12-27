package net.minecraft.world.item;

import java.util.function.Supplier;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.ItemLike;

public class CreativeModeTab {
    public static Builder builder() {
        return null;
    }

    public static class Builder {
        public Builder title(Component title) {
            return null;
        }

        public Builder icon(Supplier<ItemStack> icon) {
            return null;
        }

        public Builder displayItems(DisplayItemsGenerator items) {
            return null;
        }

        public CreativeModeTab build() {
            return null;
        }
    }

    public interface DisplayItemsGenerator {
        void accept(ItemDisplayParameters parameters, Output output);
    }

    public record ItemDisplayParameters() {}

    public interface Output {
        default void accept(ItemLike item) {}
    }
}
