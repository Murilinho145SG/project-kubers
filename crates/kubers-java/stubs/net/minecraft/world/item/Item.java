package net.minecraft.world.item;

import net.minecraft.core.component.DataComponentType;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.context.UseOnContext;
import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.Level;

public class Item implements ItemLike {
    public Item(Properties properties) {}

    public InteractionResult use(Level level, Player player, InteractionHand hand) {
        return null;
    }

    public InteractionResult useOn(UseOnContext context) {
        return null;
    }

    public ItemStack finishUsingItem(ItemStack stack, Level level, LivingEntity by) {
        return null;
    }

    public static class Properties {
        public Properties food(FoodProperties food) {
            return null;
        }

        public <T> Properties component(DataComponentType<T> type, T value) {
            return null;
        }

        public Properties setId(ResourceKey<Item> id) {
            return null;
        }

        public Properties stacksTo(int count) {
            return null;
        }

        public Properties useBlockDescriptionPrefix() {
            return null;
        }
    }
}
