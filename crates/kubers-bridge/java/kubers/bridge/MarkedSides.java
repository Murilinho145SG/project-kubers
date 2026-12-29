package kubers.bridge;

import java.util.Set;
import kubers.sides.OtherSide;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;

/** Leaves out of the Fabric mods' classes what is marked as being for the other side. */
public final class MarkedSides implements ClassProcessor {
    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "marked_sides");
    }

    @Override
    public Set<ProcessorName> runsBefore() {
        return Set.of(ClassProcessorIds.MIXIN);
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        return !context.empty()
                && Agent.plan().marked().contains(context.type().getInternalName());
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        OtherSide.removeFrom(context.node(), Agent.plan().side());
        return ComputeFlags.SIMPLE_REWRITE;
    }
}
