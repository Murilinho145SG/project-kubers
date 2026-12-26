package net.neoforged.accesstransformer.api;

import java.util.Set;
import org.objectweb.asm.Type;

public interface AccessTransformerEngine {
    Set<Type> getTargets();

    boolean containsClassTarget(Type type);
}
