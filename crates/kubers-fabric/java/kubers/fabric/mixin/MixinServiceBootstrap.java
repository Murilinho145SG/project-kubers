package kubers.fabric.mixin;

import org.spongepowered.asm.service.IMixinServiceBootstrap;

/** Tells Mixin where to find {@link MixinService}. */
public final class MixinServiceBootstrap implements IMixinServiceBootstrap {
    @Override
    public String getName() {
        return "kubers";
    }

    @Override
    public String getServiceClassName() {
        return MixinService.class.getName();
    }

    @Override
    public void bootstrap() {}
}
