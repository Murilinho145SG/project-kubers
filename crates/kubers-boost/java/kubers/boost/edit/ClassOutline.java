package kubers.boost.edit;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Predicate;
import java.util.stream.Stream;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

/** A class's methods, what they call and which fields they read, to tell whether it is what an edit was made for. */
final class ClassOutline extends ClassVisitor {
    private final Map<String, List<String>> calls = new HashMap<>();
    private final Map<String, List<String>> reads = new HashMap<>();
    private final Map<String, Integer> flags = new HashMap<>();

    private ClassOutline() {
        super(Opcodes.ASM9);
    }

    static ClassOutline of(ClassReader reader) {
        ClassOutline outline = new ClassOutline();
        reader.accept(outline, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        return outline;
    }

    /** Reads a class without loading it, which could be too early for the game. */
    static ClassOutline read(ClassLoader loader, String name) {
        try (InputStream bytes = loader.getResourceAsStream(name + ".class")) {
            return bytes == null ? new ClassOutline() : of(new ClassReader(bytes));
        } catch (IOException error) {
            throw new UncheckedIOException(error);
        }
    }

    Stream<String> methods(Predicate<String> wanted) {
        return calls.keySet().stream().filter(wanted);
    }

    boolean has(String method) {
        return calls.containsKey(method);
    }

    boolean isStatic(String method) {
        return (flags.get(method) & Opcodes.ACC_STATIC) != 0;
    }

    /** Whether the method makes the call, and only once: more would be code no edit was made for. */
    boolean callsOnce(String method, String owner, String name) {
        return countCalls(method, owner, name) == 1;
    }

    /** Whether the method looks at a field of an object, and only in one place. */
    boolean readsOnce(String method, String owner, String field) {
        return Collections.frequency(reads.getOrDefault(method, List.of()), owner + "." + field) == 1;
    }

    long countCalls(String method, String owner, String name) {
        String wanted = owner + "." + name;
        return calls.getOrDefault(method, List.of()).stream()
                .filter(wanted::equals)
                .count();
    }

    /** The calls written after one and before another, both of which the method has to make. */
    List<String> callsBetween(String method, String first, String last) {
        List<String> made = calls.get(method);
        return made.subList(made.indexOf(first) + 1, Math.max(made.indexOf(first) + 1, made.indexOf(last)));
    }

    @Override
    public MethodVisitor visitMethod(
            int access, String name, String descriptor, String signature, String[] exceptions) {
        // Methods of the same name count as one: an edit would reach them all.
        List<String> made = calls.computeIfAbsent(name, method -> new ArrayList<>());
        List<String> read = reads.computeIfAbsent(name, method -> new ArrayList<>());
        flags.merge(name, access, (a, b) -> a | b);
        return new MethodVisitor(Opcodes.ASM9) {
            @Override
            public void visitMethodInsn(
                    int opcode, String owner, String called, String descriptor, boolean isInterface) {
                made.add(owner + "." + called);
            }

            @Override
            public void visitFieldInsn(int opcode, String owner, String field, String descriptor) {
                if (opcode == Opcodes.GETFIELD) {
                    read.add(owner + "." + field);
                }
            }
        };
    }
}
