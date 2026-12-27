package kubers.krs.game;

import java.util.Map;
import java.util.function.UnaryOperator;
import java.util.stream.Collectors;
import kubers.krs.Event;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.HorizontalDirectionalBlock;
import net.minecraft.world.level.block.Mirror;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.redstone.Orientation;
import net.minecraft.world.phys.BlockHitResult;

/** A block of a mod. */
abstract class KrsBlock extends Block {
    private final KrsMod mod;
    private final String name;

    private KrsBlock(KrsMod mod, Identifier id, Content.BlockAbout about, Look look) {
        super(properties(id, about, look));
        this.mod = mod;
        name = id.toString();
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
        // The game asks for the states before the fields of a block are set. What a class like this
        // one takes from around it is there even then.
        return new KrsBlock(mod, id, about, look) {
            @Override
            protected Look look() {
                return look;
            }

            @Override
            protected boolean hasFront() {
                return about.front();
            }
        };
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
        return about.needsTool() ? properties.requiresCorrectToolForDrops() : properties;
    }

    /** What tells how it looks, or null when that is always the same. */
    protected abstract Look look();

    protected abstract boolean hasFront();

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
            mod.updated(world, this, pos);
        }
    }

    Event updated(BlockPos pos) {
        return Event.blockUpdated(name, GameWorld.place(pos));
    }
}
