package net.neoforged.neoforgespi.locating;

public interface IOrderedProvider {
    int HIGHEST_SYSTEM_PRIORITY = 1000;
    default int getPriority() {
        return 0;
    }
}
