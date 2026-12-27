package net.minecraft.core;

import java.util.stream.Stream;
import net.minecraft.util.StringRepresentable;

public enum Direction implements StringRepresentable {
    DOWN,
    UP,
    NORTH,
    SOUTH,
    WEST,
    EAST;

    public enum Plane {
        HORIZONTAL;

        public Stream<Direction> stream() {
            return null;
        }
    }

    public Direction getOpposite() {
        return null;
    }
}
