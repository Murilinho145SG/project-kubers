package kubers.krs.game;

import java.util.List;
import java.util.Set;
import java.util.StringJoiner;
import java.util.UUID;
import java.util.function.Consumer;
import java.util.function.ToIntFunction;
import java.util.stream.Stream;
import kubers.krs.Event;
import kubers.krs.Fluids;
import kubers.krs.Mobs;
import kubers.krs.Stores;
import kubers.krs.World;
import net.minecraft.commands.CommandSource;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.Registry;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.network.protocol.game.ClientboundSetSubtitleTextPacket;
import net.minecraft.network.protocol.game.ClientboundSetTitleTextPacket;
import net.minecraft.resources.Identifier;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.Containers;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.HorizontalDirectionalBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.Vec3;

/** A world of the game, for one of the mods. */
record GameWorld(ServerLevel level, KrsMod mod) implements World {
    /** As many as the game's own command gives. */
    private static final int MOST_STACKS = 100;

    private static final int MOST_PARTICLES = 1000;

    static Place place(BlockPos pos) {
        return new Place(pos.getX(), pos.getY(), pos.getZ());
    }

    @Override
    public String blockAt(Place place) {
        BlockPos pos = loaded(place);
        return pos == null
                ? null
                : BuiltInRegistries.BLOCK
                        .getKey(level.getBlockState(pos).getBlock())
                        .toString();
    }

    @Override
    public int setBlock(Place place, String name) {
        Block block = find(BuiltInRegistries.BLOCK, name);
        if (block == null) {
            return UNKNOWN_NAME;
        }
        BlockPos pos = loaded(place);
        if (pos == null) {
            return OUT_OF_REACH;
        }
        level.setBlockAndUpdate(pos, block.defaultBlockState());
        return DONE;
    }

    @Override
    public int wakeAfter(Place place, int ticks) {
        BlockPos pos = loaded(place);
        if (pos == null) {
            return OUT_OF_REACH;
        }
        if (!(level.getBlockState(pos).getBlock() instanceof KrsBlock block) || !block.isOf(mod)) {
            return NOT_YOURS;
        }
        level.scheduleTick(pos, block, Math.max(ticks, 1));
        return DONE;
    }

    @Override
    public int playSound(Place place, String name) {
        SoundEvent sound = find(BuiltInRegistries.SOUND_EVENT, name);
        if (sound == null) {
            return UNKNOWN_NAME;
        }
        BlockPos pos = loaded(place);
        if (pos == null) {
            return OUT_OF_REACH;
        }
        level.playSound(null, pos, sound, SoundSource.BLOCKS, 1, 1);
        return DONE;
    }

    @Override
    public void announce(String text) {
        level.getServer().getPlayerList().broadcastSystemMessage(Component.literal(text), false);
    }

    @Override
    public void say(UUID player, String text) {
        with(player, found -> found.sendSystemMessage(Component.literal(text)));
    }

    @Override
    public void show(UUID player, String text) {
        with(player, found -> found.sendOverlayMessage(Component.literal(text)));
    }

    @Override
    public Place placeOf(UUID player) {
        ServerPlayer found = find(player);
        return found == null || found.level() != level ? null : place(found.blockPosition());
    }

    @Override
    public String held(UUID player) {
        ServerPlayer found = find(player);
        if (found == null || found.getMainHandItem().isEmpty()) {
            return null;
        }
        return BuiltInRegistries.ITEM.getKey(found.getMainHandItem().getItem()).toString();
    }

    @Override
    public int count(UUID player, String name) {
        ServerPlayer found = find(player);
        Item item = find(BuiltInRegistries.ITEM, name);
        // The game counts when it is to take none.
        return found == null || item == null ? 0 : remove(found, item, 0);
    }

    @Override
    public int give(UUID player, String name, int count) {
        return withItem(
                player,
                name,
                (found, item) ->
                        inStacks(item, count, stack -> found.getInventory().placeItemBackInInventory(stack)));
    }

    private static int inStacks(Item item, int count, Consumer<ItemStack> each) {
        int stack = new ItemStack(item).getMaxStackSize();
        if (count > stack * MOST_STACKS) {
            return TOO_MANY;
        }
        for (int left = count; left > 0; left -= stack) {
            each.accept(new ItemStack(item, Math.min(left, stack)));
        }
        return DONE;
    }

    @Override
    public int take(UUID player, String name, int count) {
        return withItem(player, name, (found, item) -> {
            if (remove(found, item, 0) < count) {
                return NOT_ENOUGH;
            }
            if (count > 0) {
                remove(found, item, count);
            }
            return DONE;
        });
    }

    @Override
    public long now() {
        return level.getServer().overworld().getGameTime();
    }

    @Override
    public String dimension() {
        return level.dimension().identifier().toString();
    }

    @Override
    public boolean isDay() {
        return level.isBrightOutside();
    }

    @Override
    public boolean isRaining() {
        return level.isRaining();
    }

    @Override
    public String command(String command) {
        MinecraftServer server = level.getServer();
        Answers answers = new Answers(new StringJoiner("\n"));
        server.getCommands()
                .performPrefixedCommand(
                        server.createCommandSourceStack().withLevel(level).withSource(answers), command);
        return answers.failures().length() == 0 ? null : answers.failures().toString();
    }

    /** Hears only what went wrong with a command. */
    private record Answers(StringJoiner failures) implements CommandSource {
        @Override
        public void sendSystemMessage(Component message) {
            failures.add(message.getString());
        }

        @Override
        public boolean acceptsSuccess() {
            return false;
        }

        @Override
        public boolean acceptsFailure() {
            return true;
        }

        @Override
        public boolean shouldInformAdmins() {
            return false;
        }
    }

    @Override
    public List<Event.Who> players() {
        return level.getServer().getPlayerList().getPlayers().stream()
                .map(KrsMod::who)
                .toList();
    }

    @Override
    public String lookAt(Place place) {
        BlockPos pos = loaded(place);
        if (pos == null) {
            return null;
        }
        BlockState state = level.getBlockState(pos);
        return state.getBlock() instanceof KrsBlock block && block.look() != null
                ? state.getValue(block.look())
                : null;
    }

    @Override
    public int setLook(Place place, String look) {
        return in(place, pos -> {
            BlockState state = level.getBlockState(pos);
            if (!(state.getBlock() instanceof KrsBlock block)
                    || !block.isOf(mod)
                    || block.look() == null
                    || !block.look().getPossibleValues().contains(look)) {
                return NOT_YOURS;
            }
            level.setBlockAndUpdate(pos, state.setValue(block.look(), look));
            return DONE;
        });
    }

    @Override
    public int front(Place place) {
        BlockPos pos = loaded(place);
        if (pos == null) {
            return -1;
        }
        BlockState state = level.getBlockState(pos);
        return state.hasProperty(HorizontalDirectionalBlock.FACING)
                ? state.getValue(HorizontalDirectionalBlock.FACING).ordinal()
                : -1;
    }

    @Override
    public boolean isPowered(Place place) {
        BlockPos pos = loaded(place);
        return pos != null && level.hasNeighborSignal(pos);
    }

    @Override
    public int light(Place place) {
        BlockPos pos = loaded(place);
        return pos == null ? 0 : level.getMaxLocalRawBrightness(pos);
    }

    @Override
    public int breakBlock(Place place, boolean drops) {
        return in(place, pos -> {
            level.destroyBlock(pos, drops);
            return DONE;
        });
    }

    @Override
    public int dropItem(Place place, String name, int count) {
        Item item = find(BuiltInRegistries.ITEM, name);
        return item == null
                ? UNKNOWN_NAME
                : in(
                        place,
                        pos -> inStacks(
                                item,
                                count,
                                stack -> Containers.dropItemStack(level, pos.getX(), pos.getY(), pos.getZ(), stack)));
    }

    @Override
    public int particles(Place place, String name, int count) {
        // Others need to be told more, such as a color.
        if (!(find(BuiltInRegistries.PARTICLE_TYPE, name) instanceof SimpleParticleType kind)) {
            return UNKNOWN_NAME;
        }
        return in(place, pos -> {
            // For the game, none at all means something else.
            if (count > 0) {
                Vec3 middle = Vec3.atCenterOf(pos);
                int most = Math.min(count, MOST_PARTICLES);
                level.sendParticles(kind, middle.x, middle.y, middle.z, most, 0.35, 0.35, 0.35, 0.02);
            }
            return DONE;
        });
    }

    @Override
    public int explode(Place place, float power) {
        return in(place, pos -> {
            Vec3 middle = Vec3.atCenterOf(pos);
            level.explode(null, middle.x, middle.y, middle.z, power, Level.ExplosionInteraction.BLOCK);
            return DONE;
        });
    }

    @Override
    public void title(UUID player, String text, String below) {
        with(player, found -> {
            // The game shows both when the larger one comes.
            found.connection.send(new ClientboundSetSubtitleTextPacket(Component.literal(below)));
            found.connection.send(new ClientboundSetTitleTextPacket(Component.literal(text)));
        });
    }

    @Override
    public int teleport(UUID player, Place place) {
        ServerPlayer found = find(player);
        BlockPos pos = new BlockPos(place.x(), place.y(), place.z());
        if (found == null || !level.isInWorldBounds(pos)) {
            return OUT_OF_REACH;
        }
        double x = place.x() + 0.5;
        double z = place.z() + 0.5;
        found.teleportTo(level, x, place.y(), z, Set.of(), found.getYRot(), found.getXRot(), true);
        return DONE;
    }

    @Override
    public boolean isSneaking(UUID player) {
        ServerPlayer found = find(player);
        return found != null && found.isShiftKeyDown();
    }

    @Override
    public boolean isCreative(UUID player) {
        ServerPlayer found = find(player);
        return found != null && found.isCreative();
    }

    @Override
    public float health(UUID player) {
        ServerPlayer found = find(player);
        return found == null ? 0 : found.getHealth();
    }

    @Override
    public void heal(UUID player, float halfHearts) {
        with(player, found -> found.heal(halfHearts));
    }

    @Override
    public void hurt(UUID player, float halfHearts) {
        with(player, found -> found.hurtServer(found.level(), found.damageSources().magic(), halfHearts));
    }

    @Override
    public int effect(UUID player, String name, int seconds, int strength) {
        ServerPlayer found = find(player);
        return found == null ? OUT_OF_REACH : giveEffect(found, name, seconds, strength);
    }

    static int giveEffect(LivingEntity to, String name, int seconds, int strength) {
        Identifier id = Identifier.tryParse(name);
        Holder<MobEffect> effect =
                id == null ? null : BuiltInRegistries.MOB_EFFECT.get(id).orElse(null);
        if (effect == null) {
            return UNKNOWN_NAME;
        }
        int ticks = (int) Math.min(seconds * 20L, Integer.MAX_VALUE);
        // The game counts from 0 on.
        to.addEffect(new MobEffectInstance(effect, ticks, Math.max(strength - 1, 0)));
        return DONE;
    }

    @Override
    public boolean wears(UUID player, String name) {
        ServerPlayer found = find(player);
        return found != null
                && Stream.of(EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET)
                        .anyMatch(slot -> Content.isCalled(found.getItemBySlot(slot), name));
    }

    @Override
    public void wearHeld(UUID player, int uses) {
        with(player, found -> found.getMainHandItem().hurtAndBreak(uses, found, InteractionHand.MAIN_HAND));
    }

    @Override
    public Mobs mobs() {
        return new GameMobs(this);
    }

    @Override
    public void experience(UUID player, int points) {
        with(player, found -> found.giveExperiencePoints(points));
    }

    @Override
    public Fluids fluids() {
        return new GameFluids(new GameStores(this));
    }

    @Override
    public Stores stores() {
        return new GameStores(this);
    }

    private void with(UUID player, Consumer<ServerPlayer> does) {
        ServerPlayer found = find(player);
        if (found != null) {
            does.accept(found);
        }
    }

    private int in(Place place, ToIntFunction<BlockPos> does) {
        BlockPos pos = loaded(place);
        return pos == null ? OUT_OF_REACH : does.applyAsInt(pos);
    }

    private interface WithItem {
        int does(ServerPlayer player, Item item);
    }

    private int withItem(UUID player, String name, WithItem with) {
        Item item = find(BuiltInRegistries.ITEM, name);
        if (item == null) {
            return UNKNOWN_NAME;
        }
        ServerPlayer found = find(player);
        return found == null ? OUT_OF_REACH : with.does(found, item);
    }

    private static int remove(ServerPlayer player, Item item, int count) {
        return player.getInventory()
                .clearOrCountMatchingItems(stack -> stack.getItem() == item, count, new SimpleContainer(0));
    }

    ServerPlayer find(UUID player) {
        return level.getServer().getPlayerList().getPlayer(player);
    }

    static <T> T find(Registry<T> registry, String name) {
        Identifier id = Identifier.tryParse(name);
        return id == null || !registry.containsKey(id) ? null : registry.getValue(id);
    }

    /** Null when out of reach: asking for a place that is not loaded would have the game make it there and then. */
    BlockPos loaded(Place place) {
        BlockPos pos = new BlockPos(place.x(), place.y(), place.z());
        return level.isInWorldBounds(pos) && level.isLoaded(pos) ? pos : null;
    }
}
