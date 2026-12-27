package kubers.krs;

import java.util.Objects;
import java.util.UUID;
import kubers.krs.World.Place;

/**
 * Something that a method of the game takes or gives, the way programs get to see it. The numbers of
 * the kinds are the same in {@code hook.rs} of the crate {@code kubers-mod}.
 *
 * @param held null for nothing at all, a {@link Boolean}, a {@link Long}, a {@link Double}, a {@link
 *     String}, a {@link Place}, an {@link Event.Mob}, an {@link Event.Who}, a {@link Block}, a
 *     {@link Stores.Stack} or an {@link Other}
 */
public record Value(Object held) {
    /** A kind of block, by its name. */
    public record Block(String name) {}

    /** What programs cannot deal with, by the name of its class. */
    public record Other(String type) {}

    void write(Wire.Writer to) {
        switch (held) {
            case null -> to.number(0);
            case Boolean flag -> to.number(1).number(flag ? 1 : 0);
            case Long number -> to.number(2).whole(number);
            case Double number -> to.number(3).whole(Double.doubleToLongBits(number));
            case String text -> to.number(4).text(text);
            case Place place -> to.number(5).place(place);
            case Event.Mob mob -> to.number(6).mob(mob);
            case Event.Who player -> to.number(7).player(player);
            case Block block -> to.number(8).text(block.name());
            case Stores.Stack stack -> to.number(9).text(stack.item()).number(stack.count());
            case Other other -> to.number(10).text(other.type());
            default -> throw new IllegalArgumentException("no value: " + held);
        }
    }

    static Value read(Wire.Reader from) {
        int kind = from.number();
        return new Value(
                switch (kind) {
                    case 0 -> null;
                    case 1 -> from.number() != 0;
                    case 2 -> from.whole();
                    case 3 -> Double.longBitsToDouble(from.whole());
                    case 4 -> from.text();
                    case 5 -> from.place();
                    case 6 -> {
                        UUID id = from.id();
                        yield new Event.Mob(id, from.text());
                    }
                    case 7 -> {
                        UUID id = from.id();
                        yield new Event.Who(id, from.text());
                    }
                    case 8 -> new Block(from.text());
                    case 9 -> new Stores.Stack(from.text(), from.number());
                    default -> new Other(from.text());
                });
    }

    /** Players and creatures are the same by their id, whatever they are called by now. */
    @Override
    public boolean equals(Object other) {
        return other instanceof Value value && Objects.equals(id(), value.id());
    }

    @Override
    public int hashCode() {
        return Objects.hashCode(id());
    }

    private Object id() {
        return switch (held) {
            case Event.Mob mob -> mob.id();
            case Event.Who player -> player.id();
            case null, default -> held;
        };
    }
}
