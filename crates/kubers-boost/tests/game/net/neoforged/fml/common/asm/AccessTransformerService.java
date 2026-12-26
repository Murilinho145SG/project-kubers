package net.neoforged.fml.common.asm;

import net.neoforged.accesstransformer.api.AccessTransformerEngine;
import org.objectweb.asm.Type;

public class AccessTransformerService {
    private final AccessTransformerEngine engine;

    public AccessTransformerService(AccessTransformerEngine engine) {
        this.engine = engine;
    }

    public boolean handlesClass(Type type, boolean empty) {
        return !empty && engine.getTargets().contains(type);
    }
}
