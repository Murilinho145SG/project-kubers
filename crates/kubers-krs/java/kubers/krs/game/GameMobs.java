package kubers.krs.game;

import java.util.List;
import java.util.UUID;
import java.util.function.ToIntFunction;
import kubers.krs.Event;
import kubers.krs.Mobs;
import kubers.krs.World;
import kubers.krs.World.Place;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;

/** The creatures in a world of the game. */
record GameMobs(GameWorld world) implements Mobs {
    /** Further away, the game does not have them move either. */
    private static final float FARTHEST = 128;

    private ServerLevel level() {
        return world.level();
    }

    @Override
    public List<Event.Mob> near(Place place, float distance, String kind) {
        float within = Math.min(distance, FARTHEST);
        Vec3 middle = Vec3.atCenterOf(pos(place));
        AABB around = AABB.ofSize(middle, within * 2, within * 2, within * 2);
        return level()
                .getEntities(
                        null,
                        around,
                        entity -> entity instanceof Mob
                                && entity.isAlive()
                                && entity.distanceToSqr(middle) <= within * within)
                .stream()
                .map(entity -> MobKind.told((Mob) entity))
                .filter(mob -> kind.isEmpty() || mob.kind().equals(kind))
                .toList();
    }

    private static EntityType<?> type(String kind) {
        Identifier id = Identifier.tryParse(kind);
        return id == null
                ? null
                : BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null);
    }

    @Override
    public boolean isKind(String kind) {
        return type(kind) != null;
    }

    @Override
    public Event.Mob summon(Place place, String kind) {
        EntityType<?> type = type(kind);
        BlockPos pos = pos(place);
        if (type == null || !level().isInWorldBounds(pos) || !level().isLoaded(pos)) {
            return null;
        }
        if (!(type.create(level(), null, pos, EntitySpawnReason.MOB_SUMMONED, false, false) instanceof Mob mob)) {
            return null;
        }
        // The mod wants it there, so it does not vanish when players are far away.
        mob.setPersistenceRequired();
        return level().addFreshEntity(mob) ? MobKind.told(mob) : null;
    }

    @Override
    public Place placeOf(UUID mob) {
        Mob found = find(mob);
        return found == null ? null : GameWorld.place(found.blockPosition());
    }

    @Override
    public float health(UUID mob) {
        Mob found = find(mob);
        return found == null ? 0 : found.getHealth();
    }

    @Override
    public int heal(UUID mob, float halfHearts) {
        return with(mob, found -> {
            found.heal(halfHearts);
            return World.DONE;
        });
    }

    @Override
    public int hurt(UUID mob, float halfHearts) {
        return with(mob, found -> {
            found.hurtServer(level(), found.damageSources().magic(), halfHearts);
            return World.DONE;
        });
    }

    @Override
    public int effect(UUID mob, String effect, int seconds, int strength) {
        return with(mob, found -> GameWorld.giveEffect(found, effect, seconds, strength));
    }

    @Override
    public int walkTo(UUID mob, Place place, float speed) {
        return with(mob, found ->
                found.getNavigation().moveTo(place.x() + 0.5, place.y(), place.z() + 0.5, speed)
                        ? World.DONE
                        : World.OUT_OF_REACH);
    }

    @Override
    public int move(UUID mob, Place place) {
        BlockPos pos = pos(place);
        return with(mob, found -> {
            if (!level().isInWorldBounds(pos) || !level().isLoaded(pos)) {
                return World.OUT_OF_REACH;
            }
            found.getNavigation().stop();
            found.teleportTo(place.x() + 0.5, place.y(), place.z() + 0.5);
            return World.DONE;
        });
    }

    @Override
    public int attack(UUID mob, UUID whom) {
        return with(mob, found -> {
            if (!(level().getEntity(whom) instanceof LivingEntity target) || !target.isAlive()) {
                return World.OUT_OF_REACH;
            }
            found.setTarget(target);
            return World.DONE;
        });
    }

    @Override
    public int calm(UUID mob) {
        return with(mob, found -> {
            found.setTarget(null);
            found.getNavigation().stop();
            return World.DONE;
        });
    }

    @Override
    public int name(UUID mob, String name) {
        return with(mob, found -> {
            found.setCustomName(name.isEmpty() ? null : Component.literal(name));
            return World.DONE;
        });
    }

    @Override
    public int play(UUID mob, String animation) {
        return with(mob, found -> {
            if (!(found instanceof MobKind.One one)) {
                return World.NOT_YOURS;
            }
            return one.kind().play(found, animation) ? World.DONE : World.UNKNOWN_NAME;
        });
    }

    @Override
    public int remove(UUID mob) {
        return with(mob, found -> {
            found.discard();
            return World.DONE;
        });
    }

    private Mob find(UUID id) {
        return level().getEntity(id) instanceof Mob mob && mob.isAlive() ? mob : null;
    }

    private int with(UUID id, ToIntFunction<Mob> does) {
        Mob found = find(id);
        return found == null ? World.OUT_OF_REACH : does.applyAsInt(found);
    }

    private static BlockPos pos(Place place) {
        return new BlockPos(place.x(), place.y(), place.z());
    }
}
