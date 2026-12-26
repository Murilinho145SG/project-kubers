package kubers.fabric;

import com.google.gson.JsonElement;
import java.util.Iterator;
import java.util.Map;
import net.fabricmc.loader.api.metadata.CustomValue;

/** What a manifest holds for other mods to read. */
record JsonValue(JsonElement json) implements CustomValue {
    @Override
    public CvType getType() {
        if (json.isJsonObject()) {
            return CvType.OBJECT;
        } else if (json.isJsonArray()) {
            return CvType.ARRAY;
        } else if (json.isJsonNull()) {
            return CvType.NULL;
        } else if (json.getAsJsonPrimitive().isBoolean()) {
            return CvType.BOOLEAN;
        }
        return json.getAsJsonPrimitive().isNumber() ? CvType.NUMBER : CvType.STRING;
    }

    private JsonElement as(CvType type) {
        if (getType() != type) {
            throw new ClassCastException("can't convert " + getType() + " to " + type);
        }
        return json;
    }

    @Override
    public CvObject getAsObject() {
        as(CvType.OBJECT);
        return new JsonFields(this);
    }

    @Override
    public CvArray getAsArray() {
        as(CvType.ARRAY);
        return new JsonItems(this);
    }

    @Override
    public String getAsString() {
        return as(CvType.STRING).getAsString();
    }

    @Override
    public Number getAsNumber() {
        return as(CvType.NUMBER).getAsNumber();
    }

    @Override
    public boolean getAsBoolean() {
        return as(CvType.BOOLEAN).getAsBoolean();
    }

    /** What an object and an array have in common with any other value. */
    private interface Wrapper extends CustomValue {
        JsonValue value();

        @Override
        default CvType getType() {
            return value().getType();
        }

        @Override
        default CvObject getAsObject() {
            return value().getAsObject();
        }

        @Override
        default CvArray getAsArray() {
            return value().getAsArray();
        }

        @Override
        default String getAsString() {
            return value().getAsString();
        }

        @Override
        default Number getAsNumber() {
            return value().getAsNumber();
        }

        @Override
        default boolean getAsBoolean() {
            return value().getAsBoolean();
        }
    }

    private record JsonFields(JsonValue value) implements Wrapper, CvObject {
        @Override
        public int size() {
            return value.json.getAsJsonObject().size();
        }

        @Override
        public boolean containsKey(String key) {
            return value.json.getAsJsonObject().has(key);
        }

        @Override
        public CustomValue get(String key) {
            JsonElement found = value.json.getAsJsonObject().get(key);
            return found == null ? null : new JsonValue(found);
        }

        @Override
        public Iterator<Map.Entry<String, CustomValue>> iterator() {
            return value.json.getAsJsonObject().entrySet().stream()
                    .map(each -> Map.<String, CustomValue>entry(each.getKey(), new JsonValue(each.getValue())))
                    .iterator();
        }
    }

    private record JsonItems(JsonValue value) implements Wrapper, CvArray {
        @Override
        public int size() {
            return value.json.getAsJsonArray().size();
        }

        @Override
        public CustomValue get(int index) {
            return new JsonValue(value.json.getAsJsonArray().get(index));
        }

        @Override
        public Iterator<CustomValue> iterator() {
            return value.json.getAsJsonArray().asList().stream()
                    .<CustomValue>map(JsonValue::new)
                    .iterator();
        }
    }
}
