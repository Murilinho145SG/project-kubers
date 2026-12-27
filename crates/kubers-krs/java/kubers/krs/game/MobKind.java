package kubers.krs.game;

import kubers.krs.Event;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.MobCategory;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.ai.goal.FloatGoal;
import net.minecraft.world.entity.ai.goal.LookAtPlayerGoal;
import net.minecraft.world.entity.ai.goal.MeleeAttackGoal;
import net.minecraft.world.entity.ai.goal.RandomLookAroundGoal;
import net.minecraft.world.entity.ai.goal.WaterAvoidingRandomStrollGoal;
import net.minecraft.world.entity.ai.goal.target.HurtByTargetGoal;
import net.minecraft.world.entity.animal.Animal;
import net.minecraft.world.entity.player.Player;

/** A kind of creature that a mod adds, and what all of them have in common. */
final class MobKind {
    private static final int SECOND = 20;

    /** One of the creatures, on both sides. */
    interface One {
        MobKind kind();

        Playing playing();
    }

    /** On the player's side, which animation a creature was last told to show, and since when. */
    static final class Playing {
        private String animation;
        private int start;

        /** Takes what {@link MobKind#play} sent, and gives whether it was that. */
        boolean take(MobKind kind, Mob mob, byte event) {
            int index = -1 - event;
            if (index < 0 || index >= kind.about.animations().size()) {
                return false;
            }
            animation = kind.about.animations().get(index);
            start = mob.tickCount;
            return true;
        }

        String animation() {
            return animation;
        }

        float since(Mob mob, float partial) {
            return mob.tickCount - start + partial;
        }
    }

    private final KrsMod mod;
    private final Content.MobAbout about;
    private final Identifier id;
    private EntityType<? extends Mob> type;

    MobKind(KrsMod mod, Content.MobAbout about) {
        this.mod = mod;
        this.about = about;
        id = Identifier.fromNamespaceAndPath(mod.id(), about.id());
    }

    Content.MobAbout about() {
        return about;
    }

    Identifier id() {
        return id;
    }

    EntityType<? extends Mob> type() {
        return type;
    }

    boolean isMonster() {
        return about.kind().equals("monster");
    }

    /** The game takes a type only while it takes all others. */
    EntityType<? extends Mob> makeType() {
        type = isMonster()
                ? finish(EntityType.Builder.<KrsMonster>of(
                                (type, level) -> new KrsMonster(this, type, level), MobCategory.MONSTER)
                        .notInPeaceful())
                : finish(EntityType.Builder.<KrsAnimal>of(
                        (type, level) -> new KrsAnimal(this, type, level), MobCategory.CREATURE));
        return type;
    }

    private <T extends Mob> EntityType<T> finish(EntityType.Builder<T> builder) {
        EntityType.Builder<T> sized =
                switch (about.body()) {
                    case "pig" -> builder.sized(0.9F, 0.9F);
                    case "cow" -> builder.sized(0.9F, 1.4F);
                    case "chicken" -> builder.sized(0.4F, 0.7F);
                    case "spider" -> builder.sized(1.4F, 0.9F);
                    case "creeper" -> builder.sized(0.6F, 1.7F);
                    case "own" -> builder.sized(about.box().get(0), about.box().get(1));
                    default -> builder.sized(0.6F, 1.95F);
                };
        return sized.clientTrackingRange(8).build(ResourceKey.create(Registries.ENTITY_TYPE, id));
    }

    AttributeSupplier attributes() {
        AttributeSupplier.Builder kept =
                isMonster() ? Mob.createMobAttributes() : Animal.createAnimalAttributes();
        return kept
                .add(Attributes.MAX_HEALTH, about.health())
                .add(Attributes.ATTACK_DAMAGE, about.damage())
                .add(Attributes.MOVEMENT_SPEED, about.speed())
                .add(Attributes.SCALE, about.size())
                .add(Attributes.FOLLOW_RANGE, 24)
                .build();
    }

    /** What monsters do as well as animals. */
    void addGoals(PathfinderMob mob) {
        mob.goalSelector.addGoal(0, new FloatGoal(mob));
        if (about.damage() > 0) {
            mob.goalSelector.addGoal(2, new MeleeAttackGoal(mob, 1.2, false));
            mob.targetSelector.addGoal(1, new HurtByTargetGoal(mob));
        }
        mob.goalSelector.addGoal(6, new WaterAvoidingRandomStrollGoal(mob, 1));
        mob.goalSelector.addGoal(7, new LookAtPlayerGoal(mob, Player.class, 8));
        mob.goalSelector.addGoal(8, new RandomLookAroundGoal(mob));
    }

    /** The one of {@code ambient}, {@code hurt} and {@code death}, or null when it is silent then. */
    SoundEvent sound(String when) {
        Identifier sounds = Identifier.parse(about.sounds());
        return BuiltInRegistries.SOUND_EVENT
                .getOptional(Identifier.fromNamespaceAndPath(
                        sounds.getNamespace(), "entity." + sounds.getPath() + "." + when))
                .orElse(null);
    }

    static Event.Mob told(Mob mob) {
        return new Event.Mob(
                mob.getUUID(),
                BuiltInRegistries.ENTITY_TYPE.getKey(mob.getType()).toString());
    }

    boolean used(Mob mob, Player player, InteractionHand hand) {
        return hand == InteractionHand.MAIN_HAND
                && mob.level() instanceof ServerLevel level
                && mod.tell(
                        level,
                        Event.mobUsed(told(mob), GameWorld.place(mob.blockPosition()), KrsMod.who(player)),
                        player);
    }

    /** @param before how healthy it was */
    void hurt(ServerLevel level, Mob mob, float before, DamageSource source) {
        if (mob.isAlive()) {
            LivingEntity by = source.getEntity() instanceof LivingEntity living ? living : null;
            Event.Who player = by instanceof Player found ? KrsMod.who(found) : null;
            float lost = Math.max(before - mob.getHealth(), 0);
            mod.wake(level, Event.mobHurt(told(mob), GameWorld.place(mob.blockPosition()), lost, player));
        }
    }

    /** Has all players see one of its body's animations, and gives whether it has that. */
    boolean play(Mob mob, String animation) {
        int index = about.animations().indexOf(animation);
        if (index < 0) {
            return false;
        }
        // The game itself uses only numbers over 0.
        mob.level().broadcastEntityEvent(mob, (byte) (-1 - index));
        return true;
    }

    void died(Mob mob) {
        if (mob.level() instanceof ServerLevel level) {
            mod.wake(level, Event.mobDied(told(mob), GameWorld.place(mob.blockPosition())));
        }
    }

    void removed(Mob mob, Entity.RemovalReason why) {
        // Those that are only not loaded any more come back.
        if (why.shouldDestroy() && mob.level() instanceof ServerLevel level) {
            mod.wake(level, Event.mobGone(told(mob)));
        }
    }

    void think(ServerLevel level, Mob mob) {
        // Not all of them in the same tick.
        if (about.thinks() && (mob.tickCount + mob.getUUID().hashCode()) % SECOND == 0) {
            mod.wake(level, Event.mobThinks(told(mob), GameWorld.place(mob.blockPosition())));
        }
    }
}
