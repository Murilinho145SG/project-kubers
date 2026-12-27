package kubers.krs.game;

import java.util.Map;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.tags.TagKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ToolMaterial;
import net.minecraft.world.item.equipment.ArmorMaterial;
import net.minecraft.world.item.equipment.ArmorType;
import net.minecraft.world.item.equipment.EquipmentAssets;

/** Tools and armor. All their numbers come from the Rust side. */
final class Gear {
    private Gear() {}

    static Item.Properties add(Item.Properties to, String namespace, Content.ItemAbout about) {
        if (about.armor() != null) {
            return armor(to, namespace, about.armor());
        }
        Content.ToolAbout tool = about.tool();
        return switch (tool == null ? "" : tool.kind()) {
            case "sword" -> to.sword(material(tool), tool.damage(), tool.attacks());
            case "pickaxe" -> to.pickaxe(material(tool), tool.damage(), tool.attacks());
            // The others say it themselves, unless the program is to be asked first.
            case "axe" -> about.usable() ? to.axe(material(tool), tool.damage(), tool.attacks()) : to;
            case "hoe" -> about.usable() ? to.hoe(material(tool), tool.damage(), tool.attacks()) : to;
            case "shovel" -> about.usable() ? to.shovel(material(tool), tool.damage(), tool.attacks()) : to;
            default -> to;
        };
    }

    static ToolMaterial material(Content.ToolAbout tool) {
        return new ToolMaterial(
                TagKey.create(Registries.BLOCK, Identifier.parse(tool.wrong())),
                tool.durability(),
                tool.speed(),
                tool.bonus(),
                tool.enchanting(),
                TagKey.create(Registries.ITEM, Identifier.parse(tool.repair())));
    }

    private static Item.Properties armor(Item.Properties to, String namespace, Content.ArmorAbout armor) {
        ArmorType piece =
                switch (armor.piece()) {
                    case "helmet" -> ArmorType.HELMET;
                    case "chestplate" -> ArmorType.CHESTPLATE;
                    case "leggings" -> ArmorType.LEGGINGS;
                    default -> ArmorType.BOOTS;
                };
        ArmorMaterial material = new ArmorMaterial(
                armor.lasts(),
                Map.of(piece, armor.protects()),
                armor.enchanting(),
                SoundEvents.ARMOR_EQUIP_IRON,
                armor.toughness(),
                armor.steadiness(),
                TagKey.create(Registries.ITEM, Identifier.parse(armor.repair())),
                ResourceKey.create(
                        EquipmentAssets.ROOT_ID, Identifier.fromNamespaceAndPath(namespace, armor.looks())));
        return to.humanoidArmor(material, piece);
    }
}
