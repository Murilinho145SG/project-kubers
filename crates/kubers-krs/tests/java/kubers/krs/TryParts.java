package kubers.krs;

import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import java.util.stream.Stream;

/** What blocks hold, and creatures: prints what was asked of them, and always answers the same. */
final class TryParts implements InvocationHandler {
    static final Event.Mob PIG = new Event.Mob(new UUID(5, -6), "minecraft:pig");
    static final Event.Mob IMP = new Event.Mob(new UUID(-7, 8), "tryout:imp");

    private TryParts() {}

    static <T> T of(Class<T> part) {
        return part.cast(Proxy.newProxyInstance(part.getClassLoader(), new Class<?>[] {part}, new TryParts()));
    }

    /**
     * Has the program change some values that a method takes, of every kind there is.
     *
     * @param arguments the names of the program's hooks, after the program itself
     */
    static void values(Program program, World world, String[] arguments) throws Failure {
        List<Value> takes = Stream.of(
                        null,
                        true,
                        1L << 40,
                        -2.5,
                        "Zoë",
                        new World.Place(1, -2, 3),
                        PIG,
                        new Event.Who(new UUID(-2, 3), "Zoë"),
                        new Value.Block("minecraft:dirt"),
                        new Stores.Stack("minecraft:stick", 3),
                        new Value.Other("Level"))
                .map(Value::new)
                .toList();
        List<Value> after = program.ask(world, Event.hooked(arguments[1], new Value(PIG), takes, null))
                .takes();
        System.out.println("back as they were: " + after.reversed().equals(takes));
        Value gives = new Value(2L);
        System.out.println(program.ask(world, Event.hooked(arguments[2], new Value(null), List.of(), gives))
                .gives());
        System.out.println("goes on: " + program.ask(world, Event.hooked(arguments[3], new Value(null), List.of(), null)));
    }

    @Override
    public Object invoke(Object proxy, Method method, Object[] arguments) {
        System.out.println(method.getName() + " " + Arrays.toString(arguments));
        return switch (method.getName()) {
            case "contents" -> Arrays.asList(new Stores.Stack("minecraft:stick", 3), null);
            case "energy" -> 70;
            case "addEnergy", "offerItem", "offerEnergy" -> 5;
            case "requestItem" -> -World.OUT_OF_REACH;
            case "insert" -> World.NO_ROOM;
            case "near" -> List.of(PIG, IMP);
            case "summon" -> arguments[1].equals(PIG.kind()) ? PIG : null;
            case "isKind" -> arguments[0].equals(IMP.kind());
            case "placeOf" -> new World.Place(4, 5, 6);
            case "health" -> 4.5F;
            case "inTank" -> new Fluids.Amount("minecraft:lava", 250);
            case "offer", "request" -> 40;
            case "play" -> World.UNKNOWN_NAME;
            default -> World.DONE;
        };
    }
}
