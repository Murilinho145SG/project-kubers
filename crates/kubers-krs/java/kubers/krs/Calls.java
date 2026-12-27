package kubers.krs;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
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
     * @param answered takes what the program answers to a question
     * @param panic takes what went wrong, before the program ends
     */
    Calls(
            Supplier<World> world,
            ToIntFunction<byte[]> answer,
            Consumer<byte[]> answered,
            Consumer<String> log,
            Consumer<String> panic) {
        this.world = world;
        this.answer = answer;
        does("answer_", request -> answered.accept(request.all()));
        does("log_", request -> log.accept(request.text()));
        does("panicked_", request -> panic.accept(request.text()));
        gives("random_", request -> ThreadLocalRandom.current().nextInt());
        addWorld();
        addPlaces();
        addPlayers();
        addStores();
        addMobs();
        addFluids();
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
        does("say_", request -> world().say(request.id(), request.text()));
        does("show_", request -> world().show(request.id(), request.text()));
        does("title_", request -> world().title(request.id(), request.text(), request.text()));
        gives("player_place_", request -> {
            World.Place place = world().placeOf(request.id());
            return place == null ? -1 : answer.applyAsInt(new Wire.Writer().place(place).bytes());
        });
        gives("teleport_", request -> world().teleport(request.id(), request.place()));
        tells("is_sneaking_", request -> world().isSneaking(request.id()));
        tells("is_creative_", request -> world().isCreative(request.id()));
        gives("health_", request -> Float.floatToIntBits(world().health(request.id())));
        does("heal_", request -> world().heal(request.id(), request.decimal()));
        does("hurt_", request -> world().hurt(request.id(), request.decimal()));
        gives(
                "effect_",
                request -> world().effect(request.id(), request.text(), request.number(), request.number()));
        does("experience_", request -> world().experience(request.id(), request.number()));
        gives("held_", request -> answer(world().held(request.id())));
        gives("count_", request -> world().count(request.id(), request.text()));
        gives("give_", request -> world().give(request.id(), request.text(), request.number()));
        gives("take_", request -> world().take(request.id(), request.text(), request.number()));
    }

    private void addStores() {
        gives("contents_", request -> {
            List<Stores.Stack> contents = stores().contents(request.place(), request.text());
            if (contents == null) {
                return -1;
            }
            Wire.Writer all = new Wire.Writer();
            for (Stores.Stack stack : contents) {
                all.text(stack == null ? "" : stack.item()).number(stack == null ? 0 : stack.count());
            }
            return answer.applyAsInt(all.bytes());
        });
        gives(
                "insert_",
                request -> stores().insert(request.place(), request.text(), request.text(), request.number()));
        gives(
                "extract_",
                request -> stores().extract(request.place(), request.text(), request.text(), request.number()));
        gives("energy_", request -> stores().energy(request.place()));
        gives("add_energy_", request -> stores().addEnergy(request.place(), request.number()));
        gives("use_energy_", request -> stores().useEnergy(request.place(), request.number()));
        gives(
                "offer_item_",
                request -> stores().offerItem(request.place(), request.number(), request.text(), request.number()));
        gives(
                "request_item_",
                request -> stores().requestItem(request.place(), request.number(), request.text(), request.number()));
        gives(
                "offer_energy_",
                request -> stores().offerEnergy(request.place(), request.number(), request.number()));
        gives("set_bar_", request -> stores().setBar(request.place(), request.text(), request.number()));
        gives("set_text_", request -> stores().setText(request.place(), request.text(), request.text()));
        gives("open_block_", request -> stores().openBlock(request.id(), request.place()));
        gives("open_screen_", request -> {
            UUID player = request.id();
            String screen = request.text();
            Map<String, String> texts = new HashMap<>();
            for (int left = request.number(); left > 0; left--) {
                texts.put(request.text(), request.text());
            }
            return stores().openScreen(player, screen, texts);
        });
    }

    private void addMobs() {
        tells("wears_", request -> world().wears(request.id(), request.text()));
        does("wear_held_", request -> world().wearHeld(request.id(), request.number()));
        gives("mobs_near_", request -> {
            Wire.Writer all = new Wire.Writer();
            mobs().near(request.place(), request.decimal(), request.text()).forEach(all::mob);
            return answer.applyAsInt(all.bytes());
        });
        gives("summon_", request -> {
            World.Place place = request.place();
            String kind = request.text();
            Event.Mob mob = mobs().summon(place, kind);
            if (mob == null) {
                return mobs().isKind(kind) ? -World.OUT_OF_REACH : -World.UNKNOWN_NAME;
            }
            return answer.applyAsInt(new Wire.Writer().mob(mob).bytes());
        });
        gives("mob_place_", request -> {
            World.Place place = mobs().placeOf(request.id());
            return place == null ? -1 : answer.applyAsInt(new Wire.Writer().place(place).bytes());
        });
        gives("mob_health_", request -> Float.floatToIntBits(mobs().health(request.id())));
        gives("heal_mob_", request -> mobs().heal(request.id(), request.decimal()));
        gives("hurt_mob_", request -> mobs().hurt(request.id(), request.decimal()));
        gives(
                "mob_effect_",
                request -> mobs().effect(request.id(), request.text(), request.number(), request.number()));
        gives("walk_mob_", request -> mobs().walkTo(request.id(), request.place(), request.decimal()));
        gives("move_mob_", request -> mobs().move(request.id(), request.place()));
        gives("mob_attack_", request -> mobs().attack(request.id(), request.id()));
        gives("calm_mob_", request -> mobs().calm(request.id()));
        gives("name_mob_", request -> mobs().name(request.id(), request.text()));
        gives("play_mob_", request -> mobs().play(request.id(), request.text()));
        gives("remove_mob_", request -> mobs().remove(request.id()));
    }

    private void addFluids() {
        gives("in_tank_", request -> {
            Fluids.Amount there = fluids().inTank(request.place(), request.text());
            return there == null
                    ? -1
                    : answer.applyAsInt(new Wire.Writer()
                            .text(there.fluid())
                            .number(there.amount())
                            .bytes());
        });
        gives(
                "fill_tank_",
                request -> fluids().fill(request.place(), request.text(), request.text(), request.number()));
        gives(
                "drain_tank_",
                request -> fluids().drain(request.place(), request.text(), request.text(), request.number()));
        gives(
                "offer_fluid_",
                request -> fluids().offer(request.place(), request.number(), request.text(), request.number()));
        gives(
                "request_fluid_",
                request -> fluids().request(request.place(), request.number(), request.text(), request.number()));
    }

    private Fluids fluids() {
        return world().fluids();
    }

    private Mobs mobs() {
        return world().mobs();
    }

    private Stores stores() {
        return world().stores();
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
