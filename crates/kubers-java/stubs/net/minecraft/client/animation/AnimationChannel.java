package net.minecraft.client.animation;

public final class AnimationChannel {
    public AnimationChannel(Target target, Keyframe... keyframe) {}

    public interface Target {}

    public interface Interpolation {}

    public static class Targets {
        public static final Target POSITION = null;

        public static final Target ROTATION = null;

        public static final Target SCALE = null;
    }

    public static class Interpolations {
        public static final Interpolation LINEAR = null;

        public static final Interpolation CATMULLROM = null;
    }
}
