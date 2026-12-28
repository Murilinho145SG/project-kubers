package net.neoforged.fml;

import java.util.List;
import java.util.Optional;
import net.neoforged.neoforgespi.language.IModInfo;

public class ModList {
    public static ModList get() {
        return null;
    }

    public List<IModInfo> getMods() {
        return null;
    }

    public Optional<? extends ModContainer> getModContainerById(String id) {
        return null;
    }
}
