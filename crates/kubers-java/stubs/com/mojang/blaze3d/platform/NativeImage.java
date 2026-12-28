package com.mojang.blaze3d.platform;

import java.io.IOException;
import java.io.InputStream;

public final class NativeImage implements AutoCloseable {
    public NativeImage(int width, int height, boolean clear) {}

    public int getWidth() {
        return 0;
    }

    public int getHeight() {
        return 0;
    }

    public int[] getPixels() {
        return null;
    }

    public void setPixel(int x, int y, int color) {}

    @Override
    public void close() {}

    public static NativeImage read(InputStream stream) throws IOException {
        return null;
    }
}
