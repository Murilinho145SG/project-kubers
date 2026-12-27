package kubers.krs.game;

import com.mojang.serialization.Codec;
import java.util.HashMap;
import java.util.Map;
import java.util.stream.IntStream;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.NonNullList;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.Container;
import net.minecraft.world.ContainerHelper;
import net.minecraft.world.WorldlyContainer;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;
import net.neoforged.neoforge.capabilities.Capabilities;
import net.neoforged.neoforge.transfer.energy.EnergyHandler;
import net.neoforged.neoforge.transfer.energy.EnergyHandlerUtil;
import net.neoforged.neoforge.transfer.energy.SimpleEnergyHandler;

/**
 * What a block of a mod holds: items, fluids, energy, and what its screen shows. It is a container of the
 * game, so hoppers and the pipes of other mods know what to do with it, and the game drops what is
 * in it when the block goes.
 */
final class Storage extends BlockEntity implements WorldlyContainer {
    private static final Codec<Map<String, Integer>> BARS = Codec.unboundedMap(Codec.STRING, Codec.INT);
    private static final Codec<Map<String, String>> TEXTS = Codec.unboundedMap(Codec.STRING, Codec.STRING);

    private final KrsBlock block;
    private final Content.StorageAbout about;
    private final int[] open;
    private final NonNullList<ItemStack> items;
    private final Energy energy;
    private final Tanks tanks;
    private final Map<String, Integer> bars = new HashMap<>();
    private final Map<String, String> texts = new HashMap<>();
    /** Whether it is the program that changes something, which it need not be told. */
    private boolean isOwnDoing;

    Storage(BlockEntityType<?> type, BlockPos pos, BlockState state) {
        super(type, pos, state);
        block = (KrsBlock) state.getBlock();
        about = block.storage();
        open = IntStream.range(0, about.size())
                .filter(slot -> about.of(slot).letsPipesIn() || about.of(slot).letsPipesOut())
                .toArray();
        items = NonNullList.withSize(about.size(), ItemStack.EMPTY);
        energy = about.energy() == null ? null : new Energy(about.energy());
        tanks = new Tanks(about.tanks(), this::setChanged);
    }

    /** What the game and other mods see of the energy. */
    private final class Energy extends SimpleEnergyHandler {
        Energy(Content.EnergyAbout about) {
            super(about.holds(), about.takes(), about.gives());
        }

        int amount() {
            return energy;
        }

        int room() {
            return capacity - energy;
        }

        @Override
        protected void onEnergyChanged(int before) {
            touch();
        }
    }

    KrsBlock block() {
        return block;
    }

    Content.StorageAbout about() {
        return about;
    }

    /** Null when it holds none. */
    EnergyHandler energyHandler() {
        return energy;
    }

    Tanks tanks() {
        return tanks;
    }

    /** How much there is, or -1 when it holds none. */
    int energy() {
        return energy == null ? -1 : energy.amount();
    }

    /** Takes as much as fits, and gives how much that was. */
    int addEnergy(int amount) {
        int added = Math.min(amount, energy.room());
        energy.set(energy.amount() + added);
        return added;
    }

    void useEnergy(int amount) {
        energy.set(energy.amount() - amount);
    }

    int bar(String id) {
        return bars.getOrDefault(id, 0);
    }

    void setBar(String id, int thousandths) {
        bars.put(id, thousandths);
        touch();
    }

    /** What the program wrote there, or null. */
    String text(String id) {
        return texts.get(id);
    }

    void setText(String id, String content) {
        texts.put(id, content);
        touch();
    }

    /** Changes something for the program. */
    void change(Runnable does) {
        isOwnDoing = true;
        try {
            does.run();
        } finally {
            isOwnDoing = false;
        }
    }

    /** Has the game save it. */
    private void touch() {
        super.setChanged();
    }

    /** What is in it changed. */
    @Override
    public void setChanged() {
        touch();
        if (!isOwnDoing && level instanceof ServerLevel world) {
            block.contentsChanged(world, getBlockPos());
        }
    }

    /** Gives energy to all around it. */
    static void giveEnergy(Level level, BlockPos pos, BlockState state, Storage storage) {
        if (storage.energy.amount() == 0) {
            return;
        }
        int gives = storage.about.energy().gives();
        for (Direction side : Direction.values()) {
            EnergyHandler other =
                    level.getCapability(Capabilities.Energy.BLOCK, pos.relative(side), side.getOpposite());
            gives -= EnergyHandlerUtil.move(storage.energy, other, gives, null);
        }
    }

    @Override
    protected void loadAdditional(ValueInput input) {
        super.loadAdditional(input);
        items.clear();
        ContainerHelper.loadAllItems(input, items);
        if (energy != null) {
            energy.set(Math.clamp(input.getIntOr("energy", 0), 0, about.energy().holds()));
        }
        tanks.read(input.childOrEmpty("tanks"));
        bars.clear();
        input.read("bars", BARS).ifPresent(bars::putAll);
        texts.clear();
        input.read("texts", TEXTS).ifPresent(texts::putAll);
    }

    @Override
    protected void saveAdditional(ValueOutput output) {
        super.saveAdditional(output);
        ContainerHelper.saveAllItems(output, items);
        if (energy != null) {
            output.putInt("energy", energy.amount());
        }
        if (tanks.size() > 0) {
            tanks.serialize(output.child("tanks"));
        }
        output.store("bars", BARS, bars);
        output.store("texts", TEXTS, texts);
    }

    @Override
    public int getContainerSize() {
        return items.size();
    }

    @Override
    public boolean isEmpty() {
        return items.stream().allMatch(ItemStack::isEmpty);
    }

    @Override
    public ItemStack getItem(int slot) {
        return items.get(slot);
    }

    @Override
    public ItemStack removeItem(int slot, int count) {
        ItemStack removed = ContainerHelper.removeItem(items, slot, count);
        if (!removed.isEmpty()) {
            setChanged();
        }
        return removed;
    }

    @Override
    public ItemStack removeItemNoUpdate(int slot) {
        return ContainerHelper.takeItem(items, slot);
    }

    @Override
    public void setItem(int slot, ItemStack stack) {
        setItem(slot, stack, false);
    }

    /**
     * NeoForge's own, for pipes that only try what would fit.
     *
     * @param isTried whether it may be taken back. If it is not, {@link #setChanged} follows.
     */
    @SuppressWarnings("override")
    public void setItem(int slot, ItemStack stack, boolean isTried) {
        items.set(slot, stack);
        if (!isTried) {
            setChanged();
        }
    }

    @Override
    public void clearContent() {
        items.clear();
        setChanged();
    }

    @Override
    public boolean stillValid(Player player) {
        return Container.stillValidBlockEntity(this, player);
    }

    @Override
    public boolean canPlaceItem(int slot, ItemStack stack) {
        return about.of(slot).isFor(stack);
    }

    @Override
    public int[] getSlotsForFace(Direction side) {
        return open;
    }

    @Override
    public boolean canPlaceItemThroughFace(int slot, ItemStack stack, Direction side) {
        return about.of(slot).letsPipesIn() && about.of(slot).isFor(stack);
    }

    @Override
    public boolean canTakeItemThroughFace(int slot, ItemStack stack, Direction side) {
        return about.of(slot).letsPipesOut();
    }
}
