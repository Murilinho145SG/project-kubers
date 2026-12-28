package kubers.bridge;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.AnnotationNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/** The calls and fields in the game's methods that mixins hold on to. */
final class Places {
    private Places() {}

    /** What the injection holds on to: a call or a field, the way Mixin writes them. */
    static String placeOf(AnnotationNode injection) {
        Object at = MixinRefit.value(injection, "at");
        if (at instanceof List<?> several && several.size() == 1) {
            at = several.get(0);
        }
        return at instanceof AnnotationNode one && MixinRefit.value(one, "target") instanceof String place ? place : null;
    }

    static List<AbstractInsnNode> places(MethodNode method, String place) {
        List<AbstractInsnNode> places = new ArrayList<>();
        for (AbstractInsnNode instruction : method.instructions) {
            String found =
                    switch (instruction) {
                        case MethodInsnNode call -> "L" + call.owner + ";" + call.name + call.desc;
                        case FieldInsnNode field -> "L" + field.owner + ";" + field.name + ":" + field.desc;
                        default -> null;
                    };
            if (place.equals(found)) {
                places.add(instruction);
            }
        }
        return places;
    }

    /** The one instruction that an injection goes before, or null when it is not so simple. */
    static AbstractInsnNode pointOf(AnnotationNode injection, MethodNode method) {
        Object at = MixinRefit.value(injection, "at");
        String place = placeOf(injection);
        if (place == null
                || !((at instanceof List<?> several ? several.get(0) : at) instanceof AnnotationNode one)
                || MixinRefit.value(one, "shift") != null
                || MixinRefit.value(injection, "slice") != null) {
            return null;
        }
        List<AbstractInsnNode> found = places(method, place);
        int ordinal = MixinRefit.value(one, "ordinal") instanceof Integer number ? number : found.size() == 1 ? 0 : -1;
        return ordinal < 0 || ordinal >= found.size() ? null : found.get(ordinal);
    }

    /**
     * NeoForge has the game call some methods with more at the end. An injection that holds on to
     * such a call, and is given nothing of what it passes, goes to the new one.
     */
    static boolean followCall(AnnotationNode injection, MethodNode method) {
        String place = placeOf(injection);
        if (place == null
                || !(injection.desc.equals(MixinRefit.INJECT) || injection.desc.equals(MixinRefit.EXTRAS + "ModifyExpressionValue;"))
                || !places(method, place).isEmpty()) {
            return false;
        }
        int end = place.indexOf(')');
        if (end < 0) {
            return false;
        }
        Set<String> longer = new HashSet<>();
        for (AbstractInsnNode instruction : method.instructions) {
            if (instruction instanceof MethodInsnNode call) {
                String found = "L" + call.owner + ";" + call.name + call.desc;
                if (found.startsWith(place.substring(0, end)) && found.endsWith(place.substring(end))) {
                    longer.add(found);
                }
            }
        }
        if (longer.size() != 1) {
            return false;
        }
        Object at = MixinRefit.value(injection, "at");
        AnnotationNode one = (AnnotationNode) (at instanceof List<?> several ? several.get(0) : at);
        one.values.set(one.values.indexOf("target") + 1, longer.iterator().next());
        return true;
    }
}
