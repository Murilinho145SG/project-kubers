package kubers.krs.game;

import java.util.List;
import java.util.Map;
import java.util.function.BiConsumer;
import java.util.function.Function;
import net.minecraft.core.Holder;
import net.minecraft.core.Registry;
import net.minecraft.core.component.DataComponentMap;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.ai.attributes.DefaultAttributes;
import net.minecraft.world.item.component.Consumables;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.event.lifecycle.FMLCommonSetupEvent;
import net.neoforged.neoforge.event.ModifyDefaultComponentsEvent;
import net.neoforged.neoforge.event.entity.EntityAttributeModificationEvent;

/** Makes the things of the game and of other mods as different as mods want them. */
record Changes(List<KrsMod> mods) {
    void follow(IEventBus bus) {
        bus.addListener(ModifyDefaultComponentsEvent.class, event -> each(
                Content.ChangesAbout::items,
                BuiltInRegistries.ITEM,
                (item, change) -> event.modify(item, (DataComponentMap.Builder made) -> change(made, change))));
        bus.addListener(EntityAttributeModificationEvent.class, event -> each(
                Content.ChangesAbout::mobs, BuiltInRegistries.ENTITY_TYPE, (type, change) -> change(
                        event, type, change)));
        // Once the blocks of all mods are there.
        bus.addListener(FMLCommonSetupEvent.class, event -> event.enqueueWork(() -> each(
                Content.ChangesAbout::blocks, BuiltInRegistries.BLOCK, Changes::change)));
    }

    private <T, C> void each(
            Function<Content.ChangesAbout, Map<String, C>> changes, Registry<T> registry, BiConsumer<T, C> does) {
        for (KrsMod mod : mods) {
            changes.apply(mod.about().changes()).forEach((name, change) -> {
                T found = GameWorld.find(registry, name);
                if (found == null) {
                    // It may be of a mod that is not there, which is no mistake.
                    mod.log().warn("There is no {} for {} to change", name, mod.name());
                } else {
                    does.accept(found, change);
                }
            });
        }
    }

    private static void change(DataComponentMap.Builder item, Content.ItemChange change) {
        if (change.stack() != null) {
            item.set(DataComponents.MAX_STACK_SIZE, change.stack());
        }
        if (change.durability() != null) {
            item.set(DataComponents.MAX_STACK_SIZE, 1);
            item.set(DataComponents.MAX_DAMAGE, change.durability());
            item.set(DataComponents.DAMAGE, 0);
        }
        if (change.food() != null) {
            item.set(DataComponents.FOOD, change.food().properties());
            item.set(DataComponents.CONSUMABLE, Consumables.DEFAULT_FOOD);
        }
        if (change.glint() != null) {
            item.set(DataComponents.ENCHANTMENT_GLINT_OVERRIDE, change.glint());
        }
    }

    @SuppressWarnings("unchecked")
    private static void change(
            EntityAttributeModificationEvent event, EntityType<?> type, Content.MobChange change) {
        if (DefaultAttributes.hasSupplier(type)) {
            EntityType<? extends LivingEntity> living = (EntityType<? extends LivingEntity>) type;
            set(event, living, Attributes.MAX_HEALTH, change.health());
            set(event, living, Attributes.ATTACK_DAMAGE, change.damage());
            set(event, living, Attributes.MOVEMENT_SPEED, change.speed());
            set(event, living, Attributes.SCALE, change.size());
        }
    }

    private static void set(
            EntityAttributeModificationEvent event,
            EntityType<? extends LivingEntity> type,
            Holder<Attribute> attribute,
            Float value) {
        if (value != null) {
            event.add(type, attribute, value);
        }
    }

    private static void change(Block block, Content.BlockChange change) {
        if (change.resistance() != null) {
            block.explosionResistance = change.resistance();
        }
        for (BlockState state : block.getStateDefinition().getPossibleStates()) {
            if (change.hardness() != null) {
                state.destroySpeed = change.hardness();
            }
            if (change.light() != null) {
                state.lightEmission = change.light();
            }
        }
    }
}
