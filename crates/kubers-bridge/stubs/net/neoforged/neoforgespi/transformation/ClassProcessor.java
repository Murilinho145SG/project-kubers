package net.neoforged.neoforgespi.transformation;

import java.util.Set;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.ClassNode;

public interface ClassProcessor {
    ProcessorName name();
    default Set<ProcessorName> runsBefore() {
        return Set.of();
    }
    default Set<ProcessorName> runsAfter() {
        return Set.of();
    }
    boolean handlesClass(SelectionContext context);
    ComputeFlags processClass(TransformationContext context);
    enum ComputeFlags {
        NO_REWRITE, SIMPLE_REWRITE, COMPUTE_MAXS, COMPUTE_FRAMES }
        record SelectionContext(Type type, boolean empty) {}
        final class TransformationContext {
            public ClassNode node() {
                return null;
            }
        }
    }
