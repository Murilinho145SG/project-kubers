package kubers.krs;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import kubers.krs.World.Place;

/**
 * How the game and a program write things down for each other. The other half is {@code wire.rs} in
 * the crate {@code kubers-mod}, which says how.
 */
final class Wire {
    private Wire() {}

    static final class Writer {
        private final ByteArrayOutputStream bytes = new ByteArrayOutputStream();

        Writer number(int number) {
            bytes.writeBytes(ByteBuffer.allocate(4)
                    .order(ByteOrder.LITTLE_ENDIAN)
                    .putInt(number)
                    .array());
            return this;
        }

        Writer text(String text) {
            byte[] utf8 = text.getBytes(StandardCharsets.UTF_8);
            number(utf8.length);
            bytes.writeBytes(utf8);
            return this;
        }

        Writer place(Place place) {
            return number(place.x()).number(place.y()).number(place.z());
        }

        Writer player(Event.Who player) {
            bytes.writeBytes(ByteBuffer.allocate(16)
                    .putLong(player.id().getMostSignificantBits())
                    .putLong(player.id().getLeastSignificantBits())
                    .array());
            return text(player.name());
        }

        byte[] bytes() {
            return bytes.toByteArray();
        }
    }

    static final class Reader {
        private final ByteBuffer bytes;

        Reader(byte[] bytes) {
            this.bytes = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
        }

        int number() {
            return bytes.getInt();
        }

        float decimal() {
            return Float.intBitsToFloat(number());
        }

        String text() {
            int length = bytes.getInt();
            String text = new String(bytes.array(), bytes.position(), length, StandardCharsets.UTF_8);
            bytes.position(bytes.position() + length);
            return text;
        }

        Place place() {
            return new Place(number(), number(), number());
        }

        UUID player() {
            return new UUID(Long.reverseBytes(bytes.getLong()), Long.reverseBytes(bytes.getLong()));
        }
    }
}
