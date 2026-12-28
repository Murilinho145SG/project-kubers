package org.lwjgl.system;

import java.nio.ByteBuffer;
import org.lwjgl.CLongBuffer;

public class MemoryStack implements AutoCloseable {
    public static MemoryStack stackPush() {
        return null;
    }

    public ByteBuffer ASCII(CharSequence text) {
        return null;
    }

    public CLongBuffer clongs(long value) {
        return null;
    }

    @Override
    public void close() {}
}
