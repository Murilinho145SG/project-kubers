package kubers.krs;

import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.UUID;

/** Uses the blocks of the trial mod, printing what comes of it. */
public final class TryProgram {
    private static final Event.Who PLAYER = new Event.Who(new UUID(-2, 3), "Zoë");

    private static final World WORLD = new World() {
        @Override
        public String blockAt(Place place) {
            // As long as they come, and longer.
            return place.x() < 0 ? null : "a:" + "long".repeat(place.x());
        }

        @Override
        public int setBlock(Place place, String block) {
            System.out.println("set " + block);
            return block.equals("minecraft:stone") ? DONE : UNKNOWN_NAME;
        }

        @Override
        public int wakeAfter(Place place, int ticks) {
            System.out.println("wake after " + ticks);
            return NOT_YOURS;
        }

        @Override
        public int playSound(Place place, String sound) {
            System.out.println("sound " + sound);
            return DONE;
        }

        @Override
        public void announce(String text) {
            System.out.println("announced " + text);
        }

        @Override
        public void say(UUID player, String text) {
            System.out.println("said " + text);
        }

        @Override
        public void show(UUID player, String text) {
            System.out.println("shown " + text);
        }

        @Override
        public Place placeOf(UUID player) {
            return player.equals(PLAYER.id()) ? new Place(1, -2, 3) : null;
        }

        @Override
        public String held(UUID player) {
            return null;
        }

        @Override
        public int count(UUID player, String item) {
            return 7;
        }

        @Override
        public int give(UUID player, String item, int count) {
            System.out.println("give " + count + " " + item);
            return DONE;
        }

        @Override
        public int take(UUID player, String item, int count) {
            System.out.println("take " + count);
            return NOT_ENOUGH;
        }

        @Override
        public long now() {
            return 1L << 40;
        }

        @Override
        public String dimension() {
            return "a:moon";
        }

        @Override
        public boolean isDay() {
            return true;
        }

        @Override
        public boolean isRaining() {
            return false;
        }

        @Override
        public String command(String command) {
            return command.equals("good") ? null : "no " + command;
        }

        @Override
        public List<Event.Who> players() {
            return List.of(PLAYER, new Event.Who(new UUID(5, 6), "Rui"));
        }

        @Override
        public String lookAt(Place place) {
            return "lit";
        }

        @Override
        public int setLook(Place place, String look) {
            System.out.println("look " + look);
            return DONE;
        }

        @Override
        public int front(Place place) {
            return place.x() < 0 ? -1 : 5;
        }

        @Override
        public boolean isPowered(Place place) {
            return true;
        }

        @Override
        public int light(Place place) {
            return 15;
        }

        @Override
        public int breakBlock(Place place, boolean drops) {
            System.out.println("break, drops " + drops);
            return DONE;
        }

        @Override
        public int dropItem(Place place, String item, int count) {
            System.out.println("drop " + count + " " + item);
            return DONE;
        }

        @Override
        public int particles(Place place, String kind, int count) {
            System.out.println(count + " particles " + kind);
            return DONE;
        }

        @Override
        public int explode(Place place, float power) {
            System.out.println("explode " + power);
            return DONE;
        }

        @Override
        public void title(UUID player, String text, String below) {
            System.out.println("title " + text + " over " + below);
        }

        @Override
        public int teleport(UUID player, Place place) {
            System.out.println("teleport to " + place);
            return DONE;
        }

        @Override
        public boolean isSneaking(UUID player) {
            return true;
        }

        @Override
        public boolean isCreative(UUID player) {
            return false;
        }

        @Override
        public float health(UUID player) {
            return 7.5f;
        }

        @Override
        public void heal(UUID player, float halfHearts) {
            System.out.println("heal " + halfHearts);
        }

        @Override
        public void hurt(UUID player, float halfHearts) {
            System.out.println("hurt " + halfHearts);
        }

        @Override
        public int effect(UUID player, String effect, int seconds, int level) {
            System.out.println(effect + " " + level + " for " + seconds);
            return DONE;
        }

        @Override
        public void experience(UUID player, int points) {
            System.out.println("experience " + points);
        }

        @Override
        public boolean wears(UUID player, String item) {
            return item.equals("tryout:hat");
        }

        @Override
        public void wearHeld(UUID player, int uses) {
            System.out.println("wear " + uses);
        }

        @Override
        public Mobs mobs() {
            return TryParts.of(Mobs.class);
        }

        @Override
        public Stores stores() {
            return TryParts.of(Stores.class);
        }

        @Override
        public Fluids fluids() {
            return TryParts.of(Fluids.class);
        }
    };

    private static void use(Program program, int x, int y) {
        tell(program, Event.blockUsed("tryout:box", new World.Place(x, y, 0), PLAYER));
    }

    private static void tell(Program program, Event event) {
        try {
            System.out.println(program.tell(WORLD, event));
        } catch (Failure failure) {
            System.out.println(failure.kind() + ": " + failure.getMessage());
        }
    }

    private static Answer ask(Program program, Event event) throws Failure {
        return program.ask(WORLD, event);
    }

    public static void main(String[] arguments) throws Exception {
        System.setOut(new PrintStream(System.out, true, StandardCharsets.UTF_8));
        byte[] code = Files.readAllBytes(Path.of(arguments[0]));
        Program program = new Program(code, text -> System.out.println("log " + text));
        program.start();
        use(program, 1, 0);
        use(program, 30, 0);
        use(program, -1, 0);
        use(program, 0, 1);
        use(program, 0, 9);
        use(program, 0, 2);
        use(program, 1, 0);
        use(program, 0, 10);
        use(program, 0, 3);
        System.out.println("interrupted: " + Thread.interrupted());
        use(program, 1, 0);

        use(program, 1, 4);
        World.Place place = new World.Place(-1, 5, 70000);
        tell(program, Event.blockPlaced("tryout:box", place, PLAYER));
        tell(program, Event.blockBroken("tryout:box", place, PLAYER));
        tell(program, Event.blockTimer("tryout:clock", place));
        tell(program, Event.itemUsed("tryout:rod", PLAYER, place));
        tell(program, Event.itemUsed("tryout:rod", PLAYER, null));
        use(program, 1, 5);
        tell(program, Event.itemEaten("tryout:pie", PLAYER));
        tell(program, Event.blockSteppedOn("tryout:box", place, PLAYER));
        tell(program, Event.blockUpdated("tryout:box", place));
        tell(program, Event.commandUsed("home", "of Zoë", PLAYER));
        tell(program, Event.commandUsed("fail", "", PLAYER));
        tell(program, Event.playerJoined(PLAYER));
        tell(program, Event.mobKilled("minecraft:zombie", place, PLAYER));
        tell(program, Event.everySecond());
        use(program, 1, 6);
        use(program, 1, 7);
        tell(program, Event.buttonPressed("tryout:box", "go", PLAYER, place));
        tell(program, Event.buttonPressed("tryout:shop", "buy", PLAYER, null));
        tell(program, Event.contentsChanged("tryout:box", place));
        tell(program, Event.mobUsed(TryParts.IMP, place, PLAYER));
        tell(program, Event.mobUsed(TryParts.IMP, place, PLAYER));
        tell(program, Event.mobHurt(TryParts.IMP, place, 1.5F, PLAYER));
        tell(program, Event.mobHurt(TryParts.IMP, place, 2, null));
        tell(program, Event.mobThinks(TryParts.IMP, place));
        tell(program, Event.mobDied(TryParts.IMP, place));
        tell(program, Event.mobGone(TryParts.IMP));
        tell(program, Event.mobUsed(TryParts.IMP, place, PLAYER));
        tell(program, Event.itemHit("tryout:rod", TryParts.PIG, place, 3, PLAYER));
        tell(program, Event.itemMined("tryout:rod", "minecraft:dirt", place, PLAYER));

        use(program, 1, 8);
        for (Event event : List.of(
                Event.mayBreak("minecraft:bedrock", place, PLAYER),
                Event.mayBreak("minecraft:dirt", place, PLAYER),
                Event.mayPlace("minecraft:tnt", place, PLAYER),
                Event.mayUse("minecraft:chest", place, PLAYER),
                Event.maySpawn("minecraft:bat", place))) {
            System.out.println("against: " + (ask(program, event) != null));
        }
        Answer harm = ask(program, Event.hurting(PLAYER, place, 3, "minecraft:fall", null));
        System.out.println("hurts " + harm.decimal());
        harm = ask(program, Event.hurting(TryParts.PIG, place, 3, "minecraft:arrow", PLAYER));
        System.out.println("goes on: " + (harm == null));
        System.out.println("says " + ask(program, Event.chat("Olá", PLAYER)).text());
        System.out.println("silent: " + ask(program, Event.chat("", PLAYER)).isEmpty());
        TryParts.values(program, WORLD, arguments);

        System.out.println("saved " + new String(program.save(), StandardCharsets.UTF_8));
        use(program, 1, 0);
        use(program, 0, 2);
        System.out.println("to save: " + program.save());
        use(program, 1, 0);
        program.replace(code);
        use(program, 1, 0);
        tell(program, Event.blockGone("tryout:box", new World.Place(1, 0, 0)));
        try {
            program.replace(new byte[] {1, 2, 3});
        } catch (Failure failure) {
            System.out.println(failure.kind());
        }
        use(program, 1, 0);
        program.open(null);
        use(program, 1, 0);
        try {
            program.open("nonsense".getBytes(StandardCharsets.UTF_8));
        } catch (Failure failure) {
            System.out.println(failure.kind() + ": " + failure.getMessage());
        }
        System.out.println("to save: " + program.save());
    }
}
