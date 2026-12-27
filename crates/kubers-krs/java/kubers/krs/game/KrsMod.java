package kubers.krs.game;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.List;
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
    private final String id;
    private final String name;
    private final List<Content.BlockAbout> blocks;
    private final Program program;
    private final Logger log;
    /** Where the open world keeps what the mod remembers, or null. */
    private Path saved;

    KrsMod(Content content) {
        id = content.about().id();
        name = content.about().name();
        blocks = content.about().blocks();
        log = LogManager.getLogger("kubers/" + id);
        program = new Program(content.program(), log::info);
    }

    String id() {
        return id;
    }

    String name() {
        return name;
    }

    /** The blocks that it has in this game, whatever versions that came later say. */
    List<Content.BlockAbout> blocks() {
        return blocks;
    }

    Logger log() {
        return log;
    }

    /**
     * Starts the mod. One that cannot start keeps its blocks, for the game would drop them from the
     * player's worlds. Whoever uses them gets to know.
     */
    void start() {
        try {
            program.start();
        } catch (Failure failure) {
            cannotStart(failure);
        }
    }

    /** Starts the mod anew, with what it remembers of a world. */
    void open(Path world) {
        saved = null;
        Path file = world.resolve("kubers").resolve(id + ".dat");
        try {
            byte[] bytes = Files.exists(file) ? Files.readAllBytes(file) : null;
            // Not before it is known what is there, for that must not be written over.
            saved = file;
            program.open(bytes);
        } catch (IOException error) {
            log.error("Cannot read {}, so {} remembers nothing of this world", file, name, error);
            start();
        } catch (Failure failure) {
            cannotStart(failure);
        }
    }

    /** Writes down what the mod remembers of the world. */
    void save() {
        if (saved == null) {
            return;
        }
        try {
            byte[] bytes = program.save();
            if (bytes == null || bytes.length == 0 && !Files.exists(saved)) {
                return;
            }
            Files.createDirectories(saved.getParent());
            // Never leaves half of it under the right name.
            Path unfinished = saved.resolveSibling(id + ".new");
            Files.write(unfinished, bytes);
            Files.move(unfinished, saved, StandardCopyOption.REPLACE_EXISTING);
        } catch (IOException error) {
            log.error("Cannot write {}", saved, error);
        } catch (Failure failure) {
            log.error("{} had an error while saving: {}", name, failure.getMessage(), failure);
        }
    }

    void replace(byte[] by) throws Failure {
        program.replace(by);
    }

    private void cannotStart(Failure failure) {
        log.error("{} cannot start: {}", name, failure.getMessage(), failure);
    }

    /** Has the mod do what comes of a player using its block, and tells whether that was anything. */
    boolean useBlock(Level level, BlockPos pos, Player player) {
        try {
            return program.useBlock(new GameWorld(level, player), pos.getX(), pos.getY(), pos.getZ());
        } catch (Failure failure) {
            log.error("{} had an error: {}", name, failure.getMessage(), failure);
            String message =
                    switch (failure.kind()) {
                        case CANNOT_START -> "kubers_krs.cannot_start";
                        case ERROR -> "kubers_krs.error";
                        case TOO_SLOW -> "kubers_krs.too_slow";
                    };
            player.sendSystemMessage(Component.translatable(message, name, failure.getMessage())
                    .withStyle(ChatFormatting.RED));
            return true;
        }
    }
}
