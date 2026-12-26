package kubers.fabric;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;
import net.fabricmc.loader.api.EntrypointException;
import net.fabricmc.loader.api.LanguageAdapter;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.api.entrypoint.EntrypointContainer;

/** What the mods want called, by stage. Each object is made when first asked for. */
public final class Entrypoints {
    private final Map<String, List<Entry>> stages = new HashMap<>();

    /** Gathers them from the manifests, and gets the languages they are written in ready. */
    public Entrypoints(List<LoadedMod> mods, ClassLoader loader) {
        Map<String, LanguageAdapter> languages = new HashMap<>();
        languages.put("default", LanguageAdapter.getDefault());
        for (LoadedMod mod : mods) {
            mod.getMetadata().languageAdapters().forEach((name, type) -> {
                try {
                    languages.put(name, (LanguageAdapter)
                            Class.forName(type, true, loader).getDeclaredConstructor().newInstance());
                } catch (ReflectiveOperationException error) {
                    throw new IllegalStateException("Failed to instantiate language adapter: " + name, error);
                }
            });
        }
        for (LoadedMod mod : mods) {
            mod.getMetadata().entrypoints().forEach((stage, calls) -> {
                for (Manifest.Entrypoint call : calls) {
                    LanguageAdapter language = languages.get(call.adapter());
                    if (language == null) {
                        throw new IllegalStateException(
                                "Could not find adapter '" + call.adapter() + "' (mod " + mod.id() + ")");
                    }
                    stages.computeIfAbsent(stage, key -> new ArrayList<>()).add(new Entry(mod, language, call.value()));
                }
            });
        }
    }

    /** The objects to call at a stage, none of them made yet. */
    public <T> List<EntrypointContainer<T>> of(String stage, Class<T> type) {
        return stages.getOrDefault(stage, List.of()).stream()
                .<EntrypointContainer<T>>map(entry -> new Container<>(stage, type, entry))
                .toList();
    }

    private static final class Entry {
        private final LoadedMod mod;
        private final LanguageAdapter language;
        private final String value;
        private final Map<Class<?>, Object> made = new IdentityHashMap<>();

        Entry(LoadedMod mod, LanguageAdapter language, String value) {
            this.mod = mod;
            this.language = language;
            this.value = value;
        }

        synchronized <T> T get(String stage, Class<T> type) {
            Object known = made.get(type);
            if (known == null) {
                try {
                    T fresh = language.create(mod, value, type);
                    // Making it may have asked for it in turn.
                    known = made.putIfAbsent(type, fresh);
                    known = known == null ? fresh : known;
                } catch (Exception | LinkageError error) {
                    throw failure(stage, mod.id(), error);
                }
            }
            return type.cast(known);
        }

        @SuppressWarnings("deprecation")
        private static EntrypointException failure(String stage, String mod, Throwable cause) {
            return new EntrypointException(stage, mod, cause);
        }
    }

    private record Container<T>(String stage, Class<T> type, Entry entry) implements EntrypointContainer<T> {
        @Override
        public T getEntrypoint() {
            return entry.get(stage, type);
        }

        @Override
        public ModContainer getProvider() {
            return entry.mod;
        }

        @Override
        public String getDefinition() {
            return entry.value;
        }
    }
}
