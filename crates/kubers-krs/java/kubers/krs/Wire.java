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

        /** With eight bytes. */
        Writer whole(long number) {
            return number((int) number).number((int) (number >>> 32));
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

        Writer decimal(float number) {
            return number(Float.floatToIntBits(number));
        }

        Writer player(Event.Who player) {
            return id(player.id()).text(player.name());
        }

        Writer mob(Event.Mob mob) {
            return id(mob.id()).text(mob.kind());
        }

        private Writer id(UUID id) {
            bytes.writeBytes(ByteBuffer.allocate(16)
                    .putLong(id.getMostSignificantBits())
                    .putLong(id.getLeastSignificantBits())
                    .array());
            return this;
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

        /** Everything, for someone else to read. */
        byte[] all() {
            return bytes.array();
        }

        int number() {
            return bytes.getInt();
        }

        long whole() {
            return bytes.getLong();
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

        /** The one that a player or a creature goes by. */
        UUID id() {
            return new UUID(Long.reverseBytes(bytes.getLong()), Long.reverseBytes(bytes.getLong()));
        }
    }
}
