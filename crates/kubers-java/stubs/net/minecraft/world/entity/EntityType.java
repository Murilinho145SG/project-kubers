package net.minecraft.world.entity;

import java.util.function.Consumer;
import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.Level;

public class EntityType<T extends Entity> {
    public T create(
            ServerLevel level,
            Consumer<T> change,
            BlockPos pos,
            EntitySpawnReason why,
            boolean centered,
            boolean lifted) {
        return null;
    }

    public T create(Level level, EntitySpawnReason why) {
        return null;
    }

    public interface EntityFactory<T extends Entity> {
        T create(EntityType<T> type, Level level);
    }

    public static class Builder<T extends Entity> {
        public static <T extends Entity> Builder<T> of(EntityFactory<T> makes, MobCategory category) {
            return null;
        }

        public Builder<T> sized(float width, float height) {
            return null;
        }

        public Builder<T> clientTrackingRange(int chunks) {
            return null;
        }

        public Builder<T> notInPeaceful() {
            return null;
        }

        public EntityType<T> build(ResourceKey<EntityType<?>> id) {
            return null;
        }
    }
}
