package kubers.fabric.mixin;

import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;
import org.spongepowered.asm.logging.Level;
import org.spongepowered.asm.logging.LoggerAdapterAbstract;

/** Has Mixin write to the game's own log. */
final class MixinLogger extends LoggerAdapterAbstract {
    private final Logger logger;

    MixinLogger(String name) {
        super(name);
        logger = LogManager.getLogger(name);
    }

    @Override
    public String getType() {
        return "Log4j";
    }

    @Override
    public void catching(Level level, Throwable error) {
        logger.catching(translate(level), error);
    }

    @Override
    public void log(Level level, String message, Object... parameters) {
        logger.log(translate(level), message, parameters);
    }

    @Override
    public void log(Level level, String message, Throwable error) {
        logger.log(translate(level), message, error);
    }

    @Override
    public <T extends Throwable> T throwing(T error) {
        return logger.throwing(error);
    }

    private static org.apache.logging.log4j.Level translate(Level level) {
        return org.apache.logging.log4j.Level.valueOf(level.name());
    }
}
