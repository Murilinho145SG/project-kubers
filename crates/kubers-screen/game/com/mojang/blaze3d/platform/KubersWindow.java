package com.mojang.blaze3d.platform;

import org.lwjgl.glfw.GLFW;
import org.lwjgl.glfw.GLFWNativeX11;
import org.lwjgl.system.JNI;
import org.lwjgl.system.MemoryStack;
import org.lwjgl.system.MemoryUtil;
import org.lwjgl.system.SharedLibrary;
import org.lwjgl.system.linux.X11;

/**
 * Keeps the desktop from offering to end a game that is only busy. It asks windows now and then
 * whether they are there, and the game answers in the same thread that opens worlds, which takes a
 * minute with many mods. A window says of itself whether it can be asked at all.
 */
final class KubersWindow {
    private static final int GLFW_PLATFORM_X11 = 0x60004;

    private KubersWindow() {}

    /** Gets the game's window as soon as there is one, and gives it back. */
    static long opened(long window) {
        try {
            if (GLFW.glfwGetPlatform() == GLFW_PLATFORM_X11) {
                beLeftAlone(GLFWNativeX11.glfwGetX11Display(), GLFWNativeX11.glfwGetX11Window(window));
            }
        } catch (RuntimeException | LinkageError error) {
            System.err.println("kubers: the desktop may take the game for stuck: " + error);
        }
        return window;
    }

    /** GLFW says that the window can be closed and be asked. Only the first is said again. */
    private static void beLeftAlone(long display, long window) {
        SharedLibrary x11 = X11.getLibrary();
        long name = x11.getFunctionAddress("XInternAtom");
        long tell = x11.getFunctionAddress("XSetWMProtocols");
        if (display == 0 || window == 0 || name == 0 || tell == 0) {
            return;
        }
        try (MemoryStack stack = MemoryStack.stackPush()) {
            long close = JNI.invokePPP(display, MemoryUtil.memAddress(stack.ASCII("WM_DELETE_WINDOW")), 0, name);
            JNI.invokePNPI(display, window, MemoryUtil.memAddress(stack.clongs(close)), 1, tell);
        }
    }
}
