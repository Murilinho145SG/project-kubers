package net.neoforged.neoforge.common;

import java.util.Map;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;

public class CommonHooks {
    public static Map<EntityType<? extends LivingEntity>, AttributeSupplier> getAttributesView() {
        return null;
    }
}
