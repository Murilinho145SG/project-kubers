package net.neoforged.neoforgespi.locating;

public record ModFileDiscoveryAttributes(IModFile parent) {
    public static final ModFileDiscoveryAttributes DEFAULT = new ModFileDiscoveryAttributes(null);
}
