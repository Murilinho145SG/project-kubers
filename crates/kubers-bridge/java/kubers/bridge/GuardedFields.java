package kubers.bridge;

import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.stream.Collectors;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldNode;

/**
 * Opens up the fields that NeoForge has its own code read by a method instead, and only does so
 * while they are private. So they have to wait until it is done.
 */
public final class GuardedFields implements ClassProcessor {
    private static final Map<String, Set<String>> FIELDS = Map.of(
            "net/minecraft/world/level/biome/Biome", Set.of("climateSettings", "specialEffects"),
            "net/minecraft/world/level/levelgen/structure/Structure", Set.of("settings"),
            "net/minecraft/world/level/block/FlowerPotBlock", Set.of("potted"));

    /**
     * What the fields are to be once NeoForge is done. Shared by all, for NeoForge makes this and
     * the one that opens up the rest each on its own.
     */
    private static final Map<String, Integer> WAITING = new ConcurrentHashMap<>();

    /** Closes these fields of a class again that was opened up. */
    static void close(ClassNode type) {
        for (FieldNode field : type.fields) {
            if (FIELDS.getOrDefault(type.name, Set.of()).contains(field.name)
                    && (field.access & Opcodes.ACC_PRIVATE) == 0) {
                WAITING.put(type.name + "." + field.name, field.access);
                field.access = field.access & ~(Opcodes.ACC_PUBLIC | Opcodes.ACC_PROTECTED) | Opcodes.ACC_PRIVATE;
            }
        }
    }

    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "guarded_fields");
    }

    @Override
    public Set<ProcessorName> runsAfter() {
        return FIELDS.keySet().stream()
                .map(type -> "field_to_getter." + type.replace('/', '.').toLowerCase(Locale.ROOT))
                .map(name -> new ProcessorName("neoforge.coremods", name))
                .collect(Collectors.toSet());
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        return !context.empty() && FIELDS.containsKey(context.type().getInternalName());
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        boolean opened = false;
        for (FieldNode field : context.node().fields) {
            Integer access = WAITING.get(context.node().name + "." + field.name);
            if (access != null) {
                field.access = access;
                opened = true;
            }
        }
        return opened ? ComputeFlags.SIMPLE_REWRITE : ComputeFlags.NO_REWRITE;
    }
}
