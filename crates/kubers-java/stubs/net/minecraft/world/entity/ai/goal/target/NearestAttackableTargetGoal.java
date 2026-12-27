package net.minecraft.world.entity.ai.goal.target;

import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.goal.Goal;

public class NearestAttackableTargetGoal<T extends LivingEntity> extends Goal {
    public NearestAttackableTargetGoal(Mob mob, Class<T> what, boolean seen) {}
}
