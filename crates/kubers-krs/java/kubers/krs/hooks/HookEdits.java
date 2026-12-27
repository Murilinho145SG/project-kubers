package kubers.krs.hooks;

import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.stream.Collectors;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;
import org.objectweb.asm.tree.ClassNode;

/** Puts the hooks of mods into the classes that NeoForge loads. */
public final class HookEdits implements ClassProcessor {
    private static final Logger LOG = LogManager.getLogger("kubers");

    private final Map<String, List<Agent.Hook>> byClass = Agent.hooks().stream()
            .collect(Collectors.groupingBy(hook -> hook.type().replace('.', '/')));

    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "krs_hooks");
    }

    /** Hooks are around what the mixins of other mods do as well. */
    @Override
    public Set<ProcessorName> runsAfter() {
        return Set.of(ClassProcessorIds.MIXIN);
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        return !context.empty() && byClass.containsKey(context.type().getInternalName());
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        ClassNode type = context.node();
        return MethodHooks.edit(type, byClass.get(type.name), HookEdits::tell) ? ComputeFlags.COMPUTE_MAXS : ComputeFlags.NO_REWRITE;
    }

    /** Leaves it for {@code Hooks} too, which tells the players. */
    private static void tell(String lost) {
        LOG.error(lost);
        String key = "kubers.krs.hooks.lost";
        System.setProperty(key, System.getProperty(key, "") + lost + "\n");
    }
}
