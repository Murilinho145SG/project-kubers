package net.minecraft.client.renderer.texture;

import java.util.ArrayList;
import java.util.List;

/** Puts textures on one sheet, by splitting what is left of it around each. */
public class Stitcher {
    public static int looked;

    public record Holder<T>(T entry, int width, int height) {}

    public interface Placed<T> {
        void at(T entry, int x, int y);
    }

    public static class Region<T> {
        private final int originX;
        private final int originY;
        private final int width;
        private final int height;
        private List<Region<T>> subSlots;
        private Holder<T> holder;

        public Region(int originX, int originY, int width, int height) {
            this.originX = originX;
            this.originY = originY;
            this.width = width;
            this.height = height;
        }

        public boolean add(Holder<T> texture) {
            looked++;
            if (holder != null) {
                return false;
            }
            int wide = texture.width;
            int high = texture.height;
            if (wide > width || high > height) {
                return false;
            }
            if (wide == width && high == height) {
                holder = texture;
                return true;
            }
            if (subSlots == null) {
                subSlots = new ArrayList<>();
                subSlots.add(new Region<>(originX, originY, wide, high));
                if (width > wide) {
                    subSlots.add(new Region<>(originX + wide, originY, width - wide, high));
                }
                if (height > high) {
                    subSlots.add(new Region<>(originX, originY + high, width, height - high));
                }
            }
            for (Region<T> slot : subSlots) {
                if (slot.add(texture)) {
                    return true;
                }
            }
            return false;
        }

        public void walk(Placed<T> placed) {
            if (holder != null) {
                placed.at(holder.entry, originX, originY);
            } else if (subSlots != null) {
                subSlots.forEach(slot -> slot.walk(placed));
            }
        }
    }
}
