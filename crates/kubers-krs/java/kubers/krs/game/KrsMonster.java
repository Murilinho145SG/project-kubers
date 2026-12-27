package kubers.krs.game;

import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal;
import net.minecraft.world.entity.monster.Monster;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;

/** A creature of a mod that goes for players. */
final class KrsMonster extends Monster implements MobKind.One {
    private final MobKind kind;
    private final MobKind.Playing playing = new MobKind.Playing();

    KrsMonster(MobKind kind, EntityType<KrsMonster> type, Level level) {
        super(type, level);
        this.kind = kind;
        // The game only asks for the size again when it changes later.
        refreshDimensions();
        // Not where the game asks for them, for the kind is not known by then.
        if (level instanceof ServerLevel) {
            kind.addGoals(this);
            if (kind.about().damage() > 0) {
                targetSelector.addGoal(2, new NearestAttackableTargetGoal<>(this, Player.class, true));
            }
        }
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
    protected InteractionResult mobInteract(Player player, InteractionHand hand) {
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
