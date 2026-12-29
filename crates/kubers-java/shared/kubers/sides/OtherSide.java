package kubers.sides;

import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.AnnotationNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Takes out of a Fabric mod's class what its author marked as being for the other side, as Fabric
 * Loader does. A server has no classes for drawing, and Java may look for them as soon as a class
 * that mentions them is loaded.
 */
public final class OtherSide {
    /** What the names of all marks begin with. */
    public static final String MARK = "Lnet/fabricmc/api/Environment";

    private static final String MEMBER = MARK + ";";
    private static final String INTERFACE = MARK + "Interface;";
    private static final String INTERFACES = MARK + "Interfaces;";

    private OtherSide() {}

    /**
     * @param side the one that runs, {@code CLIENT} or {@code SERVER}
     * @throws IllegalStateException when the whole class is for the other side
     */
    public static void removeFrom(ClassNode type, String side) {
        if (isForOther(type.invisibleAnnotations, side)) {
            throw new IllegalStateException(
                    "Cannot load class " + type.name.replace('/', '.') + " in environment type " + side);
        }
        type.interfaces.removeAll(interfacesOfOther(type, side));
        type.methods.removeIf(method -> isForOther(method.invisibleAnnotations, side));
        Set<String> gone = new HashSet<>();
        type.fields.removeIf(field ->
                isForOther(field.invisibleAnnotations, side) && gone.add(field.name + ":" + field.desc));
        if (!gone.isEmpty()) {
            for (MethodNode method : type.methods) {
                if (method.name.equals("<init>") || method.name.equals("<clinit>")) {
                    forgetValues(type.name, method, gone);
                }
            }
        }
    }

    private static boolean isForOther(List<AnnotationNode> marks, String side) {
        return marks != null
                && marks.stream().anyMatch(mark -> mark.desc.equals(MEMBER) && !side.equals(sideOf(mark)));
    }

    private static Set<String> interfacesOfOther(ClassNode type, String side) {
        Set<String> found = new HashSet<>();
        if (type.invisibleAnnotations != null) {
            for (AnnotationNode mark : type.invisibleAnnotations) {
                if (mark.desc.equals(INTERFACE)) {
                    addInterface(mark, side, found);
                } else if (mark.desc.equals(INTERFACES) && value(mark, "value") instanceof List<?> marks) {
                    marks.forEach(each -> addInterface((AnnotationNode) each, side, found));
                }
            }
        }
        return found;
    }

    private static void addInterface(AnnotationNode mark, String side, Set<String> found) {
        if (!side.equals(sideOf(mark)) && value(mark, "itf") instanceof Type name) {
            found.add(name.getInternalName());
        }
    }

    private static String sideOf(AnnotationNode mark) {
        // The type of an enum, and then the name of its constant.
        return value(mark, "value") instanceof String[] constant ? constant[1] : null;
    }

    private static Object value(AnnotationNode mark, String name) {
        int index = mark.values == null ? -1 : mark.values.indexOf(name);
        return index < 0 ? null : mark.values.get(index + 1);
    }

    /** The fields still get their first values where an object is made, which now go nowhere. */
    private static void forgetValues(String owner, MethodNode method, Set<String> gone) {
        for (AbstractInsnNode each : method.instructions.toArray()) {
            if (each instanceof FieldInsnNode field
                    && (field.getOpcode() == Opcodes.PUTFIELD || field.getOpcode() == Opcodes.PUTSTATIC)
                    && field.owner.equals(owner)
                    && gone.contains(field.name + ":" + field.desc)) {
                boolean isWide = Type.getType(field.desc).getSize() == 2;
                method.instructions.insertBefore(field, new InsnNode(isWide ? Opcodes.POP2 : Opcodes.POP));
                if (field.getOpcode() == Opcodes.PUTFIELD) {
                    method.instructions.insertBefore(field, new InsnNode(Opcodes.POP));
                }
                method.instructions.remove(field);
            }
        }
    }
}
