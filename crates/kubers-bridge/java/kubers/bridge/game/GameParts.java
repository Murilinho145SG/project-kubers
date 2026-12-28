package kubers.bridge.game;

import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.PreparableReloadListener;
import net.neoforged.neoforge.common.ModConfigSpec;
import net.neoforged.neoforge.client.gui.PictureInPictureRendererRegistration;

/** What the game's and NeoForge's own code calls since {@code GameEdits} has changed it. */
public final class GameParts {
    private GameParts() {}

    /**
     * What draws the small scenes in the interface. NeoForge has the game make several of each,
     * so in the place of one stands what makes them. That is also what a second interface has to
     * be given, and the only thing mods use the map for.
     */
    public static Map<Class<?>, Object> pictureRenderers(List<PictureInPictureRendererRegistration<?>> makers) {
        Map<Class<?>, Object> renderers = new HashMap<>();
        for (PictureInPictureRendererRegistration<?> maker : makers) {
            renderers.put(maker.stateClass(), maker);
        }
        return renderers;
    }

    /**
     * A name for something that wants to know when resources are loaded. NeoForge has them all
     * named, but Fabric's mods may add theirs without a name.
     *
     * @param known the name NeoForge has for it, or null
     */
    public static Identifier nameOf(Identifier known, PreparableReloadListener listener) {
        if (known != null) {
            return known;
        }
        // Two of a kind are still two.
        String name = listener.getClass().getName() + "/" + Integer.toHexString(System.identityHashCode(listener));
        return Identifier.fromNamespaceAndPath(
                "kubers", name.toLowerCase(Locale.ROOT).replaceAll("[^a-z0-9/._-]", "_"));
    }

    /** Which page of the creative tabs is open. Before there are any, it is the first. */
    public static int numberOf(List<?> pages, Object open) {
        return Math.max(0, pages.indexOf(open));
    }

    /** Whether a mod's settings still have to be read, so that nothing can be said about them. */
    public static boolean isUnread(ModConfigSpec settings) {
        return settings != null && !settings.isLoaded();
    }

    /** Notes which point of interest a block is, and gives the other one that it was before. */
    public static Object notePoint(Map<Object, Object> points, Object block, Object point) {
        Object before = points.put(block, point);
        return point.equals(before) ? null : before;
    }

    /**
     * Whether a packet may be sent: when the other side knows it, or none of NeoForge's mods does.
     *
     * @param registered the packets of NeoForge's mods by name, for each state of a connection
     */
    public static boolean maySend(Object name, boolean known, Map<?, ? extends Map<?, ?>> registered) {
        return known || registered.values().stream().noneMatch(packets -> packets.containsKey(name));
    }

    /** The places that packs come from, with one more, whether or not they can be added to. */
    public static Set<Object> withSource(Set<Object> sources, Object source) {
        Set<Object> more = new LinkedHashSet<>(sources);
        more.add(source);
        return more;
    }
}
