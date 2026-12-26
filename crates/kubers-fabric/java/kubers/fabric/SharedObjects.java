package kubers.fabric;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BiConsumer;
import net.fabricmc.loader.api.ObjectShare;

/** What mods leave for each other under a name both know. */
public final class SharedObjects implements ObjectShare {
    private final Map<String, Object> objects = new HashMap<>();
    private final Map<String, List<BiConsumer<String, Object>>> waiting = new HashMap<>();

    @Override
    public synchronized Object get(String key) {
        return objects.get(key);
    }

    @Override
    public void whenAvailable(String key, BiConsumer<String, Object> consumer) {
        Object value;
        synchronized (this) {
            value = objects.get(key);
            if (value == null) {
                waiting.computeIfAbsent(key, name -> new ArrayList<>()).add(consumer);
                return;
            }
        }
        consumer.accept(key, value);
    }

    @Override
    public Object put(String key, Object value) {
        return store(key, value, true);
    }

    @Override
    public Object putIfAbsent(String key, Object value) {
        return store(key, value, false);
    }

    private Object store(String key, Object value, boolean replace) {
        Object before;
        List<BiConsumer<String, Object>> consumers;
        synchronized (this) {
            before = replace ? objects.put(key, value) : objects.putIfAbsent(key, value);
            consumers = before == null ? waiting.remove(key) : null;
        }
        // Called without the lock, for they may well use this again.
        if (consumers != null) {
            consumers.forEach(consumer -> consumer.accept(key, value));
        }
        return before;
    }

    @Override
    public synchronized Object remove(String key) {
        return objects.remove(key);
    }
}
