package kubers.screen;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;

/**
 * Has classes edited as they are loaded. Apart from the edits, which need ASM: that comes with the
 * loader, and is not there yet when this is made.
 */
final class Edits implements ClassFileTransformer {
    private final String version;

    /** @param version that of kubers */
    Edits(String version) {
        this.version = version;
    }

    @Override
    public byte[] transform(
            ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
        if (name == null) {
            return null;
        }
        try {
            return switch (name) {
                case WindowEdit.CLASS -> WindowEdit.apply(bytes);
                case OverlayEdit.CLASS -> OverlayEdit.apply(bytes);
                case MenuEdit.NOTES, MenuEdit.SCREEN -> MenuEdit.apply(name, bytes, loader);
                case NameEdit.WINDOW, NameEdit.GAME, NameEdit.TITLE_SCREEN, NameEdit.NEOFORGE ->
                    NameEdit.apply(name, bytes, version);
                default -> null;
            };
        } catch (Exception | LinkageError error) {
            System.err.println("kubers: " + name + " stays as it is: " + error);
            return null;
        }
    }
}
