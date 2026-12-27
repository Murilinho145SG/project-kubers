package kubers.krs;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ThreadLocalRandom;
import java.util.function.Consumer;
import java.util.function.Supplier;
import java.util.function.ToIntFunction;
import java.util.stream.Stream;

/**
 * What programs can call, by name. The other half is {@code host.rs} in the crate {@code
 * kubers-mod}, which writes the same down in the same order.
 */
final class Calls {
    /** Takes what a program wrote down, for a number. */
    record Call(String name, ToIntFunction<Wire.Reader> does) {}

    private final Supplier<World> world;
    private final ToIntFunction<byte[]> answer;
    private final List<Call> all = new ArrayList<>();

    /**
     * @param world the one that the program is dealing with
     * @param answer keeps bytes for the program to fetch, and gives how many they are
     * @param panic takes what went wrong, before the program ends
     */
    Calls(Supplier<World> world, ToIntFunction<byte[]> answer, Consumer<String> log, Consumer<String> panic) {
        this.world = world;
        this.answer = answer;
        does("log_", request -> log.accept(request.text()));
        does("panicked_", request -> panic.accept(request.text()));
        gives("random_", request -> ThreadLocalRandom.current().nextInt());
        addWorld();
        addPlaces();
        addPlayers();
    }

    Stream<Call> all() {
        return all.stream();
    }

    private void addWorld() {
        does("announce_", request -> world().announce(request.text()));
        gives("now_", request -> {
            ByteBuffer bytes = ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN);
            return answer.applyAsInt(bytes.putLong(world().now()).array());
        });
        gives("dimension_", request -> answer(world().dimension()));
        tells("is_day_", request -> world().isDay());
        tells("is_raining_", request -> world().isRaining());
        gives("command_", request -> answer(world().command(request.text())));
        gives("players_", request -> {
            Wire.Writer players = new Wire.Writer();
            world().players().forEach(players::player);
            return answer.applyAsInt(players.bytes());
        });
    }

    private void addPlaces() {
        gives("block_at_", request -> answer(world().blockAt(request.place())));
        gives("set_block_", request -> world().setBlock(request.place(), request.text()));
        gives("wake_after_", request -> world().wakeAfter(request.place(), request.number()));
        gives("play_sound_", request -> world().playSound(request.place(), request.text()));
        gives("look_at_", request -> answer(world().lookAt(request.place())));
        gives("set_look_", request -> world().setLook(request.place(), request.text()));
        gives("front_", request -> world().front(request.place()));
        tells("is_powered_", request -> world().isPowered(request.place()));
        gives("light_", request -> world().light(request.place()));
        gives("break_block_", request -> world().breakBlock(request.place(), request.number() != 0));
        gives("drop_item_", request -> world().dropItem(request.place(), request.text(), request.number()));
        gives("particles_", request -> world().particles(request.place(), request.text(), request.number()));
        gives("explode_", request -> world().explode(request.place(), request.decimal()));
    }

    private void addPlayers() {
        does("say_", request -> world().say(request.player(), request.text()));
        does("show_", request -> world().show(request.player(), request.text()));
        does("title_", request -> world().title(request.player(), request.text(), request.text()));
        gives("player_place_", request -> {
            World.Place place = world().placeOf(request.player());
            return place == null ? -1 : answer.applyAsInt(new Wire.Writer().place(place).bytes());
        });
        gives("teleport_", request -> world().teleport(request.player(), request.place()));
        tells("is_sneaking_", request -> world().isSneaking(request.player()));
        tells("is_creative_", request -> world().isCreative(request.player()));
        gives("health_", request -> Float.floatToIntBits(world().health(request.player())));
        does("heal_", request -> world().heal(request.player(), request.decimal()));
        does("hurt_", request -> world().hurt(request.player(), request.decimal()));
        gives(
                "effect_",
                request -> world().effect(request.player(), request.text(), request.number(), request.number()));
        does("experience_", request -> world().experience(request.player(), request.number()));
        gives("held_", request -> answer(world().held(request.player())));
        gives("count_", request -> world().count(request.player(), request.text()));
        gives("give_", request -> world().give(request.player(), request.text(), request.number()));
        gives("take_", request -> world().take(request.player(), request.text(), request.number()));
    }

    private World world() {
        return world.get();
    }

    private void gives(String name, ToIntFunction<Wire.Reader> does) {
        all.add(new Call(name, does));
    }

    private interface Asks {
        boolean of(Wire.Reader request);
    }

    private void tells(String name, Asks asks) {
        gives(name, request -> asks.of(request) ? 1 : 0);
    }

    private void does(String name, Consumer<Wire.Reader> does) {
        gives(name, request -> {
            does.accept(request);
            return World.DONE;
        });
    }

    /** Gives how long a text is, or -1 when there is none. */
    private int answer(String text) {
        return text == null ? -1 : answer.applyAsInt(text.getBytes(StandardCharsets.UTF_8));
    }
}
