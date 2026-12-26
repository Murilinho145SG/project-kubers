package kubers.boost;

import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.IdentityHashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Has the blocks work out their shapes, light and so on ahead of time, each mod's on one worker. */
public final class BlockPreparation {
    static final String FERRITE_CORE_CACHE = "malte0811.ferritecore.impl.BlockStateCacheImpl";
    static final String FERRITE_CORE_METHOD = "deduplicateCachePost";

    /** The game's own blocks run no mod's code, so they need not wait for each other. */
    private static final int GAME_BLOCKS_PER_GROUP = 64;

    private final Object registry;
    private final MethodHandle getKey;
    private final MethodHandle getNamespace;
    private final MethodHandle getStateDefinition;
    private final MethodHandle getPossibleStates;
    private final MethodHandle initCache;
    private final MethodHandle getLootTable;
    private final Module game;

    private BlockPreparation(ClassLoader loader) throws ReflectiveOperationException {
        Class<?> block = Class.forName("net.minecraft.world.level.block.Block", false, loader);
        registry = Class.forName("net.minecraft.core.registries.BuiltInRegistries", true, loader)
                .getField("BLOCK")
                .get(null);
        // What it gives is an Identifier, which was a ResourceLocation before Minecraft 1.21.11.
        Method key = Class.forName("net.minecraft.core.Registry", false, loader).getMethod("getKey", Object.class);
        getKey = MethodHandles.publicLookup().unreflect(key).asType(MethodType.genericMethodType(2));
        getNamespace = getter(key.getReturnType().getMethod("getNamespace"));
        getStateDefinition = method(loader, block.getName(), "getStateDefinition");
        getPossibleStates =
                method(loader, "net.minecraft.world.level.block.state.StateDefinition", "getPossibleStates");
        initCache = method(
                loader, "net.minecraft.world.level.block.state.BlockBehaviour$BlockStateBase", "initCache");
        getLootTable = method(loader, block.getName(), "getLootTable");
        game = block.getModule();
    }

    private static MethodHandle method(ClassLoader loader, String owner, String name)
            throws ReflectiveOperationException {
        return getter(Class.forName(owner, false, loader).getMethod(name));
    }

    private static MethodHandle getter(Method method) throws IllegalAccessException {
        return MethodHandles.publicLookup().unreflect(method).asType(MethodType.genericMethodType(1));
    }

    /**
     * Prepares the blocks and gives back those the game still has to go through: none, or all of
     * them if anything went wrong. Doing it twice does no harm, and lets an error show up just as it
     * would without kubers.
     *
     * @param caller any object of the game, to find its other classes from
     */
    public static Iterator<?> prepare(Set<?> blocks, Object caller) {
        try {
            ClassLoader loader = caller.getClass().getClassLoader();
            if (blocks.isEmpty() || !isFerriteCoreReady(loader)) {
                return blocks.iterator();
            }
            long start = System.nanoTime();
            BlockPreparation preparation = new BlockPreparation(loader);
            List<List<Object>> groups = preparation.group(blocks);
            Throwable failure = Workers.run(groups.stream().map(preparation::task).toList());
            if (failure != null) {
                System.err.println("kubers: preparing the blocks one by one instead: " + failure);
                return blocks.iterator();
            }
            System.err.printf(
                    "kubers: prepared %d blocks on workers in %d ms%n",
                    blocks.size(), (System.nanoTime() - start) / 1_000_000);
            return Collections.emptyIterator();
        } catch (InterruptedException interruption) {
            Thread.currentThread().interrupt();
            return blocks.iterator();
        } catch (Throwable error) {
            System.err.println("kubers: preparing the blocks one by one: " + error);
            return blocks.iterator();
        }
    }

    private static boolean isFerriteCoreReady(ClassLoader loader) {
        Class<?> cache;
        try {
            cache = Class.forName(FERRITE_CORE_CACHE, false, loader);
        } catch (ClassNotFoundException notInstalled) {
            return true;
        }
        for (Method method : cache.getDeclaredMethods()) {
            if (method.getName().equals(FERRITE_CORE_METHOD)) {
                return Modifier.isSynchronized(method.getModifiers());
            }
        }
        return false;
    }

    /** Splits the blocks by mod, the largest groups first so that none is left for the end. */
    private List<List<Object>> group(Set<?> blocks) throws Throwable {
        Links links = new Links();
        Map<Object, String> namespaces = new HashMap<>();
        for (Object block : blocks) {
            Object key = getKey.invokeExact(registry, block);
            String namespace = (String) (Object) getNamespace.invokeExact(key);
            namespaces.put(block, namespace);
            // A block may build on another mod's, whose code is then not to run twice at once.
            for (Class<?> type = block.getClass(); type != null; type = type.getSuperclass()) {
                Module module = type.getModule();
                if (module.isNamed() && module != game && module != Object.class.getModule()) {
                    links.link(namespace, module);
                }
            }
        }

        Map<Object, List<Object>> byMod = new HashMap<>();
        List<List<Object>> groups = new ArrayList<>();
        List<Object> ofGame = new ArrayList<>();
        for (Object block : blocks) {
            String namespace = namespaces.get(block);
            boolean isOfGame = namespace.equals("minecraft") && block.getClass().getModule() == game;
            if (!isOfGame) {
                byMod.computeIfAbsent(links.root(namespace), root -> new ArrayList<>()).add(block);
            } else if (ofGame.add(block) && ofGame.size() == GAME_BLOCKS_PER_GROUP) {
                groups.add(ofGame);
                ofGame = new ArrayList<>();
            }
        }
        groups.add(ofGame);
        groups.addAll(byMod.values());

        Map<List<Object>, Integer> states = new IdentityHashMap<>();
        for (List<Object> group : groups) {
            int count = 0;
            for (Object block : group) {
                count += states(block).size();
            }
            states.put(group, count);
        }
        groups.sort((a, b) -> Integer.compare(states.get(b), states.get(a)));
        return groups;
    }

    private Runnable task(List<Object> blocks) {
        return () -> {
            try {
                for (Object block : blocks) {
                    for (Object state : states(block)) {
                        Object nothing = initCache.invokeExact(state);
                    }
                    // Minecraft 1.21.1 has each block remember it here; later ones know it already.
                    Object remembered = getLootTable.invokeExact(block);
                }
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        };
    }

    private List<?> states(Object block) throws Throwable {
        Object definition = getStateDefinition.invokeExact(block);
        return (List<?>) (Object) getPossibleStates.invokeExact(definition);
    }

    /** Which mods belong together. */
    private static final class Links {
        private final Map<Object, Object> parents = new HashMap<>();

        Object root(Object item) {
            Object parent = parents.get(item);
            while (parent != null) {
                item = parent;
                parent = parents.get(item);
            }
            return item;
        }

        void link(Object a, Object b) {
            Object first = root(a);
            Object second = root(b);
            if (!first.equals(second)) {
                parents.put(first, second);
            }
        }
    }
}
