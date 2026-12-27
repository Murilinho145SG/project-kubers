package net.minecraft.core;

import net.minecraft.util.StringRepresentable;

public enum Direction implements StringRepresentable {
    DOWN,
    UP,
    NORTH,
    SOUTH,
    WEST,
    EAST;

    public Direction getOpposite() {
        return null;
    }
}
