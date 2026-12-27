package kubers.krs.game;

import com.mojang.blaze3d.vertex.PoseStack;
import java.util.function.Supplier;
import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.animal.chicken.AdultChickenModel;
import net.minecraft.client.model.animal.cow.CowModel;
import net.minecraft.client.model.animal.pig.PigModel;
import net.minecraft.client.model.geom.ModelLayers;
import net.minecraft.client.model.monster.creeper.CreeperModel;
import net.minecraft.client.model.monster.spider.SpiderModel;
import net.minecraft.client.renderer.entity.EntityRenderer;
import net.minecraft.client.renderer.entity.EntityRendererProvider;
import net.minecraft.client.renderer.entity.HumanoidMobRenderer;
import net.minecraft.client.renderer.entity.MobRenderer;
import net.minecraft.client.renderer.entity.state.ChickenRenderState;
import net.minecraft.client.renderer.entity.state.CreeperRenderState;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.Mob;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

/** Draws the creatures of mods: one of the game's bodies, with the mod's picture on it. */
final class KrsMobRenderer<S extends LivingEntityRenderState> extends MobRenderer<Mob, S, EntityModel<S>> {
    private final Identifier texture;
    private final Supplier<S> states;

    private KrsMobRenderer(
            EntityRendererProvider.Context context, MobKind kind, EntityModel<S> model, Supplier<S> states) {
        super(context, model, 0.5F);
        this.states = states;
        texture = Identifier.fromNamespaceAndPath(
                kind.id().getNamespace(), "textures/entity/" + kind.id().getPath() + ".png");
    }

    static void follow(IEventBus bus, Creatures creatures) {
        bus.addListener(EntityRenderersEvent.RegisterRenderers.class, event -> creatures
                .kinds()
                .forEach(kind -> event.<Mob>registerEntityRenderer(kind.type(), context -> of(context, kind))));
    }

    private static EntityRenderer<Mob, ?> of(EntityRendererProvider.Context context, MobKind kind) {
        return switch (kind.about().body()) {
            case "pig" -> new KrsMobRenderer<>(
                    context,
                    kind,
                    new PigModel(context.bakeLayer(ModelLayers.PIG)),
                    LivingEntityRenderState::new);
            case "cow" -> new KrsMobRenderer<>(
                    context,
                    kind,
                    new CowModel(context.bakeLayer(ModelLayers.COW)),
                    LivingEntityRenderState::new);
            case "chicken" -> new KrsMobRenderer<>(
                    context,
                    kind,
                    new AdultChickenModel(context.bakeLayer(ModelLayers.CHICKEN)),
                    ChickenRenderState::new);
            case "spider" -> new KrsMobRenderer<>(
                    context,
                    kind,
                    new SpiderModel(context.bakeLayer(ModelLayers.SPIDER)),
                    LivingEntityRenderState::new);
            case "creeper" -> new KrsMobRenderer<>(
                    context,
                    kind,
                    new CreeperModel(context.bakeLayer(ModelLayers.CREEPER)),
                    CreeperRenderState::new);
            case "own" -> new KrsMobRenderer<>(
                    context, kind, OwnBody.read(context.getResourceManager(), kind.id()), OwnBody.State::new);
            default -> new KrsMobRenderer<>(
                    context,
                    kind,
                    new HumanoidModel<HumanoidRenderState>(context.bakeLayer(ModelLayers.PLAYER)),
                    HumanoidRenderState::new);
        };
    }

    @Override
    public S createRenderState() {
        return states.get();
    }

    @Override
    public Identifier getTextureLocation(S state) {
        return texture;
    }

    @Override
    public void extractRenderState(Mob mob, S state, float partial) {
        super.extractRenderState(mob, state, partial);
        if (state instanceof OwnBody.State own && mob instanceof MobKind.One one) {
            own.animation = one.playing().animation();
            own.since = one.playing().since(mob, partial);
        }
        if (state instanceof HumanoidRenderState humanoid) {
            HumanoidMobRenderer.extractHumanoidRenderState(mob, humanoid, partial, itemModelResolver);
        }
    }

    /** The game has other bodies for its young, which a mod has no picture for. */
    @Override
    protected void scale(S state, PoseStack pose) {
        if (state.isBaby) {
            pose.scale(0.5F, 0.5F, 0.5F);
        }
    }
}
