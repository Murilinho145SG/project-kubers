package kubers.neoforge;

import java.io.IOException;
import java.io.InputStream;
import java.lang.instrument.ClassFileTransformer;
import java.nio.charset.StandardCharsets;
import java.security.ProtectionDomain;

/**
 * Keeps mods working that were built before NeoForge changed something. Betas do that between two
 * of the same Minecraft, and of the mods a player has, some want what is new and some what is gone.
 *
 * <p>Apart from the edits, which need ASM: that comes with NeoForge, and is not there yet when this
 * is made.
 */
final class OldMods implements ClassFileTransformer {
    /** What no mod is in. */
    private static final String[] OTHERS = {
        "java/", "jdk/", "sun/", "com/mojang/", "net/minecraft/", "net/neoforged/"
    };

    @Override
    public byte[] transform(
            ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
        if (name == null || loader == null || redefined != null) {
            return null;
        }
        for (String other : OTHERS) {
            if (name.startsWith(other)) {
                return null;
            }
        }
        // This looks at every class of every mod, and Java is fast at finding texts.
        if (!new String(bytes, StandardCharsets.ISO_8859_1).contains(PermissionEdit.RESOLVER)) {
            return null;
        }
        try (InputStream resolver = loader.getResourceAsStream(PermissionEdit.RESOLVER + ".class")) {
            return resolver == null ? null : PermissionEdit.apply(bytes, resolver.readAllBytes());
        } catch (IOException | RuntimeException | LinkageError error) {
            System.err.println("kubers: " + name + " stays as it is: " + error);
            return null;
        }
    }
}
