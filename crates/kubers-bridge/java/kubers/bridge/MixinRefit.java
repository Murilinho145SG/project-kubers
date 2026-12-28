package kubers.bridge;

import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Objects;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.Predicate;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.AnnotationNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Makes the mixins of Fabric's mods fit the game as NeoForge has changed it. Four things
 * NeoForge does all over the game can be made up for without knowing the mod: moving a method's
 * code to another of the same name that is given more, giving a method its parameters in another
 * order or with more among them, adding variables to it, and calling methods with more.
 */
public final class MixinRefit implements ClassProcessor {
    private static final String MIXIN = "Lorg/spongepowered/asm/mixin/Mixin;";
    static final String INJECT = "Lorg/spongepowered/asm/mixin/injection/Inject;";
    static final String EXTRAS = "Lcom/llamalad7/mixinextras/injector/";
    private static final String SUGAR = "Lcom/llamalad7/mixinextras/sugar/";
    private static final String OPERATION = "Lcom/llamalad7/mixinextras/injector/wrapoperation/Operation;";
    private static final String COERCE = "Lorg/spongepowered/asm/mixin/injection/Coerce;";
    private static final String CALLBACK = "Lorg/spongepowered/asm/mixin/injection/callback/CallbackInfo";

    /** How a handler goes with the method that it is for. */
    private enum Fit {
        FITS,
        REARRANGED,
        /** It wants something that is not there any more. */
        LOST
    }

    /**
     * The classes that the mixins seen so far change. Shared by all, for NeoForge makes the one
     * that sees the mixins and the one that asks for this each on its own.
     */
    private static final Set<String> TARGETS = ConcurrentHashMap.newKeySet();

    static boolean isTarget(String name) {
        return TARGETS.contains(name);
    }

    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "mixin_refit");
    }

    @Override
    public Set<ProcessorName> runsBefore() {
        return Set.of(ClassProcessorIds.MIXIN);
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        String name = context.type().getClassName();
        return !context.empty() && Agent.plan().mixins().stream().anyMatch(name::startsWith);
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        ClassNode mixin = context.node();
        ClassNode target = targetOf(mixin);
        if (target == null) {
            return ComputeFlags.NO_REWRITE;
        }
        boolean changed = false;
        for (MethodNode handler : List.copyOf(mixin.methods)) {
            if (handler.visibleAnnotations == null) {
                continue;
            }
            for (AnnotationNode injection : List.copyOf(handler.visibleAnnotations)) {
                changed |= refit(mixin, handler, injection, target);
            }
        }
        return changed ? ComputeFlags.COMPUTE_MAXS : ComputeFlags.NO_REWRITE;
    }

    /** The one class that a mixin changes. Those that change several are left as they are. */
    private static ClassNode targetOf(ClassNode mixin) {
        List<String> targets = new ArrayList<>();
        if (mixin.invisibleAnnotations != null) {
            for (AnnotationNode annotation : mixin.invisibleAnnotations) {
                if (annotation.desc.equals(MIXIN)) {
                    addTargets(targets, value(annotation, "value"));
                    addTargets(targets, value(annotation, "targets"));
                }
            }
        }
        TARGETS.addAll(targets);
        return targets.size() == 1
                ? read(Thread.currentThread().getContextClassLoader(), targets.get(0))
                : null;
    }

    private static void addTargets(List<String> targets, Object value) {
        if (value instanceof List<?> several) {
            for (Object target : several) {
                targets.add(target instanceof Type type ? type.getInternalName() : target.toString().replace('.', '/'));
            }
        }
    }

    private static ClassNode read(ClassLoader from, String name) {
        try (InputStream file = from.getResourceAsStream(name + ".class")) {
            if (file == null) {
                return null;
            }
            ClassNode type = new ClassNode();
            new ClassReader(file).accept(type, ClassReader.SKIP_FRAMES);
            return type;
        } catch (IOException error) {
            // Mixin runs into the same thing right after, and says so better.
            return null;
        }
    }

    private static boolean refit(ClassNode mixin, MethodNode handler, AnnotationNode injection, ClassNode target) {
        boolean changed = Variables.leaveOutWhenLost(injection) | demandNothing(injection) | renumber(injection, target);
        if (!(value(injection, "method") instanceof List<?> selectors)
                || selectors.size() != 1
                || !(selectors.get(0) instanceof String selector)) {
            return changed;
        }
        MethodNode method = select(target, selector);
        if (method == null) {
            return changed;
        }
        String place = Places.placeOf(injection);
        Predicate<MethodNode> fits = each -> place == null || !Places.places(each, place).isEmpty();
        Type variable = variableOf(handler);
        if (variable != null) {
            fits = fits.and(each -> Variables.mayHave(each, variable));
        }
        MethodNode moved = !fits.test(method)
                ? overloadWith(target, method, fits)
                : place == null && method.name.equals("<init>") ? constructorOfAll(target, method) : null;
        if (moved != null) {
            method = moved;
            injection.values.set(
                    injection.values.indexOf("method") + 1, new ArrayList<>(List.of(moved.name + moved.desc)));
            changed = true;
        }
        changed |= Places.followCall(injection, method);
        return switch (rearrange(mixin, handler, injection, method)) {
            case FITS -> changed;
            case REARRANGED -> true;
            case LOST -> {
                if (isCoerced(handler)) {
                    // Mixin is told to be less strict, and knows better what goes.
                    yield changed;
                }
                injection.values.set(
                        injection.values.indexOf("method") + 1, new ArrayList<>(List.of(Lambdas.gone(method.name))));
                yield true;
            }
        };
    }

    private static boolean isCoerced(MethodNode handler) {
        return handler.invisibleParameterAnnotations != null
                && Arrays.stream(handler.invisibleParameterAnnotations)
                        .filter(Objects::nonNull)
                        .flatMap(List::stream)
                        .anyMatch(each -> each.desc.equals(COERCE));
    }

    /** What a handler asks for by its type alone, if it is just one variable. */
    private static Type variableOf(MethodNode handler) {
        Type[] parameters = Type.getArgumentTypes(handler.desc);
        Type found = null;
        for (int i = 0; i < parameters.length; i++) {
            for (AnnotationNode sugar : sugarsOf(handler, i)) {
                if (sugar.desc.equals(SUGAR + "Local;") && sugar.values == null) {
                    // A reference to a variable says nothing of what is in it.
                    if (found != null || parameters[i].getDescriptor().startsWith(SUGAR)) {
                        return null;
                    }
                    found = parameters[i];
                }
            }
        }
        return found;
    }

    private static List<AnnotationNode> sugarsOf(MethodNode handler, int parameter) {
        List<AnnotationNode>[] all = handler.invisibleParameterAnnotations;
        if (all == null) {
            return List.of();
        }
        // Java leaves out the first ones when only later ones have any.
        int at = parameter - (Type.getArgumentCount(handler.desc) - all.length);
        List<AnnotationNode> own = at < 0 ? null : all[at];
        return own == null
                ? List.of()
                : own.stream().filter(each -> each.desc.startsWith(SUGAR)).toList();
    }

    /** A mod may insist on finding its place, whatever the config of its mixins says by now. */
    private static boolean demandNothing(AnnotationNode injection) {
        int at = injection.values == null ? -1 : injection.values.indexOf("require");
        if (at < 0) {
            return false;
        }
        injection.values.set(at + 1, 0);
        return true;
    }

    private static boolean renumber(AnnotationNode injection, ClassNode target) {
        if (!(value(injection, "method") instanceof List<?> selectors)) {
            return false;
        }
        long lambdas = selectors.stream()
                .filter(each -> each instanceof String one && Lambdas.isLambda(one))
                .count();
        if (lambdas != 1) {
            // With more, the mod names those of both, for it knows NeoForge.
            return false;
        }
        // The game before NeoForge changed it is still on the class path.
        ClassNode plain = read(ClassLoader.getSystemClassLoader(), target.name);
        if (plain == null) {
            return false;
        }
        List<Object> found = new ArrayList<>();
        for (Object each : selectors) {
            found.add(
                    each instanceof String one && Lambdas.isLambda(one) ? Lambdas.find(one, plain, target) : each);
        }
        injection.values.set(injection.values.indexOf("method") + 1, found);
        return !found.equals(selectors);
    }

    private static MethodNode select(ClassNode target, String selector) {
        int parameters = selector.indexOf('(');
        String name = parameters < 0 ? selector : selector.substring(0, parameters);
        for (MethodNode method : target.methods) {
            if (method.name.equals(name) && (parameters < 0 || method.desc.equals(selector.substring(parameters)))) {
                return method;
            }
        }
        return null;
    }

    /** Another method of the same name, which the first one calls and which has what it lacks. */
    private static MethodNode overloadWith(ClassNode target, MethodNode method, Predicate<MethodNode> fits) {
        for (AbstractInsnNode instruction : method.instructions) {
            if (instruction instanceof MethodInsnNode call
                    && call.owner.equals(target.name)
                    && call.name.equals(method.name)) {
                MethodNode other = select(target, call.name + call.desc);
                if (other != null && fits.test(other)) {
                    return other;
                }
            }
        }
        return null;
    }

    /**
     * The constructor that NeoForge has put behind the game's own, or null. What a mod does in
     * the game's would be passed over by all that call the new one.
     */
    private static MethodNode constructorOfAll(ClassNode target, MethodNode constructor) {
        MethodNode other = overloadWith(target, constructor, each -> true);
        ClassNode plain = other == null ? null : read(ClassLoader.getSystemClassLoader(), target.name);
        return plain != null
                        && select(plain, constructor.name + constructor.desc) != null
                        && select(plain, other.name + other.desc) == null
                ? other
                : null;
    }

    /**
     * Mixin gives a handler what the method was given, and wants it to take just that. One that
     * takes it in another order gets another handler in front, which passes on what it wants.
     */
    private static Fit rearrange(
            ClassNode mixin, MethodNode handler, AnnotationNode injection, MethodNode method) {
        List<Type> wanted = List.of(Type.getArgumentTypes(handler.desc));
        int sugar = 0;
        while (sugar < wanted.size() && sugarsOf(handler, sugar).isEmpty()) {
            sugar++;
        }
        List<Type> given = List.of(Type.getArgumentTypes(method.desc));
        List<Type> parameters = new ArrayList<>();
        int[] order = new int[wanted.size()];
        if (injection.desc.equals(INJECT)) {
            int callback = 0;
            while (callback < sugar && !wanted.get(callback).getDescriptor().startsWith(CALLBACK)) {
                callback++;
            }
            if (callback == sugar) {
                return Fit.FITS;
            }
            // Asking for none of what the method was given is fine as well.
            List<Type> before = callback == 0 ? List.of() : given;
            List<Type> variables = wanted.subList(callback + 1, sugar);
            AbstractInsnNode point = variables.isEmpty() ? null : Places.pointOf(injection, method);
            List<Type> there = point == null ? null : Variables.at(method, point);
            List<Type> around = there == null ? null : Variables.around(variables, there);
            if (!pass(wanted, 0, callback, before, parameters, order)
                    || !pass(wanted, callback, callback + 1, wanted.subList(callback, callback + 1), parameters, order)
                    || !pass(wanted, callback + 1, sugar, around == null ? variables : around, parameters, order)) {
                return Fit.LOST;
            }
        } else if (injection.desc.startsWith(EXTRAS)) {
            int start = wanted.indexOf(Type.getType(OPERATION)) + 1;
            if (start == 0) {
                if (!injection.desc.equals(EXTRAS + "ModifyExpressionValue;")
                        && !injection.desc.equals(EXTRAS + "ModifyReturnValue;")) {
                    return Fit.FITS;
                }
                // What is to be changed comes first.
                start = 1;
            }
            List<Type> asked = wanted.subList(start, sugar);
            boolean fits = given.size() >= asked.size()
                    && given.subList(0, asked.size()).equals(asked);
            if (!pass(wanted, 0, start, wanted.subList(0, start), parameters, order)
                    || !pass(wanted, start, sugar, fits ? asked : given, parameters, order)) {
                return Fit.LOST;
            }
        } else {
            return Fit.FITS;
        }
        pass(wanted, sugar, wanted.size(), wanted.subList(sugar, wanted.size()), parameters, order);
        if (parameters.equals(wanted)) {
            return Fit.FITS;
        }
        MethodNode front = new MethodNode(
                handler.access,
                handler.name,
                Type.getMethodDescriptor(Type.getReturnType(handler.desc), parameters.toArray(Type[]::new)),
                null,
                handler.exceptions.toArray(String[]::new));
        front.visibleAnnotations = handler.visibleAnnotations;
        front.invisibleAnnotations = handler.invisibleAnnotations;
        // Some parameters stand for a variable of the method, which an annotation says.
        front.visibleParameterAnnotations = move(handler.visibleParameterAnnotations, order, parameters.size());
        front.invisibleParameterAnnotations = move(handler.invisibleParameterAnnotations, order, parameters.size());
        handler.visibleParameterAnnotations = null;
        handler.invisibleParameterAnnotations = null;
        handler.visibleAnnotations = null;
        handler.invisibleAnnotations = null;
        handler.name += "$kubers";

        boolean isStatic = (handler.access & Opcodes.ACC_STATIC) != 0;
        int[] slots = new int[parameters.size()];
        int slot = isStatic ? 0 : 1;
        for (int i = 0; i < slots.length; i++) {
            slots[i] = slot;
            slot += parameters.get(i).getSize();
        }
        if (!isStatic) {
            front.visitVarInsn(Opcodes.ALOAD, 0);
        }
        for (int i = 0; i < wanted.size(); i++) {
            front.visitVarInsn(wanted.get(i).getOpcode(Opcodes.ILOAD), slots[order[i]]);
        }
        boolean isInterface = (mixin.access & Opcodes.ACC_INTERFACE) != 0;
        int call = isStatic ? Opcodes.INVOKESTATIC : Opcodes.INVOKESPECIAL;
        front.visitMethodInsn(call, mixin.name, handler.name, handler.desc, isInterface);
        front.visitInsn(Type.getReturnType(handler.desc).getOpcode(Opcodes.IRETURN));
        mixin.methods.add(front);
        return Fit.REARRANGED;
    }

    /**
     * Adds some of the parameters that the handler in front gets, and notes where among them each
     * wanted one is, the first of a type being the first. Tells whether all are there.
     */
    private static boolean pass(
            List<Type> wanted, int from, int to, List<Type> given, List<Type> parameters, int[] order) {
        List<Type> left = new ArrayList<>(given);
        for (int i = from; i < to; i++) {
            int at = left.indexOf(wanted.get(i));
            if (at < 0) {
                return false;
            }
            left.set(at, null);
            order[i] = parameters.size() + at;
        }
        parameters.addAll(given);
        return true;
    }

    private static List<AnnotationNode>[] move(List<AnnotationNode>[] annotations, int[] order, int size) {
        if (annotations == null) {
            return null;
        }
        List<AnnotationNode>[] moved = Arrays.copyOf(annotations, size);
        Arrays.fill(moved, null);
        // Java leaves out the first ones when only later ones have any.
        int skipped = order.length - annotations.length;
        for (int i = 0; i < annotations.length; i++) {
            moved[order[skipped + i]] = annotations[i];
        }
        return moved;
    }

    static Object value(AnnotationNode annotation, String name) {
        int at = annotation.values == null ? -1 : annotation.values.indexOf(name);
        return at < 0 ? null : annotation.values.get(at + 1);
    }
}
