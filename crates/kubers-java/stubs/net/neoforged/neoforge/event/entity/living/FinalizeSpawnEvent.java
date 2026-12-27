package net.neoforged.neoforge.event.entity.living;

import net.neoforged.bus.api.ICancellableEvent;

public class FinalizeSpawnEvent extends MobSpawnEvent implements ICancellableEvent {
    public void setSpawnCancelled(boolean flag) {}
}
