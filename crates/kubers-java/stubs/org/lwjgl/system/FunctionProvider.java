package org.lwjgl.system;

public interface FunctionProvider {
    default long getFunctionAddress(CharSequence name) {
        return 0;
    }
}
