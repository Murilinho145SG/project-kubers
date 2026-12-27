package kubers.krs.game;

import java.util.List;
import kubers.krs.Event;
import kubers.krs.World.Place;
import net.minecraft.ChatFormatting;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.ItemLore;
import net.minecraft.world.item.context.UseOnContext;
import net.minecraft.world.level.Level;

/** An item of a mod that does something when it is used or eaten. */
final class KrsItem extends Item {
    private final KrsMod mod;
    private final String name;
    private final boolean isUsable;

    KrsItem(KrsMod mod, Identifier id, Content.ItemAbout about) {
        super(properties(id, about));
        this.mod = mod;
        name = id.toString();
        isUsable = about.usable();
    }

    static Item.Properties properties(Identifier id, Content.ItemAbout about) {
        Item.Properties properties =
                new Item.Properties().setId(ResourceKey.create(Registries.ITEM, id)).stacksTo(about.stack());
        if (about.food() != null) {
            Content.Food food = about.food();
            properties = properties.food(new FoodProperties(food.hunger(), food.saturation(), food.always()));
        }
        if (about.glint()) {
            properties = properties.component(DataComponents.ENCHANTMENT_GLINT_OVERRIDE, true);
        }
        if (about.tooltip()) {
            Component text = Component.translatable("item." + id.getNamespace() + "." + id.getPath() + ".tooltip")
                    .withStyle(style -> style.withColor(ChatFormatting.GRAY).withItalic(false));
            properties = properties.component(DataComponents.LORE, new ItemLore(List.of(text)));
        }
        return properties;
    }

    @Override
    public InteractionResult use(Level level, Player player, InteractionHand hand) {
        return isUsable ? used(level, player, null) : super.use(level, player, hand);
    }

    // The game asks only one of the two: the player's side takes this one for done.
    @Override
    public InteractionResult useOn(UseOnContext context) {
        Player player = context.getPlayer();
        return player == null || !isUsable
                ? super.useOn(context)
                : used(context.getLevel(), player, GameWorld.place(context.getClickedPos()));
    }

    private InteractionResult used(Level level, Player player, Place place) {
        return !(level instanceof ServerLevel world)
                        || mod.tell(world, Event.itemUsed(name, KrsMod.who(player), place), player)
                ? InteractionResult.SUCCESS
                : InteractionResult.PASS;
    }

    @Override
    public ItemStack finishUsingItem(ItemStack stack, Level level, LivingEntity by) {
        ItemStack left = super.finishUsingItem(stack, level, by);
        if (level instanceof ServerLevel world && by instanceof Player player) {
            mod.tell(world, Event.itemEaten(name, KrsMod.who(player)), player);
        }
        return left;
    }
}
