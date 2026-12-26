package example.mixin;

import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Minecraft.class)
class MinecraftMixin {
    @Inject(method = "greeting", at = @At("RETURN"), cancellable = true)
    private void greet(CallbackInfoReturnable<String> result) {
        result.setReturnValue("mixed " + result.getReturnValue());
    }
}
