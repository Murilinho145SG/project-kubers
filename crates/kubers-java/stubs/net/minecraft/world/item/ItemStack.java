package net.minecraft.world.item;

import com.mojang.serialization.Codec;
import net.minecraft.core.Holder;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.level.ItemLike;

public final class ItemStack {
    public ItemStack(ItemLike item) {}

    public ItemStack(ItemLike item, int count) {}

    public boolean isEmpty() {
        return false;
    }

    public Item getItem() {
        return null;
    }

    public int getMaxStackSize() {
        return 0;
    }

    public static final ItemStack EMPTY = new ItemStack(null);

    public int getCount() {
        return 0;
    }

    public void setCount(int count) {}

    public ItemStack copy() {
        return null;
    }

    public ItemStack copyWithCount(int count) {
        return null;
    }

    public void grow(int count) {}

    public Holder<Item> typeHolder() {
        return null;
    }

    public static boolean isSameItemSameComponents(ItemStack one, ItemStack other) {
        return false;
    }

    public void hurtAndBreak(int amount, LivingEntity by, InteractionHand hand) {}
}
