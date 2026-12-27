package kubers.krs.game;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.HashSet;
import java.util.Objects;
import java.util.Set;
import kubers.krs.Event;
import kubers.krs.Failure;
import kubers.krs.Program;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.player.Player;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;

/** A mod in this game: what it adds, and its program. */
final class KrsMod {
    /** One tick of the game after another may bring the same error. */
    private static final long SILENCE = 5_000_000_000L;
    /** The same for an error that players know already. */
    private static final long LONG_SILENCE = 60_000_000_000L;

    private final Content.About about;
    private final Program program;
    private final Turns turns;
    /** What it is still to be told of, each only once. */
    private final Set<Updated> updates = new HashSet<>();
    private final Logger log;
    /** Where the open world keeps what the mod remembers, or null. */
    private Path saved;
    /** Whether what it does by itself takes too long, which would have the game stand still again and again. */
    private volatile boolean isStuck;
    private long lastTold = System.nanoTime() - LONG_SILENCE;
    private String lastError;

    private record Updated(ServerLevel level, BlockPos pos) {}

    KrsMod(Content content, Turns turns) {
        this.turns = turns;
        about = content.about();
        log = LogManager.getLogger("kubers/" + id());
        program = new Program(content.program(), log::info);
    }

    String id() {
        return about.id();
    }

    String name() {
        return about.name();
    }

    /** What it is in this game, whatever versions that came later say. */
    Content.About about() {
        return about;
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
        isStuck = false;
        updates.clear();
        Path file = world.resolve("kubers").resolve(id() + ".dat");
        try {
            byte[] bytes = Files.exists(file) ? Files.readAllBytes(file) : null;
            // Not before it is known what is there, for that must not be written over.
            saved = file;
            program.open(bytes);
        } catch (IOException error) {
            log.error("Cannot read {}, so {} remembers nothing of this world", file, name(), error);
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
        if (turns.isTaken()) {
            // A mod may have the game save, by a command.
            turns.later(this::save);
            return;
        }
        try {
            byte[] bytes = program.save();
            if (bytes == null || bytes.length == 0 && !Files.exists(saved)) {
                return;
            }
            Files.createDirectories(saved.getParent());
            // Never leaves half of it under the right name.
            Path unfinished = saved.resolveSibling(id() + ".new");
            Files.write(unfinished, bytes);
            Files.move(unfinished, saved, StandardCopyOption.REPLACE_EXISTING);
        } catch (IOException error) {
            log.error("Cannot write {}", saved, error);
        } catch (Failure failure) {
            log.error("{} had an error while saving: {}", name(), failure.getMessage(), failure);
        }
    }

    void replace(byte[] by) throws Failure {
        program.replace(by);
        isStuck = false;
    }

    private void cannotStart(Failure failure) {
        log.error("{} cannot start: {}", name(), failure.getMessage(), failure);
    }

    static Event.Who who(Player player) {
        return new Event.Who(player.getUUID(), player.getName().getString());
    }

    /** Tells the mod what a player did, and gives whether that did anything. */
    boolean tell(ServerLevel level, Event event, Player player) {
        if (turns.isTaken()) {
            turns.later(() -> tell(level, event, player));
            return true;
        }
        try {
            return run(level, event);
        } catch (Failure failure) {
            player.sendSystemMessage(explain(failure));
            return true;
        }
    }

    /** Tells the mod what came about without a player asking for it. */
    void wake(ServerLevel level, Event event) {
        if (isStuck) {
            return;
        }
        if (turns.isTaken()) {
            turns.later(() -> wake(level, event));
            return;
        }
        try {
            run(level, event);
        } catch (Failure failure) {
            isStuck = failure.kind() != Failure.Kind.ERROR;
            Component message = explain(failure);
            // It is for all players, but not again and again.
            String error = failure.getMessage();
            long now = System.nanoTime();
            if (now - lastTold >= (Objects.equals(error, lastError) ? LONG_SILENCE : SILENCE)) {
                lastTold = now;
                lastError = error;
                level.getServer().getPlayerList().broadcastSystemMessage(message, false);
            }
        }
    }

    /**
     * Tells the mod at the end of the tick that something beside a block has changed. Until then the
     * game may say so many times, with redstone that is halfway there.
     */
    void updated(ServerLevel level, KrsBlock block, BlockPos pos) {
        Updated updated = new Updated(level, pos.immutable());
        if (updates.add(updated)) {
            turns.later(() -> {
                updates.remove(updated);
                if (level.isLoaded(updated.pos())
                        && level.getBlockState(updated.pos()).getBlock() == block) {
                    wake(level, block.updated(updated.pos()));
                }
            });
        }
    }

    private boolean run(ServerLevel level, Event event) throws Failure {
        turns.take();
        try {
            return program.tell(new GameWorld(level, this), event);
        } finally {
            turns.free();
        }
    }

    private Component explain(Failure failure) {
        log.error("{} had an error: {}", name(), failure.getMessage(), failure);
        String message =
                switch (failure.kind()) {
                    case CANNOT_START -> "kubers_krs.cannot_start";
                    case ERROR -> "kubers_krs.error";
                    case TOO_SLOW -> "kubers_krs.too_slow";
                };
        return Component.translatable(message, name(), failure.getMessage()).withStyle(ChatFormatting.RED);
    }
}
