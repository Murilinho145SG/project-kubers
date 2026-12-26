package kubers.bridge;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;
import net.fabricmc.classtweaker.api.ClassTweaker;
import net.fabricmc.classtweaker.api.ClassTweakerReader;
import net.neoforged.neoforgespi.transformation.ClassProcessor;
import net.neoforged.neoforgespi.transformation.ClassProcessorIds;
import net.neoforged.neoforgespi.transformation.ProcessorName;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

/** Opens up what the game keeps to itself, where a Fabric mod's access widener asks for it. */
public final class ClassTweaks implements ClassProcessor {
    /** The names that the game itself has. */
    private static final String NAMES = "official";

    /** What NeoForge marks the enums with that its mods can add to. */
    private static final String EXTENSIBLE = "net/neoforged/fml/common/asm/enumextension/IExtensibleEnum";

    private final ClassTweaker tweaker = ClassTweaker.newInstance();

    public ClassTweaks() {
        for (Plan.Guest guest : Agent.plan().guests()) {
            if (guest.accessWidener() != null) {
                read(guest);
            }
        }
    }

    private void read(Plan.Guest guest) {
        String file = guest.accessWidener();
        try (ZipFile jar = new ZipFile(guest.jar().toFile())) {
            ZipEntry entry = jar.getEntry(file);
            if (entry == null) {
                throw new IOException("the file is missing");
            }
            try (BufferedReader reader =
                    new BufferedReader(new InputStreamReader(jar.getInputStream(entry), StandardCharsets.UTF_8))) {
                ClassTweakerReader.create(tweaker).read(reader, NAMES);
            }
        } catch (IOException | RuntimeException error) {
            throw new IllegalStateException("Failed to read " + file + " from " + guest.jar(), error);
        }
    }

    @Override
    public ProcessorName name() {
        return new ProcessorName("kubers", "class_tweaks");
    }

    /** NeoForge's own mods may add to the same enums, which it only does while they have its mark. */
    @Override
    public Set<ProcessorName> runsAfter() {
        return Set.of(ClassProcessorIds.RUNTIME_ENUM_EXTENDER);
    }

    /** Mixins are written against the game as the widener leaves it. */
    @Override
    public Set<ProcessorName> runsBefore() {
        return Set.of(ClassProcessorIds.MIXIN);
    }

    @Override
    public boolean handlesClass(SelectionContext context) {
        return !context.empty() && tweaker.getTargets().contains(context.type().getInternalName());
    }

    @Override
    public ComputeFlags processClass(TransformationContext context) {
        ClassNode node = context.node();
        Set<String> hidden = privateMethods(node);
        ClassNode tweaked = new ClassNode();
        node.accept(tweaker.createClassVisitor(Opcodes.ASM9, tweaked, null));
        leaveOpen(tweaked, hidden);
        // NeoForge goes on with the node it gave, so that one has to change.
        node.access = tweaked.access;
        node.interfaces = tweaked.interfaces;
        if (!tweaker.getEnumExtensions(node.name).isEmpty()) {
            // Fabric's mods add to enums through Mixin, which NeoForge forbids where it has a way
            // of its own. Nothing else goes by this mark.
            node.interfaces.remove(EXTENSIBLE);
        }
        node.signature = tweaked.signature;
        node.permittedSubclasses = tweaked.permittedSubclasses;
        node.innerClasses = tweaked.innerClasses;
        node.fields = tweaked.fields;
        node.methods = tweaked.methods;
        return ComputeFlags.SIMPLE_REWRITE;
    }

    private static Set<String> privateMethods(ClassNode type) {
        Set<String> found = new HashSet<>();
        for (MethodNode method : type.methods) {
            if ((method.access & (Opcodes.ACC_PRIVATE | Opcodes.ACC_STATIC | Opcodes.ACC_FINAL)) == Opcodes.ACC_PRIVATE
                    && !method.name.startsWith("<")) {
                found.add(method.name + method.desc);
            }
        }
        return found;
    }

    /**
     * A private method that is opened up becomes final, so that no subclass replaces it by
     * accident. But then a subclass of a mod that happens to have one of the same name does not
     * load at all. Such a method is left open, and the class goes on calling its own.
     */
    private static void leaveOpen(ClassNode type, Set<String> hidden) {
        for (MethodNode method : type.methods) {
            if (hidden.contains(method.name + method.desc) && (method.access & Opcodes.ACC_FINAL) != 0) {
                method.access &= ~Opcodes.ACC_FINAL;
            }
            for (AbstractInsnNode instruction : method.instructions) {
                if (instruction instanceof MethodInsnNode call
                        && call.getOpcode() == Opcodes.INVOKEVIRTUAL
                        && call.owner.equals(type.name)
                        && hidden.contains(call.name + call.desc)) {
                    call.setOpcode(Opcodes.INVOKESPECIAL);
                }
            }
        }
    }
}
