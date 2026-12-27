package kubers.krs;

import com.dylibso.chicory.compiler.MachineFactoryCompiler;
import com.dylibso.chicory.runtime.ByteArrayMemory;
import com.dylibso.chicory.runtime.HostFunction;
import com.dylibso.chicory.runtime.ImportValues;
import com.dylibso.chicory.runtime.Instance;
import com.dylibso.chicory.runtime.Machine;
import com.dylibso.chicory.runtime.WasmFunctionHandle;
import com.dylibso.chicory.wasm.Parser;
import com.dylibso.chicory.wasm.WasmModule;
import com.dylibso.chicory.wasm.types.FunctionType;
import com.dylibso.chicory.wasm.types.MemoryLimits;
import com.dylibso.chicory.wasm.types.ValType;
import java.nio.charset.StandardCharsets;
import java.util.Collections;
import java.util.List;
import java.util.function.Consumer;
import java.util.function.Function;

/**
 * A mod's program, with what it remembers. One that has an error is stopped, for there is no telling
 * what state it is in, and starts afresh the next time it is needed.
 *
 * <p>What it calls, and what is called of it, is the other half of the crate {@code kubers-mod}.
 */
public final class Program {
    /** Goes up with every change that programs built before could not live with. */
    private static final int REVISION = 1;

    /** The game stands still meanwhile, but the first call may take long. */
    private static final long LIMIT = 5000;

    /** Of 64 KiB each. */
    private static final int MOST_PAGES = 4096;

    private final byte[] code;
    private final Consumer<String> log;
    private WasmModule module;
    private Function<Instance, Machine> compiled;
    private Instance running;
    private World world;
    private String panic;

    /** @param log takes what the program has to say to those who look into it */
    public Program(byte[] code, Consumer<String> log) {
        this.code = code;
        this.log = log;
    }

    /** Starts the program, unless it runs already. */
    public synchronized void start() throws Failure {
        if (running != null) {
            return;
        }
        guarded(Failure.Kind.CANNOT_START, () -> {
            if (module == null) {
                module = Parser.parse(code);
                compiled = MachineFactoryCompiler.compile(module);
            }
            running = Instance.builder(module)
                    .withImportValues(imports())
                    .withMachineFactory(compiled)
                    .withMemoryFactory(Program::memory)
                    .build();
            int revision = (int) running.export("kubers_revision").apply()[0];
            if (revision != REVISION) {
                throw new IllegalStateException("it was built for " + (revision > REVISION ? "a newer" : "an older")
                        + " kubers (" + revision + ", not " + REVISION + ")");
            }
            return running.export("kubers_start").apply();
        });
    }

    /**
     * Tells the program that a player used one of its blocks.
     *
     * @return whether that did anything
     */
    public synchronized boolean useBlock(World world, int x, int y, int z) throws Failure {
        start();
        this.world = world;
        try {
            long[] result = guarded(
                    Failure.Kind.ERROR, () -> running.export("kubers_use_block").apply(x, y, z));
            return result[0] != 0;
        } finally {
            this.world = null;
        }
    }

    private interface Call {
        long[] run();
    }

    private long[] guarded(Failure.Kind kind, Call call) throws Failure {
        panic = null;
        TimeLimit limit = new TimeLimit(LIMIT);
        try (limit) {
            return call.run();
        } catch (RuntimeException | StackOverflowError error) {
            running = null;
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
                        function("log", 2, false, (program, given) -> {
                            log.accept(text(program, given[0], given[1]));
                            return null;
                        }),
                        function("panicked", 2, false, (program, given) -> {
                            panic = text(program, given[0], given[1]);
                            return null;
                        }),
                        function("say", 2, false, (program, given) -> {
                            world().say(text(program, given[0], given[1]));
                            return null;
                        }),
                        function("block_at", 5, true, (program, given) -> {
                            String block = world().blockAt((int) given[0], (int) given[1], (int) given[2]);
                            return new long[] {block == null ? -1 : write(program, block, given[3], given[4])};
                        }),
                        function("set_block", 5, true, (program, given) -> new long[] {
                            world().setBlock(
                                            (int) given[0],
                                            (int) given[1],
                                            (int) given[2],
                                            text(program, given[3], given[4]))
                        }))
                .build();
    }

    private World world() {
        if (world == null) {
            throw new IllegalStateException("there is no world yet while mods start");
        }
        return world;
    }

    /** Writes as much of a text as there is room for, and gives the length of all of it. */
    private static int write(Instance program, String text, long at, long room) {
        byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
        program.memory().write((int) at, bytes, 0, Math.min(bytes.length, (int) room));
        return bytes.length;
    }

    private static String text(Instance program, long at, long length) {
        return program.memory().readString((int) at, (int) length);
    }

    private static HostFunction function(String name, int takes, boolean gives, WasmFunctionHandle does) {
        List<ValType> result = gives ? List.of(ValType.I32) : List.of();
        return new HostFunction(
                "kubers", name, FunctionType.of(Collections.nCopies(takes, ValType.I32), result), does);
    }
}
