package kubers.krs.game;

import java.util.List;
import java.util.Map;
import java.util.function.Function;
import java.util.function.UnaryOperator;
import java.util.stream.Collectors;
import kubers.krs.Event;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.util.RandomSource;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.EntityBlock;
import net.minecraft.world.level.block.HorizontalDirectionalBlock;
import net.minecraft.world.level.block.Mirror;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityTicker;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.redstone.Orientation;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.Shapes;
import net.minecraft.world.phys.shapes.VoxelShape;
import net.neoforged.neoforge.transfer.ResourceHandlerUtil;
import net.neoforged.neoforge.transfer.fluid.FluidUtil;

/** A block of a mod. */
abstract class KrsBlock extends Block {
    private final KrsMod mod;
    private final Content.BlockAbout about;
    private final String name;

    // Each always the same, for the mod to be told of it only once in a tick.
    private final Function<BlockPos, Event> updated;
    private final Function<BlockPos, Event> contentsChanged;

    /** What it is made up of, by where its front is, or null when it is a cube. */
    private final Map<Direction, VoxelShape> shapes;

    private KrsBlock(KrsMod mod, Identifier id, Content.BlockAbout about, Look look) {
        super(properties(id, about, look));
        this.mod = mod;
        this.about = about;
        name = id.toString();
        shapes = about.boxes() == null
                ? null
                : Direction.Plane.HORIZONTAL.stream()
                        .collect(Collectors.toMap(front -> front, front -> shape(about.boxes(), front)));
        updated = pos -> Event.blockUpdated(name, GameWorld.place(pos));
        contentsChanged = pos -> Event.contentsChanged(name, GameWorld.place(pos));
        BlockState state = defaultBlockState();
        if (look != null) {
            state = state.setValue(look, Look.PLAIN);
        }
        if (about.front()) {
            state = state.setValue(HorizontalDirectionalBlock.FACING, Direction.NORTH);
        }
        registerDefaultState(state);
    }

    static KrsBlock of(KrsMod mod, Identifier id, Content.BlockAbout about) {
        Look look = about.looks().isEmpty() ? null : new Look(about.looks());
        States states = new States(look, about.front());
        // The game asks for the states before the fields of a block are set. What classes like these
        // take from around them is there even then.
        if (about.storage() == null) {
            return new KrsBlock(mod, id, about, look) {
                @Override
                protected States states() {
                    return states;
                }
            };
        }
        return new Holding(mod, id, about, look) {
            @Override
            protected States states() {
                return states;
            }
        };
    }

    /**
     * What can differ between two of the same block.
     *
     * @param look what tells how it looks, or null when that is always the same
     */
    protected record States(Look look, boolean hasFront) {}

    /** One that holds something, or has a screen. */
    private abstract static class Holding extends KrsBlock implements EntityBlock {
        Holding(KrsMod mod, Identifier id, Content.BlockAbout about, Look look) {
            super(mod, id, about, look);
        }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new Storage(mod().menus().storage(), pos, state);
        }

        @Override
        @SuppressWarnings("unchecked")
        public <T extends BlockEntity> BlockEntityTicker<T> getTicker(
                Level level, BlockState state, BlockEntityType<T> type) {
            Content.EnergyAbout energy = storage().energy();
            return energy == null || energy.gives() == 0 || level.isClientSide()
                    ? null
                    : (BlockEntityTicker<T>) (BlockEntityTicker<Storage>) Storage::giveEnergy;
        }

        @Override
        protected boolean hasAnalogOutputSignal(BlockState state) {
            return !storage().slots().isEmpty() || !storage().tanks().isEmpty();
        }

        @Override
        protected int getAnalogOutputSignal(BlockState state, Level level, BlockPos pos, Direction side) {
            return level.getBlockEntity(pos) instanceof Storage there
                    ? Math.max(
                            AbstractContainerMenu.getRedstoneSignalFromContainer(there),
                            ResourceHandlerUtil.getRedstoneSignalFromResourceHandler(there.tanks()))
                    : 0;
        }

        /** Buckets are filled and emptied before anything else is done. */
        @Override
        protected InteractionResult useItemOn(
                ItemStack held,
                BlockState state,
                Level level,
                BlockPos pos,
                Player player,
                InteractionHand hand,
                BlockHitResult hit) {
            return !level.isClientSide()
                            && level.getBlockEntity(pos) instanceof Storage there
                            && there.tanks().size() > 0
                            && FluidUtil.interactWithFluidHandler(player, hand, pos, there.tanks())
                    ? InteractionResult.SUCCESS
                    : super.useItemOn(held, state, level, pos, player, hand, hit);
        }
    }

    private static BlockBehaviour.Properties properties(Identifier id, Content.BlockAbout about, Look look) {
        Map<String, Integer> lights =
                about.looks().stream().collect(Collectors.toMap(Content.LookAbout::id, Content.LookAbout::light));
        BlockBehaviour.Properties properties = BlockBehaviour.Properties.of()
                .setId(ResourceKey.create(Registries.BLOCK, id))
                .strength(about.hardness())
                .sound(sound(about.sound()))
                .lightLevel(state ->
                        look == null ? about.light() : lights.getOrDefault(state.getValue(look), about.light()));
        if (about.boxes() != null || about.clear()) {
            properties = properties.noOcclusion();
        }
        if (!about.solid()) {
            properties = properties.noCollision();
        }
        return about.needsTool() ? properties.requiresCorrectToolForDrops() : properties;
    }

    /** The boxes are written down for a front in the north. */
    private static VoxelShape shape(List<List<Float>> boxes, Direction front) {
        VoxelShape shape = Shapes.empty();
        for (List<Float> box : boxes) {
            float x = box.get(0);
            float z = box.get(2);
            float right = box.get(3);
            float back = box.get(5);
            VoxelShape turned =
                    switch (front) {
                        case EAST -> box(16 - back, box.get(1), x, 16 - z, box.get(4), right);
                        case SOUTH -> box(16 - right, box.get(1), 16 - back, 16 - x, box.get(4), 16 - z);
                        case WEST -> box(z, box.get(1), 16 - right, back, box.get(4), 16 - x);
                        default -> box(x, box.get(1), z, right, box.get(4), back);
                    };
            shape = Shapes.or(shape, turned);
        }
        return shape;
    }

    @Override
    protected VoxelShape getShape(BlockState state, BlockGetter level, BlockPos pos, CollisionContext context) {
        return shapes == null
                ? super.getShape(state, level, pos, context)
                : shapes.get(hasFront() ? state.getValue(HorizontalDirectionalBlock.FACING) : Direction.NORTH);
    }

    /** Panes of glass beside each other look like one. */
    @Override
    protected boolean skipRendering(BlockState state, BlockState beside, Direction side) {
        return about.clear() && about.boxes() == null && beside.getBlock() == this
                || super.skipRendering(state, beside, side);
    }

    protected abstract States states();

    /** What tells how it looks, or null when that is always the same. */
    Look look() {
        return states().look();
    }

    private boolean hasFront() {
        return states().hasFront();
    }

    KrsMod mod() {
        return mod;
    }

    /** What it holds, or null. */
    Content.StorageAbout storage() {
        return about.storage();
    }

    /** Its screen, or null. */
    Layout layout() {
        return mod.layout(about.id());
    }

    /** Shows a player its screen, and gives whether it has one. */
    boolean open(ServerPlayer player, Storage storage) {
        Layout layout = layout();
        if (layout == null) {
            return false;
        }
        Component title = Component.translatable("block." + mod.id() + "." + about.id());
        KrsMenu.open(player, mod, layout, storage, title);
        return true;
    }

    @Override
    protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
        if (look() != null) {
            builder.add(look());
        }
        if (hasFront()) {
            builder.add(HorizontalDirectionalBlock.FACING);
        }
    }

    @Override
    public BlockState getStateForPlacement(BlockPlaceContext context) {
        BlockState state = defaultBlockState();
        return hasFront()
                ? state.setValue(
                        HorizontalDirectionalBlock.FACING,
                        context.getHorizontalDirection().getOpposite())
                : state;
    }

    @Override
    protected BlockState rotate(BlockState state, Rotation rotation) {
        return turned(state, rotation::rotate);
    }

    @Override
    protected BlockState mirror(BlockState state, Mirror mirror) {
        return turned(state, mirror::mirror);
    }

    private BlockState turned(BlockState state, UnaryOperator<Direction> turn) {
        return hasFront()
                ? state.setValue(
                        HorizontalDirectionalBlock.FACING,
                        turn.apply(state.getValue(HorizontalDirectionalBlock.FACING)))
                : state;
    }

    private static SoundType sound(String name) {
        return switch (name) {
            case "glass" -> SoundType.GLASS;
            case "grass" -> SoundType.GRASS;
            case "gravel" -> SoundType.GRAVEL;
            case "metal" -> SoundType.METAL;
            case "sand" -> SoundType.SAND;
            case "wood" -> SoundType.WOOD;
            case "wool" -> SoundType.WOOL;
            default -> SoundType.STONE;
        };
    }

    boolean isOf(KrsMod mod) {
        return this.mod == mod;
    }

    // Only the server's side has the program run, and what it decides counts.

    @Override
    protected InteractionResult useWithoutItem(
            BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
        return !(level instanceof ServerLevel world)
                        || mod.tell(world, Event.blockUsed(name, GameWorld.place(pos), KrsMod.who(player)), player)
                        // Its screen is there for when the program does nothing else.
                        || level.getBlockEntity(pos) instanceof Storage storage
                                && player instanceof ServerPlayer user
                                && open(user, storage)
                ? InteractionResult.SUCCESS
                : InteractionResult.PASS;
    }

    @Override
    public void setPlacedBy(Level level, BlockPos pos, BlockState state, LivingEntity by, ItemStack stack) {
        super.setPlacedBy(level, pos, state, by, stack);
        if (level instanceof ServerLevel world && by instanceof Player player) {
            mod.tell(world, Event.blockPlaced(name, GameWorld.place(pos), KrsMod.who(player)), player);
        }
    }

    @Override
    public BlockState playerWillDestroy(Level level, BlockPos pos, BlockState state, Player player) {
        if (level instanceof ServerLevel world) {
            mod.tell(world, Event.blockBroken(name, GameWorld.place(pos), KrsMod.who(player)), player);
        }
        return super.playerWillDestroy(level, pos, state, player);
    }

    @Override
    protected void tick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {
        mod.wake(level, Event.blockTimer(name, GameWorld.place(pos)));
    }

    @Override
    public void stepOn(Level level, BlockPos pos, BlockState state, Entity entity) {
        if (level instanceof ServerLevel world && entity instanceof Player player) {
            mod.wake(world, Event.blockSteppedOn(name, GameWorld.place(pos), KrsMod.who(player)));
        }
        super.stepOn(level, pos, state, entity);
    }

    @Override
    protected void neighborChanged(
            BlockState state, Level level, BlockPos pos, Block by, Orientation orientation, boolean moved) {
        if (level instanceof ServerLevel world) {
            mod.updated(world, this, pos, updated);
        }
    }

    @Override
    protected void affectNeighborsAfterRemoval(BlockState state, ServerLevel level, BlockPos pos, boolean moved) {
        super.affectNeighborsAfterRemoval(state, level, pos, moved);
        mod.wake(level, Event.blockGone(name, GameWorld.place(pos)));
    }

    void contentsChanged(ServerLevel level, BlockPos pos) {
        mod.updated(level, this, pos, contentsChanged);
    }
}
