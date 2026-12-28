package kubers.fabric;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.util.ArrayList;
import java.util.Collection;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.TreeMap;
import java.util.function.Function;
import net.fabricmc.api.EnvType;
import net.fabricmc.loader.api.Version;
import net.fabricmc.loader.api.VersionParsingException;
import net.fabricmc.loader.api.metadata.ContactInformation;
import net.fabricmc.loader.api.metadata.CustomValue;
import net.fabricmc.loader.api.metadata.ModDependency;
import net.fabricmc.loader.api.metadata.ModEnvironment;
import net.fabricmc.loader.api.metadata.Person;
import net.fabricmc.loader.impl.metadata.LoaderModMetadata;
import net.fabricmc.loader.impl.util.version.VersionParser;

/** A mod's {@code fabric.mod.json}. */
public final class Manifest implements LoaderModMetadata {
    /** Where a mod wants to be called, and who knows how to. */
    public record Entrypoint(String adapter, String value) {}

    private final JsonObject json;
    private final String type;
    private final Version version;
    private final List<ModDependency> dependencies;
    private final Map<String, CustomValue> custom = new LinkedHashMap<>();

    private Manifest(JsonObject json, String type) {
        this.json = json;
        this.type = type;
        try {
            version = VersionParser.parse(json.get("version").getAsString(), false);
            dependencies = readDependencies(json);
        } catch (VersionParsingException error) {
            throw new IllegalArgumentException("the manifest of " + getId() + " has a bad version", error);
        }
        object("custom").entrySet().forEach(each -> custom.put(each.getKey(), new JsonValue(each.getValue())));
    }

    /** Reads a manifest, as leniently as Fabric does. */
    public static Manifest parse(String text) {
        return new Manifest(JsonParser.parseString(text).getAsJsonObject(), "fabric");
    }

    /** Makes one up for what is no mod. */
    public static Manifest builtin(String id, String name, String version) {
        JsonObject json = new JsonObject();
        json.addProperty("id", id);
        json.addProperty("name", name);
        json.addProperty("version", version);
        return new Manifest(json, "builtin");
    }

    private static List<ModDependency> readDependencies(JsonObject json) throws VersionParsingException {
        List<ModDependency> dependencies = new ArrayList<>();
        for (ModDependency.Kind kind : ModDependency.Kind.values()) {
            JsonElement named = json.get(kind.getKey());
            if (named != null) {
                for (Map.Entry<String, JsonElement> each : named.getAsJsonObject().entrySet()) {
                    dependencies.add(new NamedMod(kind, each.getKey(), strings(each.getValue())));
                }
            }
        }
        return List.copyOf(dependencies);
    }

    /** What to call at a stage of the game's start. */
    public Map<String, List<Entrypoint>> entrypoints() {
        Map<String, List<Entrypoint>> entrypoints = new LinkedHashMap<>();
        object("entrypoints").entrySet().forEach(stage -> {
            List<Entrypoint> calls = list(stage.getValue(), call -> {
                if (!call.isJsonObject()) {
                    return new Entrypoint("default", call.getAsString());
                }
                JsonElement adapter = call.getAsJsonObject().get("adapter");
                return new Entrypoint(
                        adapter == null ? "default" : adapter.getAsString(),
                        call.getAsJsonObject().get("value").getAsString());
            });
            entrypoints.put(stage.getKey(), calls);
        });
        return entrypoints;
    }

    /** The classes that teach the loader other languages, by the name they go by. */
    public Map<String, String> languageAdapters() {
        Map<String, String> adapters = new LinkedHashMap<>();
        object("languageAdapters")
                .entrySet()
                .forEach(each -> adapters.put(each.getKey(), each.getValue().getAsString()));
        return adapters;
    }

    /** The Mixin configurations for a side. */
    public List<String> mixinConfigs(EnvType side) {
        List<String> configs = new ArrayList<>();
        for (JsonElement each : array("mixins")) {
            if (!each.isJsonObject()) {
                configs.add(each.getAsString());
            } else if (environment(each.getAsJsonObject()).matches(side)) {
                configs.add(each.getAsJsonObject().get("config").getAsString());
            }
        }
        return configs;
    }

    /** The access widener's file, or null. */
    public String accessWidener() {
        return text("accessWidener", null);
    }

    private static ModEnvironment environment(JsonObject json) {
        JsonElement environment = json.get("environment");
        return switch (environment == null ? "*" : environment.getAsString().toLowerCase(Locale.ROOT)) {
            case "client" -> ModEnvironment.CLIENT;
            case "server" -> ModEnvironment.SERVER;
            default -> ModEnvironment.UNIVERSAL;
        };
    }

    private String text(String key, String otherwise) {
        JsonElement value = json.get(key);
        return value == null ? otherwise : value.getAsString();
    }

    private JsonObject object(String key) {
        JsonElement value = json.get(key);
        return value == null ? new JsonObject() : value.getAsJsonObject();
    }

    private JsonArray array(String key) {
        JsonElement value = json.get(key);
        return value == null ? new JsonArray() : value.getAsJsonArray();
    }

    private static <T> List<T> list(JsonElement json, Function<JsonElement, T> read) {
        return json.getAsJsonArray().asList().stream().map(read).toList();
    }

    /** One text, or several. */
    private static List<String> strings(JsonElement json) {
        return json.isJsonArray() ? list(json, JsonElement::getAsString) : List.of(json.getAsString());
    }

    @Override
    public String getType() {
        return type;
    }

    @Override
    public String getId() {
        return json.get("id").getAsString();
    }

    @Override
    public Collection<String> getProvides() {
        return list(array("provides"), JsonElement::getAsString);
    }

    @Override
    public Version getVersion() {
        return version;
    }

    @Override
    public ModEnvironment getEnvironment() {
        return environment(json);
    }

    @Override
    public Collection<ModDependency> getDependencies() {
        return dependencies;
    }

    @Override
    public String getName() {
        String name = text("name", "");
        return name.isEmpty() ? getId() : name;
    }

    @Override
    public String getDescription() {
        return text("description", "");
    }

    @Override
    public Collection<Person> getAuthors() {
        return list(array("authors"), Manifest::person);
    }

    @Override
    public Collection<Person> getContributors() {
        return list(array("contributors"), Manifest::person);
    }

    private static Person person(JsonElement json) {
        boolean isNamed = json.isJsonObject();
        String name = isNamed ? json.getAsJsonObject().get("name").getAsString() : json.getAsString();
        JsonElement contact = isNamed ? json.getAsJsonObject().get("contact") : null;
        return new NamedPerson(name, contact(contact));
    }

    private static ContactInformation contact(JsonElement json) {
        if (json == null) {
            return ContactInformation.EMPTY;
        }
        Map<String, String> ways = new LinkedHashMap<>();
        json.getAsJsonObject()
                .entrySet()
                .forEach(each -> ways.put(each.getKey(), each.getValue().getAsString()));
        return new Contact(ways);
    }

    @Override
    public ContactInformation getContact() {
        return contact(json.get("contact"));
    }

    @Override
    public Collection<String> getLicense() {
        JsonElement license = json.get("license");
        return license == null ? List.of() : strings(license);
    }

    @Override
    public Optional<String> getIconPath(int size) {
        JsonElement icon = json.get("icon");
        if (icon == null) {
            return Optional.empty();
        }
        if (!icon.isJsonObject()) {
            return Optional.of(icon.getAsString());
        }
        TreeMap<Integer, String> bySize = new TreeMap<>();
        icon.getAsJsonObject()
                .entrySet()
                .forEach(each -> bySize.put(
                        Integer.valueOf(each.getKey()), each.getValue().getAsString()));
        Map.Entry<Integer, String> best = bySize.ceilingEntry(size);
        return Optional.ofNullable(best != null ? best : bySize.lastEntry()).map(Map.Entry::getValue);
    }

    @Override
    public boolean containsCustomValue(String key) {
        return custom.containsKey(key);
    }

    @Override
    public CustomValue getCustomValue(String key) {
        return custom.get(key);
    }

    @Override
    public Map<String, CustomValue> getCustomValues() {
        return Map.copyOf(custom);
    }

    @Deprecated
    @Override
    public boolean containsCustomElement(String key) {
        return containsCustomValue(key);
    }

    private record NamedPerson(String getName, ContactInformation getContact) implements Person {}

    private record Contact(Map<String, String> asMap) implements ContactInformation {
        @Override
        public Optional<String> get(String key) {
            return Optional.ofNullable(asMap.get(key));
        }
    }
}
