package kubers.krs.game;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.function.Consumer;
import java.util.function.Predicate;
import java.util.function.ToIntFunction;
import kubers.krs.Stores;
import kubers.krs.World;
import kubers.krs.World.Place;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.neoforged.neoforge.capabilities.BlockCapability;
import net.neoforged.neoforge.capabilities.Capabilities;
import net.neoforged.neoforge.transfer.ResourceHandler;
import net.neoforged.neoforge.transfer.ResourceHandlerUtil;
import net.neoforged.neoforge.transfer.energy.EnergyHandler;
import net.neoforged.neoforge.transfer.item.ItemResource;
import net.neoforged.neoforge.transfer.transaction.Transaction;

/** What the blocks of a world hold, for one of the mods. */
record GameStores(GameWorld world) implements Stores {
    @Override
    public List<Stack> contents(Place place, String slots) {
        Storage storage = find(place);
        Slots range = storage == null ? null : Slots.of(storage, slots);
        if (range == null) {
            return null;
        }
        List<Stack> all = new ArrayList<>();
        for (int slot = range.first(); slot < range.end(); slot++) {
            ItemStack stack = storage.getItem(slot);
            all.add(stack.isEmpty() ? null : new Stack(name(stack), stack.getCount()));
        }
        return all;
    }

    /** Slots of a block, from the first to before the end. */
    private record Slots(int first, int end) {
        static Slots of(Storage storage, String id) {
            Content.SlotsAbout about = storage.about().named(id);
            int first = storage.about().first(id);
            return about == null ? null : new Slots(first, first + about.count());
        }
    }

    private static String name(ItemStack stack) {
        return BuiltInRegistries.ITEM.getKey(stack.getItem()).toString();
    }

    @Override
    public int insert(Place place, String slots, String name, int count) {
        return withSlots(place, slots, name, (storage, range, item) -> {
            // Those that have some already come first, as when players put it in.
            List<Integer> order = new ArrayList<>();
            List<Integer> empty = new ArrayList<>();
            int most = new ItemStack(item).getMaxStackSize();
            int room = 0;
            for (int slot = range.first(); slot < range.end(); slot++) {
                ItemStack stack = storage.getItem(slot);
                if (stack.isEmpty()) {
                    empty.add(slot);
                    room += most;
                } else if (ItemStack.isSameItemSameComponents(stack, new ItemStack(item))) {
                    order.add(slot);
                    room += most - stack.getCount();
                }
            }
            if (room < count) {
                return World.NO_ROOM;
            }
            order.addAll(empty);
            int left = count;
            for (int slot : order) {
                int there = storage.getItem(slot).getCount();
                int fits = Math.min(left, most - there);
                if (fits > 0) {
                    storage.setItem(slot, new ItemStack(item, there + fits));
                    left -= fits;
                }
            }
            return World.DONE;
        });
    }

    @Override
    public int extract(Place place, String slots, String name, int count) {
        return withSlots(place, slots, name, (storage, range, item) -> {
            int there = 0;
            for (int slot = range.first(); slot < range.end(); slot++) {
                ItemStack stack = storage.getItem(slot);
                there += stack.getItem() == item ? stack.getCount() : 0;
            }
            if (there < count) {
                return World.NOT_ENOUGH;
            }
            int left = count;
            for (int slot = range.first(); slot < range.end() && left > 0; slot++) {
                if (storage.getItem(slot).getItem() == item) {
                    left -= storage.removeItem(slot, left).getCount();
                }
            }
            return World.DONE;
        });
    }

    private interface WithSlots {
        int does(Storage storage, Slots range, Item item);
    }

    private int withSlots(Place place, String slots, String name, WithSlots with) {
        Item item = GameWorld.find(BuiltInRegistries.ITEM, name);
        if (item == null) {
            return World.UNKNOWN_NAME;
        }
        return with(place, storage -> {
            Slots range = Slots.of(storage, slots);
            return range == null ? World.NOT_YOURS : with.does(storage, range, item);
        });
    }

    @Override
    public int energy(Place place) {
        Storage storage = find(place);
        return storage == null ? -1 : storage.energy();
    }

    @Override
    public int addEnergy(Place place, int amount) {
        return with(place, storage -> storage.energy() < 0 ? -World.NOT_YOURS : storage.addEnergy(amount), -1);
    }

    @Override
    public int useEnergy(Place place, int amount) {
        return with(place, storage -> {
            if (storage.energy() < 0) {
                return World.NOT_YOURS;
            }
            if (storage.energy() < amount) {
                return World.NOT_ENOUGH;
            }
            storage.useEnergy(amount);
            return World.DONE;
        });
    }

    @Override
    public int offerItem(Place place, int side, String name, int count) {
        return withItems(
                place,
                side,
                name,
                (there, item, moving) -> ResourceHandlerUtil.insertStacking(there, item, count, moving));
    }

    @Override
    public int requestItem(Place place, int side, String name, int count) {
        return withItems(place, side, name, (there, item, moving) -> there.extract(item, count, moving));
    }

    private interface Moves {
        int does(ResourceHandler<ItemResource> there, ItemResource item, Transaction moving);
    }

    private int withItems(Place place, int side, String name, Moves moves) {
        Item item = GameWorld.find(BuiltInRegistries.ITEM, name);
        if (item == null) {
            return -World.UNKNOWN_NAME;
        }
        return withOthers(
                Capabilities.Item.BLOCK, place, side, (there, moving) -> moves.does(there, ItemResource.of(item), moving));
    }

    @Override
    public int offerEnergy(Place place, int side, int amount) {
        return withOthers(
                Capabilities.Energy.BLOCK, place, side, (EnergyHandler there, Transaction moving) ->
                        there.insert(amount, moving));
    }

    interface WithOthers<T> {
        int does(T there, Transaction moving);
    }

    /** What has no room for any of it answers like one that is full: with nothing moved. */
    <T> int withOthers(BlockCapability<T, Direction> what, Place place, int side, WithOthers<T> with) {
        BlockPos pos = world.loaded(place);
        if (pos == null) {
            return -World.OUT_OF_REACH;
        }
        T there = world.level().getCapability(what, pos, Direction.values()[side]);
        if (there == null) {
            return 0;
        }
        try (Transaction moving = Transaction.openRoot()) {
            int moved = with.does(there, moving);
            moving.commit();
            return moved;
        }
    }

    @Override
    public int setBar(Place place, String bar, int thousandths) {
        return onScreen(place, layout -> layout.hasBar(bar), storage -> {
            if (storage.bar(bar) != thousandths) {
                storage.setBar(bar, thousandths);
            }
        });
    }

    @Override
    public int setText(Place place, String text, String content) {
        return onScreen(place, layout -> layout.hasText(text), storage -> {
            if (!content.equals(storage.text(text))) {
                storage.setText(text, content);
            }
        });
    }

    private int onScreen(
            Place place, Predicate<Layout> has, Consumer<Storage> does) {
        return with(place, storage -> {
            Layout layout = storage.block().layout();
            if (layout == null || !has.test(layout)) {
                return World.NOT_YOURS;
            }
            does.accept(storage);
            return World.DONE;
        });
    }

    @Override
    public int openBlock(UUID player, Place place) {
        ServerPlayer found = world.find(player);
        if (found == null) {
            return World.OUT_OF_REACH;
        }
        return with(place, storage -> storage.block().open(found, storage) ? World.DONE : World.NOT_YOURS);
    }

    @Override
    public int openScreen(UUID player, String screen, Map<String, String> texts) {
        ServerPlayer found = world.find(player);
        if (found == null) {
            return World.OUT_OF_REACH;
        }
        return KrsMenu.open(found, world.mod(), screen, new HashMap<>(texts)) ? World.DONE : World.NOT_YOURS;
    }

    int with(Place place, ToIntFunction<Storage> does) {
        return with(place, does, 1);
    }

    /** @param sign what the numbers of what went wrong are multiplied with */
    private int with(Place place, ToIntFunction<Storage> does, int sign) {
        if (world.loaded(place) == null) {
            return sign * World.OUT_OF_REACH;
        }
        Storage storage = find(place);
        if (storage == null) {
            return sign * World.NOT_YOURS;
        }
        int[] answer = new int[1];
        storage.change(() -> answer[0] = does.applyAsInt(storage));
        return answer[0];
    }

    /** That of one of the mod's blocks, or null. */
    Storage find(Place place) {
        BlockPos pos = world.loaded(place);
        return pos != null
                        && world.level().getBlockEntity(pos) instanceof Storage storage
                        && storage.block().isOf(world.mod())
                ? storage
                : null;
    }
}
