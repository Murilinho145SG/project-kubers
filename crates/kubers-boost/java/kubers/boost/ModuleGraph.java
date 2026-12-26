package kubers.boost;

import java.lang.module.ResolvedModule;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Spares Java from working out what each mod can see by going through all pairs of other mods. */
public final class ModuleGraph {
    private ModuleGraph() {}

    /**
     * Gives what each module reads, leaving out those that cannot come to read any more.
     *
     * <p>Mods are automatic modules, which read all others from the start. Java looks for more all the
     * same, which takes it up to twenty seconds with five hundred mods. Newer versions of Java leave
     * them out just like this.
     */
    public static Collection<Set<ResolvedModule>> unfinished(Map<ResolvedModule, Set<ResolvedModule>> reads) {
        List<Set<ResolvedModule>> unfinished = new ArrayList<>();
        List<ResolvedModule> automatic = new ArrayList<>();
        reads.forEach((module, read) -> {
            if (module.reference().descriptor().isAutomatic()) {
                automatic.add(module);
            } else {
                unfinished.add(read);
            }
        });
        // All that Java would have found is that they read themselves, through one another.
        if (automatic.size() > 1) {
            automatic.forEach(module -> reads.get(module).add(module));
        }
        return unfinished;
    }
}
