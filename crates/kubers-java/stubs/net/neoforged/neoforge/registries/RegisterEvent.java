package net.neoforged.neoforge.registries;

import java.util.function.Supplier;
import net.minecraft.core.Registry;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.neoforged.bus.api.Event;

public class RegisterEvent extends Event {
    // Not public until GameEdits has made it so.
    public RegisterEvent(ResourceKey<? extends Registry<?>> key, Registry<?> registry) {}

    public ResourceKey<? extends Registry<?>> getRegistryKey() {
        return null;
    }

    public <T> void register(ResourceKey<? extends Registry<T>> registry, Identifier id, Supplier<T> value) {}
}
