package net.minecraft.world.phys;

import net.minecraft.core.Vec3i;

public class Vec3 {
    // Not given a value here, which javac would put in the place of the field.
    public final double x;
    public final double y;
    public final double z;

    private Vec3(double x, double y, double z) {
        this.x = x;
        this.y = y;
        this.z = z;
    }

    public static Vec3 atCenterOf(Vec3i pos) {
        return null;
    }
}
