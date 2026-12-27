package kubers.krs.game;

import java.util.Locale;
import java.util.UUID;
import kubers.krs.Event;
import kubers.krs.Stores;
import kubers.krs.Value;
import kubers.krs.World.Place;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;

/** Turns what the game's methods take and give into what programs know, and back. */
final class Values {
    private Values() {}

    static Value told(Object held) {
        return new Value(
                switch (held) {
                    case null -> null;
                    case Boolean flag -> flag;
                    case Character letter -> letter.toString();
                    case Float number -> number.doubleValue();
                    case Double number -> number;
                    case Number number -> number.longValue();
                    case String text -> text;
                    case Component text -> text.getString();
                    case BlockPos pos -> GameWorld.place(pos);
                    case BlockState state -> block(state.getBlock());
                    case Block block -> block(block);
                    case ItemStack stack -> new Stores.Stack(item(stack.getItem()), stack.getCount());
                    case Item item -> new Stores.Stack(item(item), 1);
                    case Enum<?> one -> one.name().toLowerCase(Locale.ROOT);
                    case Entity entity when Questions.being(entity) != null -> Questions.being(entity);
                    default -> new Value.Other(held.getClass().getSimpleName());
                });
    }

    private static Value.Block block(Block block) {
        return new Value.Block(BuiltInRegistries.BLOCK.getKey(block).toString());
    }

    private static String item(Item item) {
        return BuiltInRegistries.ITEM.getKey(item).toString();
    }

    /** There is nothing of that kind that the value could stand for. */
    static final class Unfit extends Exception {
        private static final long serialVersionUID = 1;

        Unfit(Value value, Class<?> type) {
            super(value.held() + " cannot be a " + type.getSimpleName());
        }
    }

    /**
     * What a program means.
     *
     * @param before what is there now, which stays when the program gave back what it was told of it
     * @param type what it has to be
     */
    static Object meant(Value value, Object before, Class<?> type, ServerLevel level) throws Unfit {
        if (value.equals(told(before)) && (before != null || !type.isPrimitive())) {
            return before;
        }
        Object meant =
                switch (value.held()) {
                    case Boolean flag when type == boolean.class || type == Boolean.class -> flag;
                    case Long number -> number(number, number.doubleValue(), type);
                    case Double number -> number(number.longValue(), number, type);
                    case String text -> text(text, type);
                    case Place place when type.isAssignableFrom(BlockPos.class) ->
                        new BlockPos(place.x(), place.y(), place.z());
                    case Event.Mob mob -> entity(mob.id(), type, level);
                    case Event.Who player -> entity(player.id(), type, level);
                    case Value.Block block -> block(block.name(), type);
                    case Stores.Stack stack -> items(stack, type);
                    case null, default -> null;
                };
        if (meant == null) {
            throw new Unfit(value, type);
        }
        return meant;
    }

    private static Object number(long whole, double decimal, Class<?> type) {
        return switch (type.getName()) {
            case "byte", "java.lang.Byte" -> (byte) whole;
            case "short", "java.lang.Short" -> (short) whole;
            case "int", "java.lang.Integer" -> (int) whole;
            case "long", "java.lang.Long" -> whole;
            case "float", "java.lang.Float" -> (float) decimal;
            case "double", "java.lang.Double" -> decimal;
            default -> null;
        };
    }

    private static Object text(String text, Class<?> type) {
        if (type.isEnum()) {
            for (Object one : type.getEnumConstants()) {
                if (((Enum<?>) one).name().equalsIgnoreCase(text)) {
                    return one;
                }
            }
            return null;
        }
        if ((type == char.class || type == Character.class) && text.length() == 1) {
            return text.charAt(0);
        }
        if (type == String.class || type == CharSequence.class) {
            return text;
        }
        return type.isAssignableFrom(Component.class) ? Component.literal(text) : null;
    }

    private static Object entity(UUID id, Class<?> type, ServerLevel level) {
        Entity found = level.getEntity(id);
        return type.isInstance(found) ? found : null;
    }

    private static Object block(String name, Class<?> type) {
        Block block = GameWorld.find(BuiltInRegistries.BLOCK, name);
        if (block == null) {
            return null;
        }
        return type.isAssignableFrom(BlockState.class)
                ? block.defaultBlockState()
                : type.isInstance(block) ? block : null;
    }

    private static Object items(Stores.Stack stack, Class<?> type) {
        Item item = GameWorld.find(BuiltInRegistries.ITEM, stack.item());
        if (item == null) {
            return null;
        }
        return type.isAssignableFrom(ItemStack.class)
                ? new ItemStack(item, stack.count())
                : type.isInstance(item) ? item : null;
    }
}
