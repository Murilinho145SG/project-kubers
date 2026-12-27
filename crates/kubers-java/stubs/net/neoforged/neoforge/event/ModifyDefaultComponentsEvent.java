package net.neoforged.neoforge.event;

import java.util.function.Consumer;
import net.minecraft.core.component.DataComponentMap.Builder;
import net.minecraft.world.level.ItemLike;
import net.neoforged.bus.api.Event;

public final class ModifyDefaultComponentsEvent extends Event {
    public void modify(ItemLike itemLike, Initializer initializer) {}

    public void modify(ItemLike itemLike, Consumer<Builder> consumer) {}

    public interface Initializer {}
}
