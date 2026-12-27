package net.neoforged.neoforge.event.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.neoforged.bus.api.Event;

public class EntityAttributeCreationEvent extends Event {
    public void put(EntityType<? extends LivingEntity> type, AttributeSupplier attributes) {}
}
