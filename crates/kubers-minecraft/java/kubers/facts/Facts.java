package kubers.facts;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.StringJoiner;
import net.minecraft.SharedConstants;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.level.block.Block;

/** Writes down what the game knows of its blocks and leaves out of its own reports. */
public final class Facts {
    private Facts() {}

    /** Takes the file to write how well each block stands explosions to. */
    public static void main(String[] args) throws IOException {
        SharedConstants.tryDetectVersion();
        Bootstrap.bootStrap();
        StringJoiner blocks = new StringJoiner(",\n", "{\n", "\n}\n");
        for (Block block : BuiltInRegistries.BLOCK) {
            blocks.add("\"" + BuiltInRegistries.BLOCK.getKey(block) + "\": " + block.getExplosionResistance());
        }
        Files.writeString(Path.of(args[0]), blocks.toString());
    }
}
