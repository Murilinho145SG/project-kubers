package net.minecraft.world.inventory;

public class SimpleContainerData implements ContainerData {
    public SimpleContainerData(int count) {}

    @Override
    public int get(int index) {
        return 0;
    }

    @Override
    public void set(int index, int value) {}

    @Override
    public int getCount() {
        return 0;
    }
}
