package kubers.bridge;

import java.util.HashMap;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.objectweb.asm.Handle;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.AnnotationNode;
import org.objectweb.asm.tree.InvokeDynamicInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/**
 * Tells which of the Fabric mods' changes to the game came to nothing, for NeoForge had changed
 * the same place before. Changes nothing itself.
 */
public final class LostInjections implements ClassProcessor {
    private static final System.Logger LOGGER = System.getLogger("kubers");
    private static final String MERGED = "Lorg/spongepowered/asm/mixin/transformer/meta/MixinMerged;";

    /** Mixin calls what it injects this: the kind, a number, the mod and the method's own name. */
    private static final Pattern INJECTED = Pattern.compile("[a-zA-Z]+\\$[a-z]{3}\\w{3}\\$(\\w+?)\\$(.+)");

    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "lost_injections");
    }

    @Override
    public Set<ProcessorName> runsAfter() {
        return Set.of(ClassProcessorIds.MIXIN);
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        return !context.empty() && MixinRefit.isTarget(context.type().getInternalName());
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        Map<String, String> injected = new HashMap<>();
        for (MethodNode method : context.node().methods) {
            String mixin = mixinOf(method);
            if (mixin != null && INJECTED.matcher(method.name).matches()) {
                injected.put(method.name, mixin);
            }
        }
        if (!injected.isEmpty()) {
            for (MethodNode method : context.node().methods) {
                for (AbstractInsnNode instruction : method.instructions) {
                    forgetUsed(instruction, injected);
                }
            }
            injected.forEach((method, mixin) -> report(method, mixin, context.node().name));
        }
        return ComputeFlags.NO_REWRITE;
    }

    private static String mixinOf(MethodNode method) {
        if (method.visibleAnnotations != null) {
            for (AnnotationNode annotation : method.visibleAnnotations) {
                if (annotation.desc.equals(MERGED)) {
                    return (String) annotation.values.get(annotation.values.indexOf("mixin") + 1);
                }
            }
        }
        return null;
    }

    private static void forgetUsed(AbstractInsnNode instruction, Map<String, String> injected) {
        if (instruction instanceof MethodInsnNode call) {
            injected.remove(call.name);
        } else if (instruction instanceof InvokeDynamicInsnNode call) {
            for (Object argument : call.bsmArgs) {
                if (argument instanceof Handle handle) {
                    injected.remove(handle.getName());
                }
            }
        }
    }

    private static void report(String injected, String mixin, String target) {
        Matcher name = INJECTED.matcher(injected);
        if (name.matches()) {
            LOGGER.log(
                    System.Logger.Level.WARNING,
                    "{0} of the mod {1} does nothing: {2} is not as it expects ({3})",
                    name.group(2),
                    name.group(1),
                    target.replace('/', '.'),
                    mixin);
        }
    }
}
