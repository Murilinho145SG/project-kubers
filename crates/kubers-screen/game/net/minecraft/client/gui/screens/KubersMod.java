package net.minecraft.client.gui.screens;

import java.io.IOException;
import java.io.InputStream;
import java.net.URI;
import java.util.Locale;
import java.util.function.UnaryOperator;

/**
 * A mod as the list shows it, whichever loader it is for.
 *
 * @param license what it says of it, or empty
 * @param authors by name, or empty
 * @param site where to read more, or null
 * @param icon opens its picture
 * @param settings makes the screen with its settings, given the one to go back to, or null
 */
record KubersMod(
        String id,
        String name,
        String version,
        String license,
        String authors,
        String description,
        URI site,
        Icon icon,
        UnaryOperator<Screen> settings) {
    /** Opens a picture, or gives null when there is none. */
    interface Icon {
        InputStream open() throws IOException;
    }

    /** Its version and its license. Many licenses are not told, and loaders then say so in a word. */
    String about() {
        boolean isKnown = !license.isBlank() && !license.equalsIgnoreCase("unknown");
        return isKnown ? version + " \u00b7 " + license : version;
    }

    /** The address of a site, if it is one that a browser opens. Mods write anything there. */
    static URI site(String address) {
        try {
            URI site = new URI(address.strip());
            return "https".equals(site.getScheme()) || "http".equals(site.getScheme()) ? site : null;
        } catch (java.net.URISyntaxException error) {
            return null;
        }
    }

    boolean isSought(String text) {
        String sought = text.strip().toLowerCase(Locale.ROOT);
        return (name + " " + id + " " + authors).toLowerCase(Locale.ROOT).contains(sought);
    }
}
