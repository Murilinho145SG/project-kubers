package kubers.neoforge;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Stream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/**
 * Puts NeoForge in a folder, the way its own installer does. Runs by itself, before the game.
 *
 * <p>NeoForge is not a mod but a changed Minecraft, which may not be passed around. So everyone has
 * to make their own, out of the game they have and the changes that the installer brings.
 */
public final class Install {
    /** Lists the libraries that go on the class path, one a line. */
    static final String CLASS_PATH = "class-path.txt";

    /** Lists what NeoForge wants to be told when it starts, one a line. */
    static final String ARGUMENTS = "arguments.txt";

    /** Where the libraries are. */
    static final String LIBRARIES = "libraries";

    private final Downloads downloads;
    private final Path folder;
    private final String side;

    private Install(Downloads downloads, Path folder, String side) {
        this.downloads = downloads;
        this.folder = folder;
        this.side = side;
    }

    /**
     * Takes the installer's address, its SHA-256, the folder to fill, which must not be there, and
     * {@code client} or {@code server}. The game is found on the class path.
     */
    public static void main(String[] arguments) throws InterruptedException {
        try {
            install(arguments);
        } catch (IOException error) {
            // For kubers to pass on. Anything else is a bug, and best seen whole.
            System.out.println(error.getMessage());
            System.exit(1);
        }
    }

    private static void install(String[] arguments) throws IOException, InterruptedException {
        List<Path> classPath = Stream.of(System.getProperty("java.class.path").split(File.pathSeparator))
                .map(Path::of)
                .toList();
        Install install = new Install(new Downloads(classPath), Path.of(arguments[2]), arguments[3]);
        install.run(URI.create(arguments[0]), arguments[1], install.findGame(classPath));
    }

    private Path findGame(List<Path> classPath) throws IOException {
        String main = side.equals("server") ? "net/minecraft/server/Main.class" : "net/minecraft/client/main/Main.class";
        for (Path entry : classPath) {
            if (entry.toString().endsWith(".jar") && Files.isRegularFile(entry)) {
                try (ZipFile jar = new ZipFile(entry.toFile())) {
                    if (jar.getEntry(main) != null) {
                        return entry;
                    }
                }
            }
        }
        throw new IOException("Minecraft is not on the class path");
    }

    private void run(URI address, String checksum, Path game) throws IOException, InterruptedException {
        Path installer = folder.resolve("installer.jar");
        downloads.get(address, address.getPath().replaceFirst("^/releases/", ""), "SHA-256", checksum, installer);
        JsonObject profile;
        JsonObject version;
        try (ZipFile jar = new ZipFile(installer.toFile())) {
            profile = read(jar, "install_profile.json");
            version = read(jar, "version.json");
            Path changes = folder.resolve("changes");
            try (InputStream stream = open(jar, changesIn(profile))) {
                Files.copy(stream, changes);
            }
        }

        // The class path is what the version lists; the installer's own list has the rest.
        List<String> classPath = getAll(version.getAsJsonArray("libraries"));
        getAll(profile.getAsJsonArray("libraries"));
        makeGame(profile, game);

        Files.write(folder.resolve(CLASS_PATH), classPath);
        List<String> wanted = new ArrayList<>();
        version.getAsJsonObject("arguments").getAsJsonArray("game").forEach(each -> wanted.add(each.getAsString()));
        Files.write(folder.resolve(ARGUMENTS), wanted);
        Files.delete(installer);
        Files.delete(folder.resolve("changes"));
    }

    private static JsonObject read(ZipFile jar, String name) throws IOException {
        try (InputStream stream = open(jar, name)) {
            return JsonParser.parseString(new String(stream.readAllBytes(), StandardCharsets.UTF_8))
                    .getAsJsonObject();
        }
    }

    private static InputStream open(ZipFile jar, String name) throws IOException {
        ZipEntry entry = jar.getEntry(name.replaceFirst("^/", ""));
        if (entry == null) {
            throw new IOException("no " + name + " in NeoForge's installer");
        }
        return jar.getInputStream(entry);
    }

    private String data(JsonObject profile, String key) {
        return profile.getAsJsonObject("data")
                .getAsJsonObject(key)
                .get(side)
                .getAsString();
    }

    private String changesIn(JsonObject profile) {
        return data(profile, "BINPATCH");
    }

    /** Gets libraries, giving their paths. */
    private List<String> getAll(JsonArray libraries) throws IOException, InterruptedException {
        List<String> paths = new ArrayList<>();
        for (JsonElement library : libraries) {
            JsonObject file = library.getAsJsonObject()
                    .getAsJsonObject("downloads")
                    .getAsJsonObject("artifact");
            String path = file.get("path").getAsString();
            Path target = libraries().resolve(path).normalize();
            if (!target.startsWith(libraries())) {
                throw new IOException("a library wants to be outside its folder: " + path);
            }
            if (!Files.exists(target)) {
                URI address = URI.create(file.get("url").getAsString());
                downloads.get(address, path, "SHA-1", file.get("sha1").getAsString(), target);
            }
            paths.add(path);
        }
        return paths;
    }

    private Path libraries() {
        return folder.resolve(LIBRARIES);
    }

    /** Has NeoForge's own tool apply the changes to the game. */
    private void makeGame(JsonObject profile, Path game) throws IOException, InterruptedException {
        System.err.println("kubers: adding NeoForge to Minecraft");
        List<String> command = new ArrayList<>(List.of(
                ProcessHandle.current().info().command().orElse("java"),
                "-jar",
                libraries().resolve(toolIn(profile)).toString(),
                "--task",
                "PROCESS_MINECRAFT_JAR",
                "--no-mod-manifest",
                "--input",
                game.toString(),
                "--output",
                libraries().resolve(pathOf(data(profile, "PATCHED"))).toString(),
                "--apply-patches",
                folder.resolve("changes").toString()));
        Path log = folder.resolve("install.log");
        int code = new ProcessBuilder(command)
                .redirectErrorStream(true)
                .redirectOutput(log.toFile())
                .start()
                .waitFor();
        if (code != 0) {
            throw new IOException("NeoForge's tool failed:\n" + Files.readString(log));
        }
    }

    private static String toolIn(JsonObject profile) throws IOException {
        for (JsonElement each : profile.getAsJsonArray("processors")) {
            JsonObject step = each.getAsJsonObject();
            if (step.getAsJsonArray("args").toString().contains("PROCESS_MINECRAFT_JAR")) {
                return pathOf(step.get("jar").getAsString());
            }
        }
        throw new IOException("NeoForge's installer has changed how it works");
    }

    /** Turns {@code group:name:version:classifier}, maybe in brackets, into the path of its jar. */
    private static String pathOf(String name) {
        String[] parts = name.replaceAll("[\\[\\]]", "").split(":");
        String classifier = parts.length > 3 ? "-" + parts[3] : "";
        return String.join(
                "/",
                parts[0].replace('.', '/'),
                parts[1],
                parts[2],
                parts[1] + "-" + parts[2] + classifier + ".jar");
    }
}
