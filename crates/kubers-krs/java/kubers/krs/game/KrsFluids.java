package kubers.krs.game;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.renderer.block.FluidModel;
import net.minecraft.client.resources.model.sprite.Material;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.item.BucketItem;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.block.LiquidBlock;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.FlowingFluid;
import net.minecraft.world.level.material.PushReaction;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.client.event.RegisterFluidModelsEvent;
import net.neoforged.neoforge.client.fluid.FluidTintSources;
import net.neoforged.neoforge.common.SoundActions;
import net.neoforged.neoforge.fluids.BaseFlowingFluid;
import net.neoforged.neoforge.fluids.FluidType;
import net.neoforged.neoforge.registries.NeoForgeRegistries;
import net.neoforged.neoforge.registries.RegisterEvent;

/** The fluids that mods add. Each comes with the block that it is in the world, and a bucket. */
final class KrsFluids {
    private final List<KrsMod> mods;
    private final List<Added> added = new ArrayList<>();

    /** @param mods all of them, which need not be there yet */
    KrsFluids(List<KrsMod> mods) {
        this.mods = mods;
    }

    /** All that belongs to one fluid. The parts ask for each other only when all are there. */
    private static final class Added {
        private final Content.FluidAbout about;
        private final Identifier id;
        private final FluidType type;
        private final FlowingFluid still;
        private final FlowingFluid flowing;
        private final LiquidBlock block;
        private Item bucket;

        Added(String mod, Content.FluidAbout about) {
            this.about = about;
            id = Identifier.fromNamespaceAndPath(mod, about.id());
            type = new FluidType(type(id, about));
            BaseFlowingFluid.Properties properties = new BaseFlowingFluid.Properties(
                            () -> type, this::still, this::flowing)
                    .bucket(() -> bucket)
                    .block(this::block)
                    .explosionResistance(100)
                    .slopeFindDistance(about.thick() ? 2 : 4)
                    .levelDecreasePerBlock(about.thick() ? 2 : 1)
                    .tickRate(about.thick() ? 30 : 5);
            still = new BaseFlowingFluid.Source(properties);
            flowing = new BaseFlowingFluid.Flowing(properties);
            block = new LiquidBlock(
                    still,
                    BlockBehaviour.Properties.of()
                            .setId(ResourceKey.create(Registries.BLOCK, id))
                            .replaceable()
                            .noCollision()
                            .strength(100)
                            .lightLevel(state -> about.light())
                            .noLootTable()
                            .liquid()
                            .pushReaction(PushReaction.DESTROY)
                            .sound(SoundType.EMPTY));
        }

        private static FluidType.Properties type(Identifier id, Content.FluidAbout about) {
            FluidType.Properties type = FluidType.Properties.create()
                    .descriptionId("block." + id.getNamespace() + "." + id.getPath())
                    .lightLevel(about.light());
            // As thick as the game's lava, or as thin as its water.
            return about.thick()
                    ? type.density(3000)
                            .viscosity(6000)
                            .motionScale(0.0023)
                            .canSwim(false)
                            .supportsBoating(false)
                            .sound(SoundActions.BUCKET_FILL, SoundEvents.BUCKET_FILL_LAVA)
                            .sound(SoundActions.BUCKET_EMPTY, SoundEvents.BUCKET_EMPTY_LAVA)
                    : type.canExtinguish(true)
                            .supportsBoating(true)
                            .sound(SoundActions.BUCKET_FILL, SoundEvents.BUCKET_FILL)
                            .sound(SoundActions.BUCKET_EMPTY, SoundEvents.BUCKET_EMPTY);
        }

        FlowingFluid still() {
            return still;
        }

        FlowingFluid flowing() {
            return flowing;
        }

        LiquidBlock block() {
            return block;
        }

        Identifier with(String end) {
            return Identifier.fromNamespaceAndPath(id.getNamespace(), id.getPath() + end);
        }

        Identifier picture(String end) {
            return Identifier.fromNamespaceAndPath(id.getNamespace(), "block/" + id.getPath() + end);
        }

        Item makeBucket() {
            Component fluid = Component.translatable("block." + id.getNamespace() + "." + id.getPath());
            Component name = Component.translatable("kubers_krs.bucket", fluid);
            bucket = new BucketItem(
                    still,
                    new Item.Properties()
                            .setId(ResourceKey.create(Registries.ITEM, with("_bucket")))
                            .stacksTo(1)
                            .craftRemainder(Items.BUCKET)) {
                // A name among the properties gives way to the one made of the id.
                @Override
                public Component getName(ItemStack stack) {
                    return name;
                }
            };
            return bucket;
        }
    }

    /** The parts of a fluid need each other, and the game takes fluids before blocks. */
    private void makeAll() {
        if (added.isEmpty()) {
            for (KrsMod mod : mods) {
                mod.about().fluids().forEach(about -> added.add(new Added(mod.id(), about)));
            }
        }
    }

    void register(RegisterEvent event) {
        makeAll();
        if (event.getRegistryKey().equals(Registries.BLOCK)) {
            added.forEach(each -> event.register(Registries.BLOCK, each.id, each::block));
        } else if (event.getRegistryKey().equals(Registries.FLUID)) {
            for (Added each : added) {
                event.register(Registries.FLUID, each.id, each::still);
                event.register(Registries.FLUID, each.with("_flowing"), each::flowing);
            }
        } else if (event.getRegistryKey().equals(NeoForgeRegistries.Keys.FLUID_TYPES)) {
            added.forEach(each -> event.register(NeoForgeRegistries.Keys.FLUID_TYPES, each.id, () -> each.type));
        }
    }

    /** The game takes items after blocks. */
    List<Item> registerBuckets(RegisterEvent event) {
        List<Item> buckets = new ArrayList<>();
        for (Added each : added) {
            Item bucket = each.makeBucket();
            event.register(Registries.ITEM, each.with("_bucket"), () -> bucket);
            buckets.add(bucket);
        }
        return buckets;
    }

    /** Apart, for a server does not have these classes. */
    static final class OnClient {
        private OnClient() {}

        static void follow(IEventBus bus, KrsFluids fluids) {
            bus.addListener(RegisterFluidModelsEvent.class, event -> {
                for (Added each : fluids.added) {
                    Material still = new Material(each.picture(""));
                    Material flowing = each.about.flows() ? new Material(each.picture("_flow")) : still;
                    event.register(
                            new FluidModel.Unbaked(
                                    still, flowing, null, FluidTintSources.constant(each.about.color())),
                            each.still,
                            each.flowing);
                }
            });
        }
    }
}
