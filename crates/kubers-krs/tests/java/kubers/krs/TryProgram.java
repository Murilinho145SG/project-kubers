package kubers.krs;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

/** Uses the blocks of the trial mod, printing what comes of it. */
public final class TryProgram {
    private static final World WORLD = new World() {
        @Override
        public String blockAt(int x, int y, int z) {
            // Longer than programs have room for at first.
            return x < 0 ? null : "a:" + "long".repeat(x);
        }

        @Override
        public int setBlock(int x, int y, int z, String block) {
            System.out.println("set " + block);
            return block.equals("minecraft:stone") ? DONE : UNKNOWN_BLOCK;
        }

        @Override
        public void say(String text) {
            System.out.println("said " + text);
        }
    };

    private static void use(Program program, int x, int y) {
        try {
            System.out.println(program.useBlock(WORLD, x, y, 0));
        } catch (Failure failure) {
            System.out.println(failure.kind() + ": " + failure.getMessage());
        }
    }

    public static void main(String[] arguments) throws Exception {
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
        use(program, 0, 3);
        System.out.println("interrupted: " + Thread.interrupted());
        use(program, 1, 0);

        System.out.println("saved " + new String(program.save(), StandardCharsets.UTF_8));
        use(program, 1, 0);
        use(program, 0, 2);
        System.out.println("to save: " + program.save());
        use(program, 1, 0);
        program.replace(code);
        use(program, 1, 0);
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
