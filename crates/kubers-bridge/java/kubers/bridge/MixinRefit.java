package kubers.bridge;

import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.AnnotationNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Makes the mixins of Fabric's mods fit the game as NeoForge has changed it. Two things NeoForge
 * does all over the game can be made up for without knowing the mod: moving a method's code to
 * another of the same name that is given more, and giving a method its parameters in another
 * order or with more among them.
 */
public final class MixinRefit implements ClassProcessor {
    private static final String MIXIN = "Lorg/spongepowered/asm/mixin/Mixin;";
    private static final String INJECT = "Lorg/spongepowered/asm/mixin/injection/Inject;";
    private static final String CALLBACK = "Lorg/spongepowered/asm/mixin/injection/callback/CallbackInfo";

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
        return targets.size() == 1 ? read(targets.get(0)) : null;
    }

    private static void addTargets(List<String> targets, Object value) {
        if (value instanceof List<?> several) {
            for (Object target : several) {
                targets.add(target instanceof Type type ? type.getInternalName() : target.toString().replace('.', '/'));
            }
        }
    }

    private static ClassNode read(String name) {
        ClassLoader game = Thread.currentThread().getContextClassLoader();
        try (InputStream file = game.getResourceAsStream(name + ".class")) {
            if (file == null) {
                return null;
            }
            ClassNode type = new ClassNode();
            new ClassReader(file).accept(type, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
            return type;
        } catch (IOException error) {
            // Mixin runs into the same thing right after, and says so better.
            return null;
        }
    }

    private static boolean refit(ClassNode mixin, MethodNode handler, AnnotationNode injection, ClassNode target) {
        if (!(value(injection, "method") instanceof List<?> selectors)
                || selectors.size() != 1
                || !(selectors.get(0) instanceof String selector)) {
            return false;
        }
        MethodNode method = select(target, selector);
        if (method == null) {
            return false;
        }
        boolean changed = false;
        String place = placeOf(injection);
        if (place != null && !contains(method, place)) {
            MethodNode moved = overloadWith(target, method, place);
            if (moved != null) {
                method = moved;
                injection.values.set(
                        injection.values.indexOf("method") + 1, new ArrayList<>(List.of(moved.name + moved.desc)));
                changed = true;
            }
        }
        if (injection.desc.equals(INJECT)) {
            changed |= rearrange(mixin, handler, method);
        }
        return changed;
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

    /** What the injection holds on to: a call or a field, the way Mixin writes them. */
    private static String placeOf(AnnotationNode injection) {
        Object at = value(injection, "at");
        if (at instanceof List<?> several && several.size() == 1) {
            at = several.get(0);
        }
        return at instanceof AnnotationNode one && value(one, "target") instanceof String place ? place : null;
    }

    private static boolean contains(MethodNode method, String place) {
        for (AbstractInsnNode instruction : method.instructions) {
            String found =
                    switch (instruction) {
                        case MethodInsnNode call -> "L" + call.owner + ";" + call.name + call.desc;
                        case FieldInsnNode field -> "L" + field.owner + ";" + field.name + ":" + field.desc;
                        default -> null;
                    };
            if (place.equals(found)) {
                return true;
            }
        }
        return false;
    }

    /** Another method of the same name, which the first one calls and which has what it lacks. */
    private static MethodNode overloadWith(ClassNode target, MethodNode method, String place) {
        for (AbstractInsnNode instruction : method.instructions) {
            if (instruction instanceof MethodInsnNode call
                    && call.owner.equals(target.name)
                    && call.name.equals(method.name)) {
                MethodNode other = select(target, call.name + call.desc);
                if (other != null && contains(other, place)) {
                    return other;
                }
            }
        }
        return null;
    }

    /**
     * Mixin gives a handler what the method was given, and wants it to take just that. One that
     * takes it in another order gets another handler in front, which passes on what it wants.
     */
    private static boolean rearrange(ClassNode mixin, MethodNode handler, MethodNode method) {
        List<Type> wanted = List.of(Type.getArgumentTypes(handler.desc));
        int callback = 0;
        while (callback < wanted.size() && !wanted.get(callback).getDescriptor().startsWith(CALLBACK)) {
            callback++;
        }
        List<Type> given = List.of(Type.getArgumentTypes(method.desc));
        if (callback == 0
                || callback == wanted.size()
                || given.equals(wanted.subList(0, callback))) {
            return false;
        }
        int[] order = match(wanted, callback, given);
        if (order == null) {
            return false;
        }
        List<Type> parameters = new ArrayList<>(given);
        parameters.addAll(wanted.subList(callback, wanted.size()));
        MethodNode front = new MethodNode(
                handler.access,
                handler.name,
                Type.getMethodDescriptor(Type.VOID_TYPE, parameters.toArray(Type[]::new)),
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
        front.visitInsn(Opcodes.RETURN);
        mixin.methods.add(front);
        return true;
    }

    /**
     * Where each wanted parameter is among the given ones, the first of a type being the first.
     * What comes from the callback on is Mixin's, and follows on the given ones.
     */
    private static int[] match(List<Type> wanted, int callback, List<Type> given) {
        int[] order = new int[wanted.size()];
        List<Type> left = new ArrayList<>(given);
        for (int i = 0; i < order.length; i++) {
            if (i >= callback) {
                order[i] = given.size() + i - callback;
                continue;
            }
            order[i] = left.indexOf(wanted.get(i));
            if (order[i] < 0) {
                return null;
            }
            left.set(order[i], null);
        }
        return order;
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

    private static Object value(AnnotationNode annotation, String name) {
        int at = annotation.values == null ? -1 : annotation.values.indexOf(name);
        return at < 0 ? null : annotation.values.get(at + 1);
    }
}
