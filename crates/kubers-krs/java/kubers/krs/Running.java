package kubers.krs;

import com.dylibso.chicory.runtime.ByteArrayMemory;
import com.dylibso.chicory.runtime.HostFunction;
import com.dylibso.chicory.runtime.ImportValues;
import com.dylibso.chicory.runtime.Instance;
import com.dylibso.chicory.wasm.types.FunctionType;
import com.dylibso.chicory.wasm.types.MemoryLimits;
import com.dylibso.chicory.wasm.types.ValType;
import java.util.List;
import java.util.function.Consumer;

/**
 * A program that has been started, with what it remembers. After a {@link Failure} it is of no use
 * any more, for there is no telling what state it is in.
 *
 * <p>What it calls, and what is called of it, is the other half of the crate {@code kubers-mod}.
 */
final class Running {
    /** Goes up with every change that programs built before could not live with. */
    private static final int REVISION = 3;

    /** The game stands still meanwhile, but the first call may take long. */
    private static final long LIMIT = 5000;

    /** Of 64 KiB each. */
    private static final int MOST_PAGES = 4096;

    private final Consumer<String> log;
    private final Instance program;
    private World world;
    private String panic;
    private TimeLimit limit;
    /** What comes with the last answer. */
    private byte[] reply = {};
    /** What the program has answered to what it was asked last. */
    private byte[] answered;

    /** @param saved what a program of the same mod gave to be kept, or nothing */
    Running(Code code, byte[] saved, Consumer<String> log) throws Failure {
        this.log = log;
        program = guarded(Failure.Kind.CANNOT_START, () -> {
            Instance started = Instance.builder(code.module())
                    .withImportValues(imports())
                    .withMachineFactory(code.machine())
                    .withMemoryFactory(Running::memory)
                    .build();
            int revision = (int) started.export("kubers_revision").apply()[0];
            if (revision != REVISION) {
                throw new IllegalStateException("it was built for " + (revision > REVISION ? "a newer" : "an older")
                        + " kubers (" + revision + ", not " + REVISION + ")");
            }
            started.export("kubers_start").apply();
            if (saved.length > 0) {
                hand(started, saved);
                started.export("kubers_load").apply();
            }
            return started;
        });
    }

    /** Tells the program what happened, and gives whether it did anything. */
    boolean tell(World world, Event event) throws Failure {
        this.world = world;
        try {
            return guarded(Failure.Kind.ERROR, () -> {
                hand(program, event.about());
                return program.export("kubers_tell").apply(event.kind())[0] != 0;
            });
        } finally {
            this.world = null;
        }
    }

    /** Asks the program, and gives null when it has nothing against it and nothing to add. */
    Answer ask(World world, Event event) throws Failure {
        answered = new byte[0];
        return tell(world, event) ? new Answer(answered) : null;
    }

    /** What the program wants to have kept. */
    byte[] save() throws Failure {
        return guarded(Failure.Kind.ERROR, () -> {
            int length = (int) program.export("kubers_save").apply()[0];
            int at = (int) program.export("kubers_buffer").apply(length)[0];
            return program.memory().readBytes(at, length);
        });
    }

    /** Leaves bytes where the program takes them from. */
    private static void hand(Instance program, byte[] bytes) {
        int at = (int) program.export("kubers_buffer").apply(bytes.length)[0];
        program.memory().write(at, bytes);
    }

    private interface Call<T> {
        T run();
    }

    private <T> T guarded(Failure.Kind kind, Call<T> call) throws Failure {
        panic = null;
        TimeLimit limit = new TimeLimit(LIMIT);
        this.limit = limit;
        try (limit) {
            return call.run();
        } catch (RuntimeException | StackOverflowError error) {
            if (limit.passed()) {
                throw new Failure(Failure.Kind.TOO_SLOW, "it took more than " + LIMIT / 1000 + " seconds", error);
            }
            throw new Failure(kind, panic != null ? panic : String.valueOf(error.getMessage()), error);
        }
    }

    private static ByteArrayMemory memory(MemoryLimits asked) {
        return new ByteArrayMemory(
                new MemoryLimits(asked.initialPages(), Math.min(asked.maximumPages(), MOST_PAGES)));
    }

    private ImportValues imports() {
        return ImportValues.builder()
                .addFunction(
                        new Calls(
                                        this::world,
                                        this::answer,
                                        bytes -> answered = bytes,
                                        log,
                                        text -> panic = text)
                                .all()
                                .map(this::call)
                                .toArray(HostFunction[]::new))
                .addFunction(new HostFunction(
                        "kubers", "reply", FunctionType.of(List.of(ValType.I32), List.of()), (program, given) -> {
                            program.memory().write((int) given[0], reply);
                            return null;
                        }))
                .build();
    }

    private World world() {
        if (world == null) {
            throw new IllegalStateException("there is no world yet while mods start");
        }
        return world;
    }

    /** Keeps bytes for the program to fetch, and gives how many they are. */
    private int answer(byte[] bytes) {
        reply = bytes;
        return bytes.length;
    }

    private HostFunction call(Calls.Call call) {
        FunctionType type = FunctionType.of(List.of(ValType.I32, ValType.I32), List.of(ValType.I32));
        return new HostFunction("kubers", call.name(), type, (program, given) -> {
            byte[] request = program.memory().readBytes((int) given[0], (int) given[1]);
            limit.enterGame();
            try {
                return new long[] {call.does().applyAsInt(new Wire.Reader(request))};
            } finally {
                limit.leaveGame();
            }
        });
    }
}
