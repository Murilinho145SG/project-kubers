import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Stands in for what applies NeoForge's changes to the game. */
public class Tool {
    public static void main(String[] arguments) throws Exception {
        List<String> all = List.of(arguments);
        String changes = Files.readString(Path.of(all.get(all.indexOf("--apply-patches") + 1)));
        Path output = Path.of(all.get(all.indexOf("--output") + 1));
        Files.createDirectories(output.getParent());
        Files.writeString(output, "game with " + changes);
    }
}
