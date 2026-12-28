package org.lwjgl.system;

/** The letters tell the kinds of what is passed, and the last one of what comes back. */
public class JNI {
    public static native long invokePPP(long first, long second, int third, long function);

    public static native int invokePNPI(long first, long second, long third, int fourth, long function);
}
