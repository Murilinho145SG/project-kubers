package kubers.krs.hooks;

import java.io.IOException;
import java.io.InputStream;
import java.util.List;
import java.util.function.Consumer;
import kubers.krs.game.Hooks;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.tree.ClassNode;

/** Puts hooks into a class, and has Java check and run what comes of it. */
public final class TryHooks {
    /** What the hooks go in. */
    public static class Sample implements Runnable {
        private static double sum(int one, long two, float three, boolean isNegative) {
            // Enough of a method for it to have frames of its own.
            double sum = one + two + three;
            return isNegative ? -sum : sum;
        }

        protected synchronized String greet(String[] names, int which) {
            return "hello " + names[which];
        }

        void quiet() {
            System.out.println("quiet");
        }

        void quiet(int times) {
            System.out.println("quiet " + times);
        }

        @Override
        public void run() {
            System.out.println(sum(1, 2, 3.5F, true));
            System.out.println(greet(new String[] {"Zoë"}, 0));
            quiet(3);
            quiet();
        }
    }

    private static final class Loader extends ClassLoader {
        private final byte[] sample;

        Loader(byte[] sample) {
            super(TryHooks.class.getClassLoader());
            this.sample = sample;
        }

        @Override
        protected Class<?> loadClass(String name, boolean links) throws ClassNotFoundException {
            return name.equals(Sample.class.getName())
                    ? defineClass(name, sample, 0, sample.length)
                    : super.loadClass(name, links);
        }
    }

    private static Agent.Hook hook(String name, String method, String at, String takes) {
        return Agent.Hook.read(String.join("\t", name, Sample.class.getName(), method, at, takes));
    }

    private static byte[] edited(Consumer<String> lost) throws IOException {
        ClassNode type = new ClassNode();
        try (InputStream bytes = TryHooks.class.getResourceAsStream("TryHooks$Sample.class")) {
            new ClassReader(bytes).accept(type, 0);
        }
        List<Agent.Hook> hooks = List.of(
                hook("a:one", "sum", "start", "?"),
                hook("b:two", "sum", "start", "int,long,float,boolean"),
                hook("a:after", "sum", "end", "?"),
                hook("a:stops", "greet", "start", "String[],int"),
                hook("a:end", "quiet", "end", "int"),
                hook("a:which", "quiet", "start", "?"),
                hook("a:gone", "loud", "start", "?"));
        MethodHooks.edit(type, hooks, lost);
        ClassWriter writer = new ClassWriter(ClassWriter.COMPUTE_MAXS);
        type.accept(writer);
        return writer.toByteArray();
    }

    public static void main(String[] arguments) throws Exception {
        Loader loader = new Loader(edited(System.out::println));
        Runnable sample = (Runnable) loader.loadClass(Sample.class.getName())
                .getDeclaredConstructor()
                .newInstance();
        sample.run();
        Hooks.isOn = true;
        sample.run();
    }
}
