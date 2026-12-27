package net.minecraft.server.packs.repository;

import java.util.List;
import net.minecraft.network.chat.Component;
import net.minecraft.server.packs.PackLocationInfo;
import net.minecraft.server.packs.PackSelectionConfig;
import net.minecraft.world.flag.FeatureFlagSet;

public class Pack {
    public Pack(PackLocationInfo location, ResourcesSupplier resources, Metadata metadata, PackSelectionConfig selection) {}

    public interface ResourcesSupplier {}

    public record Metadata(
            Component description,
            PackCompatibility compatibility,
            FeatureFlagSet requestedFeatures,
            List<String> overlays,
            boolean isHidden) {}

    public enum Position {
        TOP,
        BOTTOM
    }
}
