package kubers.boost;

import java.io.IOException;
import java.io.InputStream;
import java.util.HashMap;
import java.util.Map;
import java.util.jar.JarEntry;
import java.util.jar.JarFile;
import java.util.jar.JarInputStream;

/**
 * Loads what edits the game's classes, ASM among it, where nobody else sees it: the game and its
 * loader bring an ASM of their own.
 */
public final class EditorLoader extends ClassLoader {
    private final Map<String, byte[]> classes = new HashMap<>();

    private EditorLoader() {
        super("kubers-editor", ClassLoader.getPlatformClassLoader());
    }

    /** Takes the classes from the jar that kubers' own jar carries. */
    public static ClassLoader open(JarFile jar) throws IOException {
        EditorLoader loader = new EditorLoader();
        try (InputStream file = jar.getInputStream(jar.getEntry("editor.jar"));
                JarInputStream editor = new JarInputStream(file)) {
            JarEntry entry;
            while ((entry = editor.getNextJarEntry()) != null) {
                String name = entry.getName();
                if (name.endsWith(".class")) {
                    String type = name.substring(0, name.length() - ".class".length());
                    loader.classes.put(type.replace('/', '.'), editor.readAllBytes());
                }
            }
        }
        return loader;
    }

    @Override
    protected Class<?> findClass(String name) throws ClassNotFoundException {
        byte[] bytes = classes.remove(name);
        if (bytes == null) {
            throw new ClassNotFoundException(name);
        }
        return defineClass(name, bytes, 0, bytes.length);
    }
}
