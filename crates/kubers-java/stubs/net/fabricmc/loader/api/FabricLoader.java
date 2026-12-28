package net.fabricmc.loader.api;

import java.util.Collection;
import java.util.function.Consumer;
import net.fabricmc.api.EnvType;

public interface FabricLoader {
    static FabricLoader getInstance() {
        return null;
    }
    <T> void invokeEntrypoints(String key, Class<T> type, Consumer<? super T> invoker);
    boolean isModLoaded(String id);
    EnvType getEnvironmentType();

    Collection<ModContainer> getAllMods();
}
