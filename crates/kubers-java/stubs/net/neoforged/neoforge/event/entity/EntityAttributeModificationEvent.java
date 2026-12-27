package net.neoforged.neoforge.event.entity;

import net.minecraft.core.Holder;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.neoforged.bus.api.Event;

public class EntityAttributeModificationEvent extends Event {
    public void add(EntityType<? extends LivingEntity> entityType, Holder<Attribute> holder, double number) {}
}
