package kubers.bridge.game;

import java.util.HashMap;
import java.util.Map;
import java.util.function.Predicate;
import net.fabricmc.fabric.api.object.builder.v1.entity.FabricDefaultAttributeRegistry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.neoforged.neoforge.common.CommonHooks;
import net.neoforged.neoforge.event.entity.EntityAttributeModificationEvent;

/**
 * Has the attributes that Fabric's mods give to all creatures reach those of NeoForge's mods too.
 *
 * <p>The port of Fabric's API only goes through the game's own list, and NeoForge keeps the creatures
 * of its mods in another. A mod that counts on its attribute being there would then close the world
 * at the first such creature.
 */
final class CreatureBridge implements FabricDefaultAttributeRegistry.ModifyContext {
    private final Map<EntityType<? extends LivingEntity>, AttributeSupplier> creatures =
            new HashMap<>(CommonHooks.getAttributesView());

    private CreatureBridge() {}

    static void modify(EntityAttributeModificationEvent event) {
        CreatureBridge changed = new CreatureBridge();
        FabricDefaultAttributeRegistry.MODIFY.invoker().modify(changed);
        CommonHooks.getAttributesView()
                .forEach((type, before) -> tell(event, type, before, changed.creatures.get(type)));
    }

    @Override
    public void modify(
            Predicate<EntityType<? extends LivingEntity>> which,
            FabricDefaultAttributeRegistry.ModifyConsumer change) {
        creatures.replaceAll((type, attributes) -> {
            if (!which.test(type)) {
                return attributes;
            }
            AttributeSupplier.Builder builder = new AttributeSupplier.Builder(attributes);
            change.accept(type, builder);
            return builder.build();
        });
    }

    /** Only what is new, so that what NeoForge's mods change stays theirs. */
    private static void tell(
            EntityAttributeModificationEvent event,
            EntityType<? extends LivingEntity> type,
            AttributeSupplier before,
            AttributeSupplier after) {
        BuiltInRegistries.ATTRIBUTE
                .listElements()
                .filter(attribute -> after.hasAttribute(attribute)
                        && !(before.hasAttribute(attribute)
                                && before.getBaseValue(attribute) == after.getBaseValue(attribute)))
                .forEach(attribute -> event.add(type, attribute, after.getBaseValue(attribute)));
    }
}
