package kubers.fabric;

import java.nio.charset.StandardCharsets;
import kubers.sides.OtherSide;
import net.fabricmc.api.EnvType;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.tree.ClassNode;

/** Leaves out of each class what is marked as being for the other side. */
final class MarkedSides implements ClassChange {
    private final EnvType side;

    MarkedSides(EnvType side) {
        this.side = side;
    }

    @Override
    public byte[] apply(String name, byte[] bytes) {
        // Few classes have a mark, and reading them all would take long.
        if (!new String(bytes, StandardCharsets.ISO_8859_1).contains(OtherSide.MARK)) {
            return bytes;
        }
        ClassNode type = new ClassNode();
        new ClassReader(bytes).accept(type, 0);
        OtherSide.removeFrom(type, side.name());
        ClassWriter writer = new ClassWriter(0);
        type.accept(writer);
        return writer.toByteArray();
    }
}
