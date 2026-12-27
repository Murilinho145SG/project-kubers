package net.neoforged.neoforge.event.entity.living;

import net.minecraft.world.damagesource.DamageSource;
import net.neoforged.bus.api.ICancellableEvent;

public class LivingIncomingDamageEvent extends LivingEvent implements ICancellableEvent {
    public DamageSource getSource() {
        return null;
    }

    public float getAmount() {
        return 0;
    }

    public void setAmount(float number) {}
}
