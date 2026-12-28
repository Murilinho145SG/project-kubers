package kubers.bridge;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;
import org.objectweb.asm.Handle;
import org.objectweb.asm.Label;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Finds the lambdas of the game again, which Java numbers in the order of the code. One that
 * NeoForge adds gives all after it another number, and mixins name them by it.
 */
final class Lambdas {
    private static final String PREFIX = "lambda$";
    /** No method is called like this, so a mixin for it does nothing. */
    private static final String GONE = "$gone";

    private Lambdas() {}

    static boolean isLambda(String selector) {
        return selector.startsWith(PREFIX);
    }

    /** What to call a method so that an injection into it is left out. */
    static String gone(String name) {
        return name + GONE;
    }

    /** What the lambda that a mixin asks for is called now. */
    static String find(String selector, ClassNode plain, ClassNode changed) {
        int parameters = selector.indexOf('(');
        String name = parameters < 0 ? selector : selector.substring(0, parameters);
        for (MethodNode lambda : plain.methods) {
            if (lambda.name.equals(name) && (parameters < 0 || lambda.desc.equals(selector.substring(parameters)))) {
                MethodNode same = counterpart(lambda, plain, changed, Lambdas::code);
                if (same == null) {
                    // Its code was changed too, but others like it can still tell which it is.
                    same = counterpart(lambda, plain, changed, each -> "");
                }
                if (same == null) {
                    // It may be given something else as well.
                    same = onlyOne(lambda, plain, changed);
                }
                // Another would do something else than the mod wants.
                return same == null ? gone(name) : same.name + same.desc;
            }
        }
        return selector;
    }

    /** The one at the same place among those that are alike, if there are as many as before. */
    private static MethodNode counterpart(
            MethodNode lambda, ClassNode plain, ClassNode changed, Function<MethodNode, String> look) {
        List<MethodNode> before = alike(lambda, plain, look);
        List<MethodNode> now = alike(lambda, changed, look);
        return before.size() == now.size() ? now.get(before.indexOf(lambda)) : null;
    }

    /** The lambda that is alone in its method, before and now. */
    private static MethodNode onlyOne(MethodNode lambda, ClassNode plain, ClassNode changed) {
        return family(lambda, plain).size() == 1 && family(lambda, changed).size() == 1
                ? family(lambda, changed).get(0)
                : null;
    }

    private static List<MethodNode> family(MethodNode lambda, ClassNode type) {
        String family = family(lambda.name);
        return type.methods.stream()
                .filter(each -> family(each.name).equals(family))
                .toList();
    }

    private static List<MethodNode> alike(MethodNode lambda, ClassNode type, Function<MethodNode, String> look) {
        String family = family(lambda.name);
        String code = look.apply(lambda);
        List<MethodNode> alike = new ArrayList<>();
        for (MethodNode each : type.methods) {
            if (each.desc.equals(lambda.desc)
                    && family(each.name).equals(family)
                    && look.apply(each).equals(code)) {
                alike.add(each);
            }
        }
        return alike;
    }

    /** The name without the number. */
    private static String family(String name) {
        return isLambda(name) ? name.substring(0, name.lastIndexOf('$')) : "";
    }

    /** What a method does, whatever the lambdas in it are called. */
    private static String code(MethodNode method) {
        StringBuilder code = new StringBuilder();
        List<Label> labels = new ArrayList<>();
        method.accept(new MethodVisitor(Opcodes.ASM9) {
            private void add(Object... parts) {
                for (Object part : parts) {
                    code.append(part).append(' ');
                }
                code.append('\n');
            }

            private int number(Label label) {
                if (!labels.contains(label)) {
                    labels.add(label);
                }
                return labels.indexOf(label);
            }

            private Object plain(Object value) {
                return value instanceof Handle handle && isLambda(handle.getName())
                        ? family(handle.getName()) + handle.getDesc()
                        : value;
            }

            @Override
            public void visitInsn(int opcode) {
                add(opcode);
            }

            @Override
            public void visitIntInsn(int opcode, int operand) {
                add(opcode, operand);
            }

            @Override
            public void visitVarInsn(int opcode, int variable) {
                add(opcode, variable);
            }

            @Override
            public void visitTypeInsn(int opcode, String type) {
                add(opcode, type);
            }

            @Override
            public void visitFieldInsn(int opcode, String owner, String name, String desc) {
                add(opcode, owner, name, desc);
            }

            @Override
            public void visitMethodInsn(int opcode, String owner, String name, String desc, boolean isInterface) {
                add(opcode, owner, isLambda(name) ? family(name) : name, desc);
            }

            @Override
            public void visitInvokeDynamicInsn(String name, String desc, Handle bootstrap, Object... arguments) {
                add(name, desc, bootstrap);
                for (Object argument : arguments) {
                    add(plain(argument));
                }
            }

            @Override
            public void visitJumpInsn(int opcode, Label label) {
                add(opcode, number(label));
            }

            @Override
            public void visitLdcInsn(Object value) {
                add(value.getClass(), value);
            }

            @Override
            public void visitIincInsn(int variable, int by) {
                add("iinc", variable, by);
            }

            @Override
            public void visitTableSwitchInsn(int from, int to, Label otherwise, Label... all) {
                add("table", from, to, number(otherwise));
                for (Label label : all) {
                    add(number(label));
                }
            }

            @Override
            public void visitLookupSwitchInsn(Label otherwise, int[] keys, Label[] all) {
                add("lookup", number(otherwise));
                for (int i = 0; i < keys.length; i++) {
                    add(keys[i], number(all[i]));
                }
            }
        });
        return code.toString();
    }
}
