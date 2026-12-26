package net.minecraft.core;

import java.util.ArrayList;
import java.util.List;

public class HolderSet {
    public static class Named {
        public final List<Runnable> invalidationCallbacks = new ArrayList<>();

        public void addInvalidationListener(Runnable listener) {
            invalidationCallbacks.add(listener);
        }
    }
}
