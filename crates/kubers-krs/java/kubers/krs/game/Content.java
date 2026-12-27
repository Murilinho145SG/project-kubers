package kubers.krs.game;

import com.google.gson.Gson;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.FileSystem;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.stream.Stream;
import java.util.zip.CRC32C;

/**
 * What the Rust side made of a mod.
 *
 * @param assets tells the files for the player's side of the game from others
 * @param data the same for the files of the world's side
 */
record Content(About about, byte[] program, long assets, long data) {
    record About(String id, String name, List<BlockAbout> blocks) {}

    record BlockAbout(String id, float hardness, int light, String sound) {}

    static Content ofJar(Path jar) throws IOException {
        try (FileSystem files = FileSystems.newFileSystem(jar)) {
            return ofFolder(files.getPath("/"));
        }
    }

    static Content ofFolder(Path folder) throws IOException {
        String about = Files.readString(folder.resolve("krs/mod.json"));
        return new Content(
                new Gson().fromJson(about, About.class),
                Files.readAllBytes(folder.resolve("krs/mod.wasm")),
                sum(folder.resolve("assets")),
                sum(folder.resolve("data")));
    }

    private static long sum(Path folder) throws IOException {
        if (!Files.isDirectory(folder)) {
            return 0;
        }
        List<Path> files;
        try (Stream<Path> all = Files.walk(folder)) {
            files = all.filter(Files::isRegularFile).toList();
        }
        // Whatever the order they come in.
        long sum = 0;
        for (Path file : files) {
            CRC32C name = new CRC32C();
            name.update(folder.relativize(file).toString().replace('\\', '/').getBytes(StandardCharsets.UTF_8));
            CRC32C bytes = new CRC32C();
            bytes.update(Files.readAllBytes(file));
            sum += (name.getValue() << 32 | bytes.getValue()) * 0x9E3779B97F4A7C15L;
        }
        return sum;
    }
}
