package kubers.krs.game;

import java.util.Locale;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.client.renderer.block.FluidModel;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.material.Fluid;
import net.neoforged.neoforge.client.fluid.FluidTintSource;
import net.neoforged.neoforge.fluids.FluidStack;

/** Draws the fluid in a tank on a screen. */
final class TankView {
    /** The side of a fluid's picture. */
    private static final int TILE = 16;

    private static final int WHITE = 0xFFFFFFFF;

    private TankView() {}

    /**
     * @param x where the inside of the tank is
     * @param full how much of it is, up to 1
     */
    static void draw(GuiGraphicsExtractor graphics, Fluid fluid, int x, int y, int width, int height, float full) {
        FluidModel model = Minecraft.getInstance()
                .getModelManager()
                .getFluidStateModelSet()
                .get(fluid.defaultFluidState());
        TextureAtlasSprite picture = model.stillMaterial().sprite();
        FluidTintSource tint = model.fluidTintSource();
        int color = tint == null ? WHITE : tint.colorAsStack(new FluidStack(fluid, 1)) | 0xFF000000;
        int bottom = y + height;
        // A little always shows.
        int top = bottom - Math.max(Math.round(height * full), 1);
        graphics.enableScissor(x, top, x + width, bottom);
        for (int down = bottom - TILE; down > top - TILE; down -= TILE) {
            for (int along = x; along < x + width; along += TILE) {
                graphics.blitSprite(RenderPipelines.GUI_TEXTURED, picture, along, down, TILE, TILE, color);
            }
        }
        graphics.disableScissor();
    }

    /** What is said of it to those who point at it. */
    static Component about(Fluid fluid, int amount, int holds) {
        String numbers = String.format(Locale.ROOT, "%,d / %,d mB", amount, holds);
        return amount == 0
                ? Component.literal(numbers)
                : Component.translatable("kubers_krs.in_tank", new FluidStack(fluid, 1).getHoverName(), numbers);
    }
}
