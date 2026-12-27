package net.minecraft.world.level;

import java.util.List;
import java.util.UUID;
import java.util.function.Predicate;
import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceKey;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.neoforged.neoforge.capabilities.BlockCapability;

public abstract class Level implements LevelAccessor {
    @Override
    public void playSound(
            Entity except, BlockPos pos, SoundEvent sound, SoundSource source, float volume, float pitch) {}

    public boolean isClientSide() {
        return false;
    }

    public boolean isInWorldBounds(BlockPos pos) {
        return false;
    }

    public boolean isLoaded(BlockPos pos) {
        return false;
    }

    public BlockState getBlockState(BlockPos pos) {
        return null;
    }

    public boolean setBlockAndUpdate(BlockPos pos, BlockState state) {
        return false;
    }

    public ResourceKey<Level> dimension() {
        return null;
    }

    public long getGameTime() {
        return 0;
    }

    public boolean isBrightOutside() {
        return false;
    }

    public boolean isRaining() {
        return false;
    }

    public boolean hasNeighborSignal(BlockPos pos) {
        return false;
    }

    public int getMaxLocalRawBrightness(BlockPos pos) {
        return 0;
    }

    public boolean destroyBlock(BlockPos pos, boolean drops) {
        return false;
    }

    public void explode(Entity by, double x, double y, double z, float power, ExplosionInteraction interaction) {}

    public enum ExplosionInteraction {
        BLOCK
    }

    public BlockEntity getBlockEntity(BlockPos pos) {
        return null;
    }

    public <T, C> T getCapability(BlockCapability<T, C> capability, BlockPos pos, C context) {
        return null;
    }

    public Entity getEntity(UUID id) {
        return null;
    }

    public List<Entity> getEntities(Entity except, AABB inside, Predicate<? super Entity> which) {
        return null;
    }

    public void broadcastEntityEvent(Entity entity, byte event) {}
}
