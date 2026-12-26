package example.mixin;

import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Minecraft.class)
class MinecraftMixin {
    /** Mods that wait for all others to have started look for this call. */
    @Inject(
            method = "<init>",
            at = @At(
                    value = "INVOKE",
                    target = "Lnet/fabricmc/loader/impl/game/minecraft/Hooks;"
                            + "startClient(Ljava/io/File;Ljava/lang/Object;)V",
                    shift = At.Shift.AFTER))
    private void afterAllMods(CallbackInfo call) {
        System.out.println("all mods started");
    }

    @Inject(method = "greeting", at = @At("RETURN"), cancellable = true)
    private void greet(CallbackInfoReturnable<String> result) {
        result.setReturnValue("mixed " + result.getReturnValue());
    }
}
