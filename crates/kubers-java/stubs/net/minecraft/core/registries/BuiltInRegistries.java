package net.minecraft.core.registries;

import net.minecraft.commands.synchronization.ArgumentTypeInfo;
import net.minecraft.core.DefaultedRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.particles.ParticleType;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.material.Fluid;

public class BuiltInRegistries {
    public static final DefaultedRegistry<Block> BLOCK = absent();
    public static final DefaultedRegistry<Item> ITEM = absent();
    public static final Registry<SoundEvent> SOUND_EVENT = absent();
    public static final Registry<BlockEntityType<?>> BLOCK_ENTITY_TYPE = absent();
    public static final Registry<ArgumentTypeInfo<?, ?>> COMMAND_ARGUMENT_TYPE = absent();

    public static final Registry<Attribute> ATTRIBUTE = absent();
    public static final Registry<MobEffect> MOB_EFFECT = absent();
    public static final Registry<ParticleType<?>> PARTICLE_TYPE = absent();
    public static final DefaultedRegistry<EntityType<?>> ENTITY_TYPE = absent();

    private static <T> T absent() {
        return null;
    }

    public static final DefaultedRegistry<Fluid> FLUID = null;
}
