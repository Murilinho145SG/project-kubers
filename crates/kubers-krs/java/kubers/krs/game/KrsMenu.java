package kubers.krs.game;

import java.util.Map;
import java.util.Objects;
import kubers.krs.Event;
import kubers.krs.World.Place;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.RegistryFriendlyByteBuf;
import net.minecraft.network.chat.Component;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.Identifier;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.Container;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerData;
import net.minecraft.world.inventory.SimpleContainerData;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.material.Fluid;
import net.neoforged.neoforge.network.PacketDistributor;

/** A screen of a mod that is open, on the server's side as on the player's. */
final class KrsMenu extends AbstractContainerMenu {
    private static final int SLOT = 18;
    private static final int BESIDE_INVENTORY = 8;
    /** The game sends numbers of so many bits, which is too few for energy. */
    private static final int HALF = 16;

    private static final int HALF_MASK = 0xFFFF;
    /** Which fluid is in a tank, and how much in two halves. */
    private static final int TANK = 3;

    private final KrsMod mod;
    private final Layout layout;
    /** What it shows, or null on the player's side and when it belongs to no block. */
    private final Storage storage;
    /** What the slots of the layout are, or null when it belongs to no block. */
    private final Content.StorageAbout about;

    private final ContainerData numbers;
    /** What each of the layout's texts says, or null for what it says by itself. */
    private final String[] texts;
    /** How many slots are not the player's own. */
    private final int own;

    private final Player player;

    /** What the player's side is told when it opens. */
    private record Opening(KrsMod mod, Layout layout, String[] texts) {
        void write(RegistryFriendlyByteBuf to) {
            to.writeUtf(mod.id());
            to.writeUtf(layout.id());
            to.writeVarInt(texts.length);
            for (String text : texts) {
                writeText(to, text);
            }
        }

        static Opening read(Menus menus, RegistryFriendlyByteBuf from) {
            KrsMod mod = menus.mod(from.readUtf());
            Layout layout = mod.layout(from.readUtf());
            String[] texts = new String[from.readVarInt()];
            for (int index = 0; index < texts.length; index++) {
                texts[index] = readText(from);
            }
            return new Opening(mod, layout, texts);
        }
    }

    /** A text on an open screen that says something else now. */
    record NewText(int menu, int index, String text) implements CustomPacketPayload {
        static final Type<NewText> TYPE = new Type<>(Identifier.fromNamespaceAndPath("kubers_krs", "new_text"));
        static final StreamCodec<RegistryFriendlyByteBuf, NewText> CODEC = StreamCodec.of(
                (to, text) -> {
                    to.writeVarInt(text.menu());
                    to.writeVarInt(text.index());
                    writeText(to, text.text());
                },
                from -> new NewText(from.readVarInt(), from.readVarInt(), readText(from)));

        @Override
        public Type<NewText> type() {
            return TYPE;
        }

        /** On the player's side. */
        void show(Player player) {
            if (player.containerMenu instanceof KrsMenu open
                    && open.containerId == menu
                    && index < open.texts.length) {
                open.texts[index] = text;
            }
        }
    }

    private static void writeText(RegistryFriendlyByteBuf to, String text) {
        to.writeVarInt(text == null ? 0 : 1);
        if (text != null) {
            to.writeUtf(text);
        }
    }

    private static String readText(RegistryFriendlyByteBuf from) {
        return from.readVarInt() == 0 ? null : from.readUtf();
    }

    /** For the player's side. */
    static KrsMenu shown(Menus menus, int id, Inventory inventory, RegistryFriendlyByteBuf from) {
        return new KrsMenu(menus, id, inventory, Opening.read(menus, from), null);
    }

    private KrsMenu(Menus menus, int id, Inventory inventory, Opening opening, Storage storage) {
        super(menus.type(), id);
        mod = opening.mod();
        layout = opening.layout();
        texts = opening.texts();
        this.storage = storage;
        player = inventory.player;
        about = mod.storage(layout.id());
        Container container = storage != null ? storage : new SimpleContainer(about == null ? 0 : about.size());
        for (Layout.SlotsAt at : layout.slots()) {
            Content.SlotsAbout slots = about == null ? null : about.named(at.id());
            // A new version may have more than the game took when it opened.
            for (int index = 0; slots != null && index < slots.count(); index++) {
                int x = at.x() + index % at.columns() * SLOT;
                int y = at.y() + index / at.columns() * SLOT;
                addSlot(new OwnSlot(container, about.first(at.id()) + index, x, y, slots));
            }
        }
        own = slots.size();
        if (layout.inventory() != null) {
            addStandardInventorySlots(inventory, BESIDE_INVENTORY, layout.inventory());
        }
        numbers = storage == null ? new SimpleContainerData(count()) : new Numbers(storage);
        addDataSlots(numbers);
    }

    /** How many numbers the player's side is told. */
    private int count() {
        return layout.bars().size() + 2 + layout.tanks().size() * TANK;
    }

    private static int half(int number, int which) {
        return which == 0 ? number & HALF_MASK : number >>> HALF;
    }

    private static final class OwnSlot extends Slot {
        private final Content.SlotsAbout about;

        OwnSlot(Container container, int slot, int x, int y, Content.SlotsAbout about) {
            super(container, slot, x, y);
            this.about = about;
        }

        @Override
        public boolean mayPlace(ItemStack stack) {
            return about.isFor(stack);
        }
    }

    /** What the bars show, then the energy in two halves, and then the tanks. */
    private final class Numbers implements ContainerData {
        private final Storage storage;

        Numbers(Storage storage) {
            this.storage = storage;
        }

        @Override
        public int get(int index) {
            int bars = layout.bars().size();
            if (index < bars) {
                return storage.bar(layout.bars().get(index).id());
            }
            if (index < bars + 2) {
                return half(Math.max(storage.energy(), 0), index - bars);
            }
            int part = (index - bars - 2) % TANK;
            int tank = about.tank(layout.tanks().get((index - bars - 2) / TANK).id());
            if (tank < 0) {
                return 0;
            }
            Tanks tanks = storage.tanks();
            return part == 0 ? BuiltInRegistries.FLUID.getId(tanks.fluid(tank)) : half(tanks.amount(tank), part - 1);
        }

        @Override
        public void set(int index, int value) {}

        @Override
        public int getCount() {
            return count();
        }
    }

    /** Shows a player the screen of a block. */
    static void open(ServerPlayer player, KrsMod mod, Layout layout, Storage storage, Component title) {
        String[] texts = layout.texts().stream()
                .map(text -> storage.text(text.id()))
                .toArray(String[]::new);
        open(player, new Opening(mod, layout, texts), storage, title);
    }

    /** Shows a player a screen that belongs to no block, and gives whether there is one. */
    static boolean open(ServerPlayer player, KrsMod mod, String screen, Map<String, String> texts) {
        Layout layout = mod.layout(screen);
        if (layout == null || mod.isBlock(screen)) {
            return false;
        }
        String[] shown =
                layout.texts().stream().map(text -> texts.get(text.id())).toArray(String[]::new);
        Component title = Component.translatable("screen." + mod.id() + "." + screen);
        open(player, new Opening(mod, layout, shown), null, title);
        return true;
    }

    private static void open(ServerPlayer player, Opening opening, Storage storage, Component title) {
        Menus menus = opening.mod().menus();
        player.openMenu(
                new MenuProvider() {
                    @Override
                    public Component getDisplayName() {
                        return title;
                    }

                    @Override
                    public AbstractContainerMenu createMenu(int id, Inventory inventory, Player player) {
                        return new KrsMenu(menus, id, inventory, opening, storage);
                    }
                },
                opening::write);
    }

    KrsMod mod() {
        return mod;
    }

    Layout layout() {
        return layout;
    }

    String text(int index) {
        return index < texts.length ? texts[index] : null;
    }

    /** How full a bar is, up to 1. */
    float bar(int index) {
        if (!layout.bars().get(index).energy()) {
            return numbers.get(index) / 1000F;
        }
        return energyHeld() == 0 ? 0 : (float) energy() / energyHeld();
    }

    int energy() {
        return whole(layout.bars().size());
    }

    private int whole(int first) {
        return numbers.get(first) & HALF_MASK | numbers.get(first + 1) << HALF;
    }

    private int firstOf(int tank) {
        return layout.bars().size() + 2 + tank * TANK;
    }

    /** What is in one of the layout's tanks. */
    Fluid fluid(int tank) {
        return BuiltInRegistries.FLUID.byId(numbers.get(firstOf(tank)) & HALF_MASK);
    }

    int fluidAmount(int tank) {
        return whole(firstOf(tank) + 1);
    }

    /** How much there can be. */
    int fluidHeld(int tank) {
        int index = about == null ? -1 : about.tank(layout.tanks().get(tank).id());
        return index < 0 ? 0 : about.tanks().get(index).holds();
    }

    /** How much there can be. */
    int energyHeld() {
        return about == null || about.energy() == null ? 0 : about.energy().holds();
    }

    @Override
    public void broadcastChanges() {
        super.broadcastChanges();
        for (int index = 0; storage != null && index < texts.length; index++) {
            String now = storage.text(layout.texts().get(index).id());
            if (!Objects.equals(now, texts[index]) && player instanceof ServerPlayer watching) {
                texts[index] = now;
                PacketDistributor.sendToPlayer(watching, new NewText(containerId, index, now));
            }
        }
    }

    @Override
    public boolean clickMenuButton(Player player, int button) {
        if (button < 0 || button >= layout.buttons().size() || !(player.level() instanceof ServerLevel level)) {
            return false;
        }
        Place place = storage == null ? null : GameWorld.place(storage.getBlockPos());
        String screen = mod.id() + ":" + layout.id();
        String name = layout.buttons().get(button).id();
        return mod.tell(level, Event.buttonPressed(screen, name, KrsMod.who(player), place), player);
    }

    @Override
    public ItemStack quickMoveStack(Player player, int index) {
        Slot from = slots.get(index);
        if (!from.hasItem()) {
            return ItemStack.EMPTY;
        }
        ItemStack stack = from.getItem();
        ItemStack before = stack.copy();
        boolean moved = index < own ? moveItemStackTo(stack, own, slots.size(), true) : moveIn(stack);
        if (!moved) {
            return ItemStack.EMPTY;
        }
        if (stack.isEmpty()) {
            from.setByPlayer(ItemStack.EMPTY);
        } else {
            from.setChanged();
        }
        return before;
    }

    /** The game looks at what a slot takes only when it is empty, so this leaves out those that do not. */
    private boolean moveIn(ItemStack stack) {
        boolean moved = false;
        for (int slot = 0; slot < own && !stack.isEmpty(); slot++) {
            if (slots.get(slot).mayPlace(stack)) {
                moved |= moveItemStackTo(stack, slot, slot + 1, false);
            }
        }
        return moved;
    }

    @Override
    public boolean stillValid(Player player) {
        return storage == null || storage.stillValid(player);
    }
}
