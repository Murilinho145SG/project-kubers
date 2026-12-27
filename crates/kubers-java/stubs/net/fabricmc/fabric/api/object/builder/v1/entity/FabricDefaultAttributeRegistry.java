package net.fabricmc.fabric.api.object.builder.v1.entity;

import java.util.function.Predicate;
import net.fabricmc.fabric.api.event.Event;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;

public final class FabricDefaultAttributeRegistry {
    public static final Event<ModifyDefaultAttribute> MODIFY = null;

    public interface ModifyDefaultAttribute {
        void modify(ModifyContext context);
    }

    public interface ModifyContext {
        void modify(Predicate<EntityType<? extends LivingEntity>> which, ModifyConsumer change);
    }

    public interface ModifyConsumer {
        void accept(EntityType<? extends LivingEntity> type, AttributeSupplier.Builder builder);
    }
}
