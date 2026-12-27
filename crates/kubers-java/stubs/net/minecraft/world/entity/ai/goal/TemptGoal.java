package net.minecraft.world.entity.ai.goal;

import java.util.function.Predicate;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.item.ItemStack;

public class TemptGoal extends Goal {
    public TemptGoal(PathfinderMob mob, double speed, Predicate<ItemStack> items, boolean shy) {}
}
