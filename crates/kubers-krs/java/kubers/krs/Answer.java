package kubers.krs;

import java.util.List;
import java.util.stream.Stream;

/** What a program has to say to something it was asked. */
public final class Answer {
    private final byte[] bytes;

    Answer(byte[] bytes) {
        this.bytes = bytes;
    }

    /** Whether there is more to it than that the program is against it. */
    public boolean isEmpty() {
        return bytes.length == 0;
    }

    public float decimal() {
        return new Wire.Reader(bytes).decimal();
    }

    public String text() {
        return new Wire.Reader(bytes).text();
    }

    /** What a method is to give, or null when it is to go on. */
    public Value gives() {
        Wire.Reader answer = new Wire.Reader(bytes);
        return answer.number() < 0 ? Value.read(answer) : null;
    }

    /** What a method is to take. */
    public List<Value> takes() {
        Wire.Reader answer = new Wire.Reader(bytes);
        int many = answer.number();
        return Stream.generate(() -> Value.read(answer)).limit(Math.max(many, 0)).toList();
    }
}
