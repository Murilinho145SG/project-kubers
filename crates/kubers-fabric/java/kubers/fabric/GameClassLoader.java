package kubers.fabric;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.net.URL;
import java.net.URLClassLoader;
import java.net.URLConnection;
import java.net.JarURLConnection;
import java.security.CodeSource;
import java.security.cert.Certificate;
import java.util.Collections;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.Enumeration;

/**
 * Loads the game, its libraries and the mods, all together, so that mods can change any of them.
 *
 * <p>Java's own loader could load the game too. Only what kubers itself runs on is left to it, for
 * there must not be two of that.
 */
public final class GameClassLoader extends URLClassLoader {
    static {
        registerAsParallelCapable();
    }

    /** What the mods and kubers have to share, down to the very same classes. */
    private static final List<String> SHARED = List.of(
            "java.",
            "kubers.",
            "net.fabricmc.api.",
            "net.fabricmc.loader.",
            "org.objectweb.asm.",
            "org.spongepowered.asm.",
            "org.spongepowered.include.",
            "org.spongepowered.tools.");

    /** Classes Mixin makes up for the mods' use, in a package next to its own. */
    private static final String MADE_UP = "org.spongepowered.asm.synthetic.";

    /**
     * The one class of kubers that logs, and so is loaded here. Mods extend Log4j with classes that
     * they bring, and there may only be one Log4j, or two would write the same file.
     */
    public static final String LOGGER = "kubers.fabric.mixin.MixinLogger";

    private final ClassLoader shared = GameClassLoader.class.getClassLoader();
    private final Map<URL, CodeSource> sources = new ConcurrentHashMap<>();
    private final List<ClassChange> beforeMixins;
    private volatile ClassChange mixins;

    GameClassLoader(List<URL> places, ClassChange... beforeMixins) {
        super("kubers", places.toArray(URL[]::new), GameClassLoader.class.getClassLoader());
        this.beforeMixins = List.of(beforeMixins);
    }

    /** Has all classes loaded from now on go through Mixin. */
    void changeWith(ClassChange mixins) {
        this.mixins = mixins;
    }

    /** Whether the class is there already, too late to be changed. */
    public boolean isLoaded(String name) {
        synchronized (getClassLoadingLock(name)) {
            return findLoadedClass(name) != null;
        }
    }

    /**
     * Gives a class as it is before Mixin, or null when there is no such class.
     *
     * @param changed whether to apply the changes that come before
     */
    public byte[] read(String name, boolean changed) {
        URL place = getResource(name.replace('.', '/') + ".class");
        byte[] bytes = place == null ? null : read(place);
        return changed && !isShared(name) ? change(name, bytes) : bytes;
    }

    private byte[] change(String name, byte[] bytes) {
        byte[] changed = bytes;
        for (ClassChange change : beforeMixins) {
            changed = changed == null ? null : change.apply(name, changed);
        }
        return changed;
    }

    @Override
    protected Class<?> loadClass(String name, boolean resolve) throws ClassNotFoundException {
        if (isShared(name)) {
            return shared.loadClass(name);
        }
        synchronized (getClassLoadingLock(name)) {
            Class<?> type = findLoadedClass(name);
            if (type == null) {
                type = findOwn(name);
            }
            if (type == null) {
                // Java's own, beyond java.*
                type = shared.loadClass(name);
            }
            if (resolve) {
                resolveClass(type);
            }
            return type;
        }
    }

    @Override
    protected Class<?> findClass(String name) throws ClassNotFoundException {
        Class<?> type = findOwn(name);
        if (type == null) {
            throw new ClassNotFoundException(name);
        }
        return type;
    }

    private Class<?> findOwn(String name) {
        String path = name.replace('.', '/') + ".class";
        URL place = name.equals(LOGGER) ? shared.getResource(path) : findResource(path);
        byte[] bytes = place == null ? null : change(name, read(place));
        ClassChange last = mixins;
        if (last != null) {
            // Mixin makes some classes up, which are in no jar.
            bytes = last.apply(name, bytes);
        }
        if (bytes == null) {
            return null;
        }
        // Getting the mixins ready may have loaded the class by now.
        Class<?> loaded = findLoadedClass(name);
        return loaded != null ? loaded : defineClass(name, bytes, 0, bytes.length, sourceOf(place));
    }

    private static boolean isShared(String name) {
        if (name.startsWith(MADE_UP) || name.equals(LOGGER)) {
            return false;
        }
        for (String prefix : SHARED) {
            if (name.startsWith(prefix)) {
                return true;
            }
        }
        return false;
    }

    /** Which jar a class came from: some mods look for themselves this way. */
    private CodeSource sourceOf(URL place) {
        if (place == null) {
            return null;
        }
        try {
            URLConnection connection = place.openConnection();
            URL jar = connection instanceof JarURLConnection inJar ? inJar.getJarFileURL() : place;
            return sources.computeIfAbsent(jar, url -> new CodeSource(url, (Certificate[]) null));
        } catch (IOException error) {
            throw new UncheckedIOException(error);
        }
    }

    private static byte[] read(URL place) {
        try (InputStream stream = place.openStream()) {
            return stream.readAllBytes();
        } catch (IOException error) {
            throw new UncheckedIOException("cannot read " + place, error);
        }
    }

    @Override
    public URL getResource(String name) {
        URL own = findResource(name);
        return own != null ? own : shared.getResource(name);
    }

    @Override
    public Enumeration<URL> getResources(String name) throws IOException {
        // Java's loader sees the game too, and everything would come up twice.
        Set<URL> places = new LinkedHashSet<>(Collections.list(findResources(name)));
        places.addAll(Collections.list(shared.getResources(name)));
        return Collections.enumeration(places);
    }
}
