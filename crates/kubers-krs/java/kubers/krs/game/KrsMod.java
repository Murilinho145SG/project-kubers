package kubers.krs.game;

import com.google.gson.Gson;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.List;
import java.util.zip.ZipFile;
import kubers.krs.Failure;
import kubers.krs.Program;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;

/** A mod in this game: what it adds, and its program. */
final class KrsMod {
    /** What the Rust side wrote about it. */
    record About(String id, String name, List<BlockAbout> blocks) {}

    record BlockAbout(String id, float hardness, int light, String sound) {}

    private final About about;
    private final Program program;
    private final Logger log;

    private KrsMod(About about, byte[] code) {
        this.about = about;
        log = LogManager.getLogger("kubers/" + about.id());
        program = new Program(code, log::info);
    }

    static KrsMod read(Path jar) throws IOException {
        try (ZipFile zip = new ZipFile(jar.toFile());
                Reader about = new InputStreamReader(
                        zip.getInputStream(zip.getEntry("krs/mod.json")), StandardCharsets.UTF_8);
                InputStream code = zip.getInputStream(zip.getEntry("krs/mod.wasm"))) {
            return new KrsMod(new Gson().fromJson(about, About.class), code.readAllBytes());
        }
    }

    About about() {
        return about;
    }

    /**
     * Starts the mod. One that cannot start keeps its blocks, for the game would drop them from the
     * player's worlds. Whoever uses them gets to know.
     */
    void start() {
        try {
            program.start();
        } catch (Failure failure) {
            log.error("{} cannot start: {}", about.name(), failure.getMessage(), failure);
        }
    }

    /** Has the mod do what comes of a player using its block, and tells whether that was anything. */
    boolean useBlock(Level level, BlockPos pos, Player player) {
        try {
            return program.useBlock(new GameWorld(level, player), pos.getX(), pos.getY(), pos.getZ());
        } catch (Failure failure) {
            log.error("{} had an error: {}", about.name(), failure.getMessage(), failure);
            String message =
                    switch (failure.kind()) {
                        case CANNOT_START -> "kubers_krs.cannot_start";
                        case ERROR -> "kubers_krs.error";
                        case TOO_SLOW -> "kubers_krs.too_slow";
                    };
            player.sendSystemMessage(Component.translatable(message, about.name(), failure.getMessage())
                    .withStyle(ChatFormatting.RED));
            return true;
        }
    }
}
