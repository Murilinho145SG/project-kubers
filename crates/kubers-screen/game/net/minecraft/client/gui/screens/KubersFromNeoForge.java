package net.minecraft.client.gui.screens;

import java.net.URL;
import java.util.List;
import java.util.function.UnaryOperator;
import net.neoforged.fml.ModList;
import net.neoforged.neoforge.client.gui.IConfigScreenFactory;
import net.neoforged.neoforgespi.language.IModInfo;

/** The mods of a game that NeoForge runs. Those of Fabric are among them, for kubers made them so. */
final class KubersFromNeoForge {
    private KubersFromNeoForge() {}

    static List<KubersMod> all() {
        return ModList.get().getMods().stream()
                .filter(KubersFromNeoForge::isThePlayers)
                .map(KubersFromNeoForge::describe)
                .toList();
    }

    /** Not the game, the loader, what other mods brought or what kubers did. */
    private static boolean isThePlayers(IModInfo mod) {
        String id = mod.getModId();
        return !id.equals("minecraft")
                && !id.equals("neoforge")
                && !id.startsWith("kubers_")
                && mod.getOwningFile().getFile().getDiscoveryAttributes().parent() == null
                && !Boolean.TRUE.equals(mod.getModProperties().get("kubers:bundled"));
    }

    private static KubersMod describe(IModInfo mod) {
        return new KubersMod(
                mod.getModId(),
                mod.getDisplayName(),
                mod.getVersion().toString(),
                mod.getOwningFile().getLicense(),
                authors(mod),
                mod.getDescription().strip(),
                mod.getModURL().map(URL::toString).map(KubersMod::site).orElse(null),
                () -> {
                    String file = mod.getConfig().<String>getConfigElement("iconFile")
                            .or(mod::getLogoFile)
                            .orElse(null);
                    return file == null ? null : mod.getOwningFile().getFile().getContents().openFile(file);
                },
                settings(mod));
    }

    /** A name, or a list of them. */
    private static String authors(IModInfo mod) {
        Object authors = mod.getConfig().getConfigElement("authors").orElse("");
        return authors instanceof List<?> several
                ? String.join(", ", several.stream().map(String::valueOf).toList())
                : authors.toString();
    }

    private static UnaryOperator<Screen> settings(IModInfo mod) {
        return IConfigScreenFactory.getForMod(mod)
                .<UnaryOperator<Screen>>map(factory -> parent -> ModList.get()
                        .getModContainerById(mod.getModId())
                        .map(container -> factory.createScreen(container, parent))
                        .orElse(parent))
                .orElse(null);
    }
}
