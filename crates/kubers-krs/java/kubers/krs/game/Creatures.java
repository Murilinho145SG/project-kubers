package kubers.krs.game;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.SpawnPlacementTypes;
import net.minecraft.world.entity.SpawnPlacements;
import net.minecraft.world.entity.animal.Animal;
import net.minecraft.world.entity.monster.Monster;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.SpawnEggItem;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.event.entity.EntityAttributeCreationEvent;
import net.neoforged.neoforge.event.entity.RegisterSpawnPlacementsEvent;
import net.neoforged.neoforge.registries.RegisterEvent;

/** All kinds of creatures that mods add. */
final class Creatures {
    private final List<KrsMod> mods;
    private final List<MobKind> kinds = new ArrayList<>();

    /** @param mods all of them, which need not be there yet */
    Creatures(List<KrsMod> mods) {
        this.mods = mods;
    }

    List<MobKind> kinds() {
        return kinds;
    }

    void follow(IEventBus bus) {
        bus.addListener(
                EntityAttributeCreationEvent.class,
                event -> kinds.forEach(kind -> event.put(kind.type(), kind.attributes())));
        bus.addListener(RegisterSpawnPlacementsEvent.class, event -> kinds.forEach(kind -> place(event, kind)));
    }

    /** Where the game may put them by itself: monsters where it is dark, animals on grass. */
    @SuppressWarnings("unchecked")
    private static void place(RegisterSpawnPlacementsEvent event, MobKind kind) {
        if (kind.isMonster()) {
            place(event, (EntityType<Mob>) kind.type(), Monster::checkMonsterSpawnRules);
        } else {
            place(event, (EntityType<Animal>) kind.type(), Animal::checkAnimalSpawnRules);
        }
    }

    private static <T extends Mob> void place(
            RegisterSpawnPlacementsEvent event, EntityType<T> type, SpawnPlacements.SpawnPredicate<T> when) {
        event.register(
                type,
                SpawnPlacementTypes.ON_GROUND,
                Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                when,
                RegisterSpawnPlacementsEvent.Operation.REPLACE);
    }

    void register(RegisterEvent event) {
        if (event.getRegistryKey().equals(Registries.ENTITY_TYPE)) {
            for (KrsMod mod : mods) {
                for (Content.MobAbout about : mod.about().mobs()) {
                    MobKind kind = new MobKind(mod, about);
                    event.register(Registries.ENTITY_TYPE, kind.id(), kind::makeType);
                    kinds.add(kind);
                }
            }
        }
    }

    /** The game takes items after creatures. */
    List<Item> registerEggs(RegisterEvent event) {
        List<Item> eggs = new ArrayList<>();
        for (MobKind kind : kinds) {
            Identifier id = Identifier.fromNamespaceAndPath(
                    kind.id().getNamespace(), kind.id().getPath() + "_spawn_egg");
            Component mob = Component.translatable(
                    "entity." + kind.id().getNamespace() + "." + kind.id().getPath());
            Component name = Component.translatable("kubers_krs.spawn_egg", mob);
            Item egg = new SpawnEggItem(new Item.Properties()
                    .setId(ResourceKey.create(Registries.ITEM, id))
                    .spawnEgg(kind.type())) {
                // A name among the properties gives way to the one made of the id.
                @Override
                public Component getName(ItemStack stack) {
                    return name;
                }
            };
            event.register(Registries.ITEM, id, () -> egg);
            eggs.add(egg);
        }
        return eggs;
    }
}
