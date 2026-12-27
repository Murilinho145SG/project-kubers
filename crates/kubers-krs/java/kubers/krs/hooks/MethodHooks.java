package kubers.krs.hooks;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import org.objectweb.asm.Label;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Puts hooks into methods. What a method did goes to another one beside it, and the method itself
 * asks {@code Hooks} before and after calling that.
 */
final class MethodHooks {
    private static final String HOOKS = "kubers/krs/game/Hooks";
    private static final Type OBJECT = Type.getType(Object.class);

    private MethodHooks() {}

    /**
     * Gives whether anything has changed.
     *
     * @param lost takes what is to be said of hooks that have no place
     */
    static boolean edit(ClassNode type, List<Agent.Hook> hooks, Consumer<String> lost) {
        Map<MethodNode, List<Agent.Hook>> byMethod = new LinkedHashMap<>();
        for (Agent.Hook hook : hooks) {
            List<MethodNode> found = type.methods.stream()
                    .filter(method -> isMeant(method, hook))
                    .toList();
            if (found.size() == 1) {
                byMethod.computeIfAbsent(found.getFirst(), method -> new ArrayList<>())
                        .add(hook);
            } else {
                String why = found.isEmpty() ? "has no such method" : "has several; takes = [...] tells which";
                lost.accept("The hook " + hook.name() + " has no place: " + hook.type() + "." + hook.method() + " " + why);
            }
        }
        byMethod.forEach((method, all) -> wrap(type, method, all));
        return !byMethod.isEmpty();
    }

    private static boolean isMeant(MethodNode method, Agent.Hook hook) {
        int none = Opcodes.ACC_ABSTRACT | Opcodes.ACC_NATIVE | Opcodes.ACC_BRIDGE;
        return method.name.equals(hook.method())
                && (method.access & none) == 0
                && (hook.takes() == null || hook.takes().equals(takes(method)));
    }

    private static List<String> takes(MethodNode method) {
        return Stream.of(Type.getArgumentTypes(method.desc))
                .map(type -> type.getClassName().replaceAll(".*[.$]", ""))
                .toList();
    }

    private static String names(List<Agent.Hook> hooks, boolean isAtEnd) {
        return hooks.stream()
                .filter(hook -> hook.isAtEnd() == isAtEnd)
                .map(Agent.Hook::name)
                .collect(Collectors.joining(","));
    }

    private static void wrap(ClassNode type, MethodNode method, List<Agent.Hook> hooks) {
        boolean isStatic = (method.access & Opcodes.ACC_STATIC) != 0;
        MethodNode asking = new MethodNode(
                method.access & ~Opcodes.ACC_SYNCHRONIZED,
                method.name,
                method.desc,
                method.signature,
                method.exceptions.toArray(String[]::new));
        // What tells others about it stays with the name.
        asking.visibleAnnotations = method.visibleAnnotations;
        asking.invisibleAnnotations = method.invisibleAnnotations;
        method.visibleAnnotations = null;
        method.invisibleAnnotations = null;
        method.name = "kubers$" + method.name;
        method.access = method.access
                        & ~(Opcodes.ACC_PUBLIC | Opcodes.ACC_PROTECTED | Opcodes.ACC_FINAL)
                | Opcodes.ACC_PRIVATE
                | Opcodes.ACC_SYNTHETIC;
        new Body(type, method, asking, isStatic).write(names(hooks, false), names(hooks, true));
        type.methods.add(asking);
    }

    /**
     * Writes a method that asks.
     *
     * @param original what does what the method did
     */
    private record Body(ClassNode type, MethodNode original, MethodNode to, boolean isStatic) {
        private Type[] takes() {
            return Type.getArgumentTypes(original.desc);
        }

        private Type gives() {
            return Type.getReturnType(original.desc);
        }

        /** Where the values are kept, after what the method takes. */
        private int values() {
            int size = isStatic ? 0 : 1;
            for (Type each : takes()) {
                size += each.getSize();
            }
            return size;
        }

        void write(String starts, String ends) {
            Label asks = new Label();
            to.visitMethodInsn(Opcodes.INVOKESTATIC, HOOKS, "listen", "()Z", false);
            to.visitJumpInsn(Opcodes.IFNE, asks);
            self();
            eachTaken((index, taken, at) -> to.visitVarInsn(taken.getOpcode(Opcodes.ILOAD), at));
            call();
            to.visitInsn(gives().getOpcode(Opcodes.IRETURN));

            to.visitLabel(asks);
            frame(false);
            int many = takes().length;
            number(many + 1);
            to.visitTypeInsn(Opcodes.ANEWARRAY, OBJECT.getInternalName());
            eachTaken((index, taken, at) -> {
                to.visitInsn(Opcodes.DUP);
                number(index);
                to.visitVarInsn(taken.getOpcode(Opcodes.ILOAD), at);
                box(taken);
                to.visitInsn(Opcodes.AASTORE);
            });
            to.visitVarInsn(Opcodes.ASTORE, values());
            if (!starts.isEmpty()) {
                Label goesOn = new Label();
                ask("start", starts, "Z");
                to.visitJumpInsn(Opcodes.IFEQ, goesOn);
                give();
                to.visitLabel(goesOn);
                frame(true);
            }

            self();
            eachTaken((index, taken, at) -> {
                value(index);
                unbox(taken);
            });
            call();
            if (gives() != Type.VOID_TYPE) {
                box(gives());
                to.visitVarInsn(Opcodes.ALOAD, values());
                to.visitInsn(Opcodes.SWAP);
                number(many);
                to.visitInsn(Opcodes.SWAP);
                to.visitInsn(Opcodes.AASTORE);
            }
            if (!ends.isEmpty()) {
                ask("end", ends, "V");
            }
            give();
        }

        private interface Taken {
            void does(int index, Type type, int at);
        }

        private void eachTaken(Taken does) {
            int at = isStatic ? 0 : 1;
            Type[] takes = takes();
            for (int index = 0; index < takes.length; index++) {
                does.does(index, takes[index], at);
                at += takes[index].getSize();
            }
        }

        private void self() {
            if (!isStatic) {
                to.visitVarInsn(Opcodes.ALOAD, 0);
            }
        }

        private void call() {
            to.visitMethodInsn(
                    isStatic ? Opcodes.INVOKESTATIC : Opcodes.INVOKESPECIAL,
                    type.name,
                    original.name,
                    original.desc,
                    (type.access & Opcodes.ACC_INTERFACE) != 0);
        }

        private void ask(String when, String hooks, String answer) {
            to.visitLdcInsn(hooks);
            if (isStatic) {
                to.visitInsn(Opcodes.ACONST_NULL);
            } else {
                to.visitVarInsn(Opcodes.ALOAD, 0);
            }
            Type[] takes = takes();
            number(takes.length + 1);
            to.visitTypeInsn(Opcodes.ANEWARRAY, "java/lang/Class");
            for (int index = 0; index <= takes.length; index++) {
                to.visitInsn(Opcodes.DUP);
                number(index);
                type(index < takes.length ? takes[index] : gives());
                to.visitInsn(Opcodes.AASTORE);
            }
            to.visitVarInsn(Opcodes.ALOAD, values());
            String desc = "(Ljava/lang/String;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)" + answer;
            to.visitMethodInsn(Opcodes.INVOKESTATIC, HOOKS, when, desc, false);
        }

        /** Ends the method with what is last among the values. */
        private void give() {
            if (gives() != Type.VOID_TYPE) {
                value(takes().length);
                unbox(gives());
            }
            to.visitInsn(gives().getOpcode(Opcodes.IRETURN));
        }

        private void value(int index) {
            to.visitVarInsn(Opcodes.ALOAD, values());
            number(index);
            to.visitInsn(Opcodes.AALOAD);
        }

        private void number(int number) {
            to.visitIntInsn(Opcodes.SIPUSH, number);
        }

        private void type(Type of) {
            if (isPrimitive(of)) {
                to.visitFieldInsn(Opcodes.GETSTATIC, boxed(of), "TYPE", "Ljava/lang/Class;");
            } else {
                to.visitLdcInsn(of);
            }
        }

        private void box(Type of) {
            if (isPrimitive(of)) {
                String box = boxed(of);
                String desc = "(" + of.getDescriptor() + ")L" + box + ";";
                to.visitMethodInsn(Opcodes.INVOKESTATIC, box, "valueOf", desc, false);
            }
        }

        private void unbox(Type of) {
            if (isPrimitive(of)) {
                to.visitTypeInsn(Opcodes.CHECKCAST, boxed(of));
                String name = of.getClassName() + "Value";
                to.visitMethodInsn(Opcodes.INVOKEVIRTUAL, boxed(of), name, "()" + of.getDescriptor(), false);
            } else {
                to.visitTypeInsn(Opcodes.CHECKCAST, of.getInternalName());
            }
        }

        private static boolean isPrimitive(Type type) {
            return type.getSort() < Type.ARRAY;
        }

        private static String boxed(Type type) {
            return "java/lang/"
                    + switch (type.getSort()) {
                        case Type.VOID -> "Void";
                        case Type.BOOLEAN -> "Boolean";
                        case Type.CHAR -> "Character";
                        case Type.BYTE -> "Byte";
                        case Type.SHORT -> "Short";
                        case Type.INT -> "Integer";
                        case Type.FLOAT -> "Float";
                        case Type.LONG -> "Long";
                        default -> "Double";
                    };
        }

        /** What there is where a jump goes to, which Java wants to have written down. */
        private void frame(boolean hasValues) {
            List<Object> there = new ArrayList<>();
            if (!isStatic) {
                there.add(type.name);
            }
            for (Type each : takes()) {
                there.add(
                        switch (each.getSort()) {
                            case Type.BOOLEAN, Type.CHAR, Type.BYTE, Type.SHORT, Type.INT -> Opcodes.INTEGER;
                            case Type.FLOAT -> Opcodes.FLOAT;
                            case Type.LONG -> Opcodes.LONG;
                            case Type.DOUBLE -> Opcodes.DOUBLE;
                            default -> each.getInternalName();
                        });
            }
            if (hasValues) {
                there.add("[Ljava/lang/Object;");
            }
            to.visitFrame(Opcodes.F_FULL, there.size(), there.toArray(), 0, new Object[0]);
        }
    }
}
