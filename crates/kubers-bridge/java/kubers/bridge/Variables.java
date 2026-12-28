package kubers.bridge;

import java.util.ArrayList;
import java.util.List;
import java.util.SortedMap;
import java.util.TreeMap;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.AnnotationNode;
import org.objectweb.asm.tree.LocalVariableNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/** The variables of the game's methods, which mixins may ask for along with the parameters. */
final class Variables {
    private static final String CAPTURE = "Lorg/spongepowered/asm/mixin/injection/callback/LocalCapture;";

    private Variables() {}

    /**
     * Has an injection that asks for variables which are not there be left out. Otherwise Mixin
     * may close the game, as the mod wanted where nothing else had changed it.
     */
    static boolean leaveOutWhenLost(AnnotationNode injection) {
        int at = injection.values == null ? -1 : injection.values.indexOf("locals");
        if (at < 0
                || !(injection.values.get(at + 1) instanceof String[] capture)
                || !(capture[1].equals("CAPTURE_FAILHARD") || capture[1].equals("CAPTURE_FAILEXCEPTION"))) {
            return false;
        }
        injection.values.set(at + 1, new String[] {CAPTURE, "CAPTURE_FAILSOFT"});
        return true;
    }

    /**
     * Those that a method has at an instruction, without its parameters. Java names no type for
     * the ones that it made up itself, as in a loop: they are null, unless they are numbers. Is
     * null as a whole when the method tells nothing.
     */
    static List<Type> at(MethodNode method, AbstractInsnNode place) {
        if (method.localVariables == null) {
            return null;
        }
        SortedMap<Integer, Type> found = new TreeMap<>();
        for (AbstractInsnNode each = place; each != null; each = each.getPrevious()) {
            if (each instanceof VarInsnNode store && each.getOpcode() == Opcodes.ASTORE) {
                found.putIfAbsent(store.var, null);
            } else if (each instanceof VarInsnNode store && each.getOpcode() == Opcodes.ISTORE) {
                found.putIfAbsent(store.var, Type.INT_TYPE);
            }
        }
        int here = method.instructions.indexOf(place);
        int last = -1;
        for (LocalVariableNode each : method.localVariables) {
            if (method.instructions.indexOf(each.start) <= here && here < method.instructions.indexOf(each.end)) {
                found.put(each.index, Type.getType(each.desc));
                last = Math.max(last, each.index);
            }
        }
        int own = Type.getArgumentsAndReturnSizes(method.desc) >> 2;
        if ((method.access & Opcodes.ACC_STATIC) != 0) {
            own--;
        }
        // What was stored after the last one is from a part of the method that is over.
        return last < own ? List.of() : new ArrayList<>(found.subMap(own, last + 1).values());
    }

    /**
     * The variables up to the last one wanted, when others came between those. Null when they are
     * as wanted, or when it is not certain which is which.
     */
    static List<Type> around(List<Type> wanted, List<Type> there) {
        List<Type> needed = new ArrayList<>();
        List<Type> added = new ArrayList<>();
        int found = 0;
        for (Type each : there) {
            if (found == wanted.size()) {
                break;
            }
            if (each == null || each.equals(wanted.get(found))) {
                needed.add(wanted.get(found));
                found++;
            } else {
                needed.add(each);
                added.add(each);
            }
        }
        boolean isCertain = found == wanted.size() && added.stream().noneMatch(wanted::contains);
        return added.isEmpty() || !isCertain ? null : needed;
    }

    /** Whether a method could have a variable of a type, as a parameter or of its own. */
    static boolean mayHave(MethodNode method, Type type) {
        if (List.of(Type.getArgumentTypes(method.desc)).contains(type)) {
            return true;
        }
        int store = type.getOpcode(Opcodes.ISTORE);
        for (AbstractInsnNode each : method.instructions) {
            if (each instanceof VarInsnNode && each.getOpcode() == store) {
                return true;
            }
        }
        return false;
    }
}
