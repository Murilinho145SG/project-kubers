package kubers.fabric;

import java.io.BufferedReader;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import net.fabricmc.classtweaker.api.ClassTweaker;
import net.fabricmc.classtweaker.api.ClassTweakerReader;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;

/** Opens up what the game keeps to itself, where a mod's access widener asks for it. */
final class ClassTweaks implements ClassChange {
    /** The names that the game itself has, which it no longer hides since Minecraft 26.1. */
    private static final String NAMES = "official";

    private final ClassTweaker tweaker = ClassTweaker.newInstance();

    void read(LoadedMod mod) {
        String file = mod.getMetadata().accessWidener();
        if (file == null) {
            return;
        }
        Path path = mod.findPath(file)
                .orElseThrow(() -> new IllegalStateException(
                        "Missing classTweaker file " + file + " from mod " + mod.id()));
        try (BufferedReader reader = Files.newBufferedReader(path)) {
            ClassTweakerReader.create(tweaker).read(reader, NAMES);
        } catch (IOException | RuntimeException error) {
            throw new IllegalStateException("Failed to read classTweaker file from mod " + mod.id(), error);
        }
    }

    @Override
    public byte[] apply(String name, byte[] bytes) {
        if (!tweaker.getTargets().contains(name.replace('.', '/'))) {
            return bytes;
        }
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(reader, 0);
        reader.accept(tweaker.createClassVisitor(Opcodes.ASM9, writer, null), 0);
        return writer.toByteArray();
    }
}
