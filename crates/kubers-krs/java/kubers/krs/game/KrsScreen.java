package kubers.krs.game;

import java.util.List;
import java.util.Locale;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;

/** Draws a screen of a mod, in the game's own style unless the mod brings a picture. */
final class KrsScreen extends AbstractContainerScreen<KrsMenu> {
    private static final int PANEL = 0xFFC6C6C6;
    private static final int LIGHT = 0xFFFFFFFF;
    private static final int DARK = 0xFF555555;
    private static final int EDGE = 0xFF000000;
    private static final int SLOT = 0xFF8B8B8B;
    private static final int SLOT_DARK = 0xFF373737;
    private static final int WHITE = 0xFFFFFFFF;
    private static final int PICTURE = 256;
    /** Out of sight. */
    private static final int NOWHERE = -10_000;

    private final Layout layout;
    private final Identifier picture;
    private final List<ItemStack> icons;

    KrsScreen(KrsMenu menu, Inventory inventory, Component title) {
        super(menu, inventory, title, menu.layout().width(), menu.layout().height());
        layout = menu.layout();
        picture = Identifier.fromNamespaceAndPath(menu.mod().id(), "textures/gui/" + layout.id() + ".png");
        inventoryLabelY = layout.inventory() == null ? NOWHERE : layout.inventory() - 11;
        icons = layout.buttons().stream().map(KrsScreen::icon).toList();
    }

    private static ItemStack icon(Layout.Button button) {
        Identifier item = button.item() == null ? null : Identifier.tryParse(button.item());
        return item == null ? ItemStack.EMPTY : new ItemStack(BuiltInRegistries.ITEM.getValue(item));
    }

    private Component name(String part) {
        return Component.translatable("screen." + menu.mod().id() + "." + layout.id() + "." + part);
    }

    @Override
    protected void init() {
        super.init();
        for (int index = 0; index < layout.buttons().size(); index++) {
            Layout.Button button = layout.buttons().get(index);
            int number = index;
            boolean hasIcon = button.item() != null;
            Component name = name("button." + button.id());
            Button.Builder builder = Button.builder(
                            hasIcon ? Component.literal("") : name,
                            pressed -> minecraft.gameMode.handleInventoryButtonClick(menu.containerId, number))
                    .bounds(leftPos + button.x(), topPos + button.y(), button.width(), button.height());
            addRenderableWidget((hasIcon ? builder.tooltip(Tooltip.create(name)) : builder).build());
        }
    }

    @Override
    public void extractBackground(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {
        super.extractBackground(graphics, mouseX, mouseY, partialTick);
        if (minecraft.getResourceManager().getResource(picture).isPresent()) {
            graphics.blit(
                    RenderPipelines.GUI_TEXTURED,
                    picture,
                    leftPos,
                    topPos,
                    0,
                    0,
                    layout.width(),
                    layout.height(),
                    layout.width(),
                    layout.height(),
                    PICTURE,
                    PICTURE,
                    WHITE);
        } else {
            panel(graphics);
            for (Slot slot : menu.slots) {
                hollow(graphics, leftPos + slot.x - 1, topPos + slot.y - 1, 18, 18);
            }
        }
        for (int index = 0; index < layout.tanks().size(); index++) {
            Layout.TankAt tank = layout.tanks().get(index);
            int x = leftPos + tank.x();
            int y = topPos + tank.y();
            hollow(graphics, x, y, tank.width(), tank.height());
            int amount = menu.fluidAmount(index);
            if (amount > 0) {
                float full = Math.min((float) amount / Math.max(menu.fluidHeld(index), 1), 1);
                TankView.draw(graphics, menu.fluid(index), x + 1, y + 1, tank.width() - 2, tank.height() - 2, full);
            }
        }
        for (int index = 0; index < layout.bars().size(); index++) {
            bar(graphics, layout.bars().get(index), Math.clamp(menu.bar(index), 0F, 1F));
        }
    }

    private void panel(GuiGraphicsExtractor graphics) {
        int right = leftPos + layout.width();
        int bottom = topPos + layout.height();
        // Its corners are cut, as those of the game are.
        graphics.fill(leftPos + 2, topPos, right - 2, bottom, EDGE);
        graphics.fill(leftPos, topPos + 2, right, bottom - 2, EDGE);
        graphics.fill(leftPos + 1, topPos + 1, right - 1, bottom - 1, EDGE);
        graphics.fill(leftPos + 1, topPos + 2, right - 2, bottom - 3, LIGHT);
        graphics.fill(leftPos + 2, topPos + 1, right - 3, bottom - 2, LIGHT);
        graphics.fill(leftPos + 3, topPos + 3, right - 1, bottom - 2, DARK);
        graphics.fill(leftPos + 3, topPos + 3, right - 2, bottom - 1, DARK);
        graphics.fill(leftPos + 3, topPos + 3, right - 3, bottom - 3, PANEL);
    }

    private static void hollow(GuiGraphicsExtractor graphics, int x, int y, int width, int height) {
        graphics.fill(x, y, x + width - 1, y + height - 1, SLOT_DARK);
        graphics.fill(x + 1, y + 1, x + width, y + height, LIGHT);
        graphics.fill(x + 1, y + 1, x + width - 1, y + height - 1, SLOT);
    }

    private void bar(GuiGraphicsExtractor graphics, Layout.Bar bar, float full) {
        int x = leftPos + bar.x();
        int y = topPos + bar.y();
        if (bar.kind().equals("arrow")) {
            arrow(graphics, x, y, bar, bar.width(), SLOT);
            arrow(graphics, x, y, bar, Math.round(bar.width() * full), bar.color());
            return;
        }
        hollow(graphics, x, y, bar.width(), bar.height());
        int right = x + bar.width() - 1;
        int bottom = y + bar.height() - 1;
        if (bar.kind().equals("up")) {
            graphics.fill(x + 1, bottom - Math.round((bar.height() - 2) * full), right, bottom, bar.color());
        } else {
            graphics.fill(x + 1, y + 1, x + 1 + Math.round((bar.width() - 2) * full), bottom, bar.color());
        }
    }

    /** The part of an arrow up to so many pixels from its left. */
    private static void arrow(GuiGraphicsExtractor graphics, int x, int y, Layout.Bar bar, int until, int color) {
        int half = bar.height() / 2;
        int neck = Math.max(bar.width() - half - 1, 0);
        int thin = Math.max(bar.height() / 6, 1);
        graphics.fill(x, y + half - thin, x + Math.min(until, neck), y + half + thin + 1, color);
        for (int column = neck; column < until; column++) {
            int reach = Math.max(half - (column - neck), 0);
            graphics.fill(x + column, y + half - reach, x + column + 1, y + half + reach + 1, color);
        }
    }

    @Override
    protected void extractLabels(GuiGraphicsExtractor graphics, int mouseX, int mouseY) {
        super.extractLabels(graphics, mouseX, mouseY);
        for (int index = 0; index < layout.texts().size(); index++) {
            Layout.Text text = layout.texts().get(index);
            String said = menu.text(index);
            if (said != null || text.given()) {
                Component shown = said == null ? name("text." + text.id()) : Component.literal(said);
                graphics.text(font, shown, text.x(), text.y(), text.color(), false);
            }
        }
        for (int index = 0; index < layout.buttons().size(); index++) {
            Layout.Button button = layout.buttons().get(index);
            graphics.item(
                    icons.get(index),
                    button.x() + (button.width() - 16) / 2,
                    button.y() + (button.height() - 16) / 2);
        }
    }

    @Override
    protected void extractTooltip(GuiGraphicsExtractor graphics, int mouseX, int mouseY) {
        super.extractTooltip(graphics, mouseX, mouseY);
        for (int index = 0; index < layout.tanks().size(); index++) {
            Layout.TankAt tank = layout.tanks().get(index);
            if (isHovering(tank.x(), tank.y(), tank.width(), tank.height(), mouseX, mouseY)) {
                Component about = TankView.about(
                        menu.fluid(index), menu.fluidAmount(index), menu.fluidHeld(index));
                graphics.setTooltipForNextFrame(font, about, mouseX, mouseY);
            }
        }
        for (Layout.Bar bar : layout.bars()) {
            if (bar.energy() && isHovering(bar.x(), bar.y(), bar.width(), bar.height(), mouseX, mouseY)) {
                String amount = String.format(Locale.ROOT, "%,d / %,d FE", menu.energy(), menu.energyHeld());
                graphics.setTooltipForNextFrame(font, Component.literal(amount), mouseX, mouseY);
            }
        }
    }
}
