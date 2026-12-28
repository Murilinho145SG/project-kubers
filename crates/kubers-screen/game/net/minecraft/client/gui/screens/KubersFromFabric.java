package net.minecraft.client.gui.screens;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.api.metadata.ModMetadata;
import net.fabricmc.loader.api.metadata.ModOrigin;
import net.fabricmc.loader.api.metadata.Person;

/** The mods of a game that has only Fabric's. What settings they have, only Mod Menu can tell. */
final class KubersFromFabric {
    private static final int ICON = 64;

    private KubersFromFabric() {}

    /** Not the game, Java and the loader, which pass for mods too, and not what other mods brought. */
    static List<KubersMod> all() {
        return FabricLoader.getInstance().getAllMods().stream()
                .filter(mod -> mod.getOrigin().getKind() == ModOrigin.Kind.PATH)
                .map(KubersFromFabric::describe)
                .toList();
    }

    private static KubersMod describe(ModContainer mod) {
        ModMetadata about = mod.getMetadata();
        return new KubersMod(
                about.getId(),
                about.getName(),
                about.getVersion().getFriendlyString(),
                String.join(", ", about.getLicense()),
                String.join(", ", about.getAuthors().stream().map(Person::getName).toList()),
                about.getDescription().strip(),
                about.getContact().get("homepage").map(KubersMod::site).orElse(null),
                () -> {
                    Path file = about.getIconPath(ICON).flatMap(mod::findPath).orElse(null);
                    return file == null ? null : Files.newInputStream(file);
                },
                null);
    }
}
