package kubers.krs.game;

import com.google.gson.Gson;
import com.google.gson.JsonParseException;
import java.io.BufferedReader;
import java.io.IOException;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.client.animation.AnimationChannel;
import net.minecraft.client.animation.AnimationDefinition;
import net.minecraft.client.animation.Keyframe;
import net.minecraft.client.animation.KeyframeAnimation;
import net.minecraft.client.animation.KeyframeAnimations;
import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.ResourceManager;
import org.joml.Vector3f;

/**
 * A body that the mod itself brings. {@code bodies.rs} has made its file of what the author did in
 * Blockbench.
 */
final class OwnBody extends EntityModel<OwnBody.State> {
    private static final float RADIANS = (float) (Math.PI / 180);
    /** A tick has that many thousandths of a second. */
    private static final int TICK = 50;

    private static final String IDLE = "idle";
    private static final String WALK = "walk";

    private record About(int width, int height, List<Part> parts, List<Animation> animations) {}

    /** @param parent the part it hangs on, or null */
    private record Part(String name, String parent, float[] at, float[] turn, List<Cube> cubes, Moves moves) {}

    private record Cube(float[] at, float[] size, float[] uv, float grown, boolean mirrored) {}

    /** What a part does when no animation says it. */
    private record Moves(boolean looks, float swings, float flaps, boolean wags) {
        /** As the game's own creatures do. */
        void move(ModelPart part, State state, boolean walks, boolean idles) {
            if (looks) {
                part.xRot += state.xRot * RADIANS;
                part.yRot += state.yRot * RADIANS;
            }
            if (walks) {
                part.xRot += (float) Math.cos(state.walkAnimationPos * 0.6662F) * swings * state.walkAnimationSpeed;
            }
            if (idles) {
                part.zRot += (float) (Math.sin(state.ageInTicks * 0.4F) + 1) * flaps * 0.4F;
                part.yRot += wags ? (float) Math.sin(state.ageInTicks * 0.2F) * 0.25F : 0;
            }
        }
    }

    private record Animation(String name, float length, boolean loops, List<Channel> channels) {}

    private record Channel(String part, String what, List<Frame> frames) {}

    private record Frame(float time, float[] before, float[] after, boolean smooth) {}

    private record Moving(ModelPart part, Moves moves) {}

    /** @param length in ticks */
    private record Played(KeyframeAnimation animation, float length, boolean loops) {}

    /** What there is to know of a creature to draw it. */
    static final class State extends LivingEntityRenderState {
        /** The animation that it is in, or null, and for how many ticks. */
        String animation;

        float since;
    }

    private final List<Moving> moving = new ArrayList<>();
    private final Map<String, Played> animations = new HashMap<>();

    private OwnBody(ModelPart root, About about) {
        super(root);
        Map<String, ModelPart> parts = new HashMap<>();
        for (Part part : about.parts()) {
            ModelPart parent = part.parent() == null ? root : parts.get(part.parent());
            ModelPart made = parent.getChild(part.name());
            parts.put(part.name(), made);
            moving.add(new Moving(made, part.moves()));
        }
        for (Animation animation : about.animations()) {
            // These two go on for as long as there is a reason for them.
            boolean loops = animation.loops()
                    || animation.name().equals(IDLE)
                    || animation.name().equals(WALK);
            KeyframeAnimation made = definition(animation, loops).bake(root);
            animations.put(animation.name(), new Played(made, animation.length() * 1000 / TICK, loops));
        }
    }

    /** Reads the body of a creature, which may have changed since it was last read. */
    static OwnBody read(ResourceManager files, Identifier mob) {
        Identifier file =
                Identifier.fromNamespaceAndPath(mob.getNamespace(), "krs/bodies/" + mob.getPath() + ".json");
        About about;
        try (BufferedReader reader = files.openAsReader(file)) {
            about = new Gson().fromJson(reader, About.class);
        } catch (IOException | JsonParseException error) {
            throw new IllegalStateException("Cannot read the body " + file, error);
        }
        return new OwnBody(mesh(about).bakeRoot(), about);
    }

    private static LayerDefinition mesh(About about) {
        MeshDefinition mesh = new MeshDefinition();
        Map<String, PartDefinition> parts = new HashMap<>();
        for (Part part : about.parts()) {
            CubeListBuilder cubes = CubeListBuilder.create();
            for (Cube cube : part.cubes()) {
                float[] at = cube.at();
                float[] size = cube.size();
                cubes.texOffs((int) cube.uv()[0], (int) cube.uv()[1])
                        .mirror(cube.mirrored())
                        .addBox(
                                at[0],
                                at[1],
                                at[2],
                                size[0],
                                size[1],
                                size[2],
                                new CubeDeformation(cube.grown()));
            }
            float[] at = part.at();
            float[] turn = part.turn();
            PartPose pose = PartPose.offsetAndRotation(
                    at[0], at[1], at[2], turn[0] * RADIANS, turn[1] * RADIANS, turn[2] * RADIANS);
            PartDefinition parent = part.parent() == null ? mesh.getRoot() : parts.get(part.parent());
            parts.put(part.name(), parent.addOrReplaceChild(part.name(), cubes, pose));
        }
        return LayerDefinition.create(mesh, about.width(), about.height());
    }

    private static AnimationDefinition definition(Animation animation, boolean loops) {
        AnimationDefinition.Builder made = AnimationDefinition.Builder.withLength(animation.length());
        if (loops) {
            made.looping();
        }
        for (Channel channel : animation.channels()) {
            AnimationChannel.Target target =
                    switch (channel.what()) {
                        case "position" -> AnimationChannel.Targets.POSITION;
                        case "scale" -> AnimationChannel.Targets.SCALE;
                        default -> AnimationChannel.Targets.ROTATION;
                    };
            Keyframe[] frames = channel.frames().stream()
                    .map(frame -> new Keyframe(
                            frame.time(),
                            vector(channel.what(), frame.before()),
                            vector(channel.what(), frame.after()),
                            frame.smooth()
                                    ? AnimationChannel.Interpolations.CATMULLROM
                                    : AnimationChannel.Interpolations.LINEAR))
                    .toArray(Keyframe[]::new);
            made.addAnimation(channel.part(), new AnimationChannel(target, frames));
        }
        return made.build();
    }

    private static Vector3f vector(String what, float[] value) {
        return switch (what) {
            case "position" -> KeyframeAnimations.posVec(value[0], value[1], value[2]);
            case "scale" -> KeyframeAnimations.scaleVec(value[0], value[1], value[2]);
            default -> KeyframeAnimations.degreeVec(value[0], value[1], value[2]);
        };
    }

    @Override
    public void setupAnim(State state) {
        super.setupAnim(state);
        Played idle = animations.get(IDLE);
        Played walk = animations.get(WALK);
        for (Moving each : moving) {
            each.moves().move(each.part(), state, walk == null, idle == null);
        }
        if (idle != null) {
            idle.animation().apply((long) (state.ageInTicks * TICK), 1);
        }
        if (walk != null) {
            walk.animation().applyWalk(state.walkAnimationPos, state.walkAnimationSpeed, 2, 2.5F);
        }
        Played played = state.animation == null ? null : animations.get(state.animation);
        if (played != null && (played.loops() || state.since < played.length())) {
            played.animation().apply((long) (state.since * TICK), 1);
        }
    }
}
