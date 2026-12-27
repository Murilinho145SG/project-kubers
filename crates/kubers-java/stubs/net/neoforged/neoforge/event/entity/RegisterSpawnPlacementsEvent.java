package net.neoforged.neoforge.event.entity;

import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.SpawnPlacementType;
import net.minecraft.world.entity.SpawnPlacements;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.Event;

public class RegisterSpawnPlacementsEvent extends Event {
    public <T extends Entity> void register(
            EntityType<T> type,
            SpawnPlacementType where,
            Heightmap.Types height,
            SpawnPlacements.SpawnPredicate<T> when,
            Operation operation) {}

    public enum Operation {
        REPLACE
    }
}
