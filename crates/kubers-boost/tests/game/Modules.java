import java.lang.module.Configuration;
import java.lang.module.ModuleDescriptor;
import java.lang.module.ModuleFinder;
import java.lang.module.ModuleReader;
import java.lang.module.ModuleReference;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.Set;
import java.util.TreeMap;

/** Has Java work out what a pack's mods can see, as the loader does. */
final class Modules {
    private static final int MODS = 40;

    /** Every time Java looks a module up, it asks for its hash. */
    private static int looked;

    private static final class Mod extends ModuleReference {
        Mod(ModuleDescriptor descriptor) {
            super(descriptor, null);
        }

        @Override
        public ModuleReader open() {
            throw new UnsupportedOperationException();
        }

        @Override
        public int hashCode() {
            looked++;
            return descriptor().name().hashCode();
        }
    }

    static void resolve() {
        Map<String, ModuleReference> mods = new TreeMap<>();
        // Few mods say what they need. This one does, and through it sees all of the others.
        mods.put("named", new Mod(ModuleDescriptor.newModule("named").requires("mod0").build()));
        for (int i = 0; i < MODS; i++) {
            String name = "mod" + i;
            mods.put(name, new Mod(ModuleDescriptor.newAutomaticModule(name).build()));
        }
        ModuleFinder finder = new ModuleFinder() {
            @Override
            public Optional<ModuleReference> find(String name) {
                return Optional.ofNullable(mods.get(name));
            }

            @Override
            public Set<ModuleReference> findAll() {
                return Set.copyOf(mods.values());
            }
        };
        Configuration parent = Configuration.resolve(
                ModuleFinder.ofSystem(), List.of(Configuration.empty()), ModuleFinder.of(), Set.of("java.base"));
        looked = 0;
        Configuration configuration =
                Configuration.resolve(finder, List.of(parent), ModuleFinder.of(), mods.keySet());
        int needed = looked;
        for (String name : mods.keySet()) {
            System.out.println(name + "="
                    + configuration.findModule(name).orElseThrow().reads().stream()
                            .map(module -> module.name())
                            .sorted()
                            .toList());
        }
        System.out.println("frugal=" + (needed < MODS * MODS * MODS));
    }
}
