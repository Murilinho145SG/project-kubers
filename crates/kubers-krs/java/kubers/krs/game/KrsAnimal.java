package kubers.krs.game;

import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.AgeableMob;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.ai.goal.BreedGoal;
import net.minecraft.world.entity.ai.goal.FollowParentGoal;
import net.minecraft.world.entity.ai.goal.PanicGoal;
import net.minecraft.world.entity.ai.goal.TemptGoal;
import net.minecraft.world.entity.animal.Animal;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

/** A creature of a mod that stays, and has young when it is fed. */
final class KrsAnimal extends Animal implements MobKind.One {
    private final MobKind kind;
    private final MobKind.Playing playing = new MobKind.Playing();

    KrsAnimal(MobKind kind, EntityType<KrsAnimal> type, Level level) {
        super(type, level);
        this.kind = kind;
        // The game only asks for the size again when it changes later.
        refreshDimensions();
        // Not where the game asks for them, for the kind is not known by then.
        if (level instanceof ServerLevel) {
            kind.addGoals(this);
            if (kind.about().damage() == 0) {
                goalSelector.addGoal(1, new PanicGoal(this, 1.5));
            }
            goalSelector.addGoal(3, new BreedGoal(this, 1));
            goalSelector.addGoal(4, new TemptGoal(this, 1.1, this::isFood, false));
            goalSelector.addGoal(5, new FollowParentGoal(this, 1.1));
        }
    }

    @Override
    public boolean isFood(ItemStack stack) {
        String food = kind.about().food();
        return food != null && Content.isCalled(stack, food);
    }

    @Override
    public AgeableMob getBreedOffspring(ServerLevel level, AgeableMob other) {
        return (AgeableMob) kind.type().create(level, EntitySpawnReason.BREEDING);
    }

    @Override
    public MobKind kind() {
        return kind;
    }

    @Override
    public MobKind.Playing playing() {
        return playing;
    }

    @Override
    public void handleEntityEvent(byte event) {
        if (!playing.take(kind, this, event)) {
            super.handleEntityEvent(event);
        }
    }

    @Override
    public boolean doHurtTarget(ServerLevel level, Entity target) {
        kind.play(this, "attack");
        return super.doHurtTarget(level, target);
    }

    @Override
    protected SoundEvent getAmbientSound() {
        return kind.sound("ambient");
    }

    @Override
    protected SoundEvent getHurtSound(DamageSource source) {
        return kind.sound("hurt");
    }

    @Override
    protected SoundEvent getDeathSound() {
        return kind.sound("death");
    }

    @Override
    protected int getBaseExperienceReward(ServerLevel level) {
        return kind.about().experience();
    }

    @Override
    public InteractionResult mobInteract(Player player, InteractionHand hand) {
        return kind.used(this, player, hand) ? InteractionResult.SUCCESS : super.mobInteract(player, hand);
    }

    @Override
    public boolean hurtServer(ServerLevel level, DamageSource source, float amount) {
        float before = getHealth();
        boolean isHurt = super.hurtServer(level, source, amount);
        if (isHurt) {
            kind.hurt(level, this, before, source);
        }
        return isHurt;
    }

    @Override
    public void die(DamageSource source) {
        // The game may say so more than once.
        boolean isNew = !dead;
        super.die(source);
        if (isNew && dead) {
            kind.died(this);
        }
    }

    @Override
    public void onRemoval(Entity.RemovalReason reason) {
        super.onRemoval(reason);
        kind.removed(this, reason);
    }

    @Override
    protected void customServerAiStep(ServerLevel level) {
        super.customServerAiStep(level);
        kind.think(level, this);
    }
}
