import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.zip.ZipFile;
import malte0811.ferritecore.impl.BlockStateCacheImpl;
import net.minecraft.core.HolderSet;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.packs.FilePackResources;
import net.minecraft.server.packs.PackType;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.neoforged.accesstransformer.api.AccessTransformerEngine;
import net.neoforged.fml.common.asm.AccessTransformerService;
import net.neoforged.neoforge.registries.NeoForgeRegistryCallbacks.BlockCallbacks;
import org.objectweb.asm.Type;

/** Stands in for the game: the classes kubers edits, with the same shape as the real ones. */
public class Game {
    public static void main(String[] arguments) throws Exception {
        if (arguments[0].equals("list")) {
            list(arguments[1]);
        } else if (arguments[0].equals("access")) {
            access();
        } else if (arguments[0].equals("listen")) {
            listen();
        } else if (arguments[0].equals("modules")) {
            Modules.resolve();
        } else {
            bake(arguments);
        }
    }

    private static void list(String file) throws Exception {
        try (ZipFile zip = new ZipFile(file)) {
            int looked = 0;
            for (String prefix : List.of("", "overlay")) {
                for (String path : List.of("tags", "tags/block", "recipe", "missing")) {
                    FilePackResources pack = new FilePackResources(zip, prefix);
                    List<String> found = new ArrayList<>();
                    pack.listResources(PackType.SERVER_DATA, "mod", path, found::add);
                    System.out.println(prefix + ":" + path + "=" + found);
                    looked += pack.looked;
                }
            }
            System.out.println("looked=" + looked);
        }
    }

    private static void listen() throws InterruptedException {
        int lost = 0;
        for (int round = 0; round < 50; round++) {
            HolderSet.Named set = new HolderSet.Named();
            AtomicInteger failed = new AtomicInteger();
            List<Thread> threads = new ArrayList<>();
            for (int i = 0; i < 8; i++) {
                threads.add(new Thread(() -> {
                    try {
                        for (int j = 0; j < 1000; j++) {
                            set.addInvalidationListener(() -> {});
                        }
                    } catch (ArrayIndexOutOfBoundsException error) {
                        failed.incrementAndGet();
                    }
                }));
            }
            threads.forEach(Thread::start);
            for (Thread thread : threads) {
                thread.join();
            }
            if (failed.get() > 0 || set.invalidationCallbacks.size() != 8000) {
                lost++;
            }
        }
        System.out.println("lost=" + (lost > 0));
    }

    private static void access() {
        int[] built = {0};
        AccessTransformerService service = new AccessTransformerService(new AccessTransformerEngine() {
            @Override
            public Set<Type> getTargets() {
                built[0]++;
                return Set.of(new Type("wanted"));
            }

            @Override
            public boolean containsClassTarget(Type type) {
                return type.name().equals("wanted");
            }
        });
        System.out.println(service.handlesClass(new Type("wanted"), false)
                + " " + service.handlesClass(new Type("other"), false)
                + " " + service.handlesClass(new Type("wanted"), true));
        System.out.println("built=" + built[0]);
    }

    private static void bake(String[] mods) {
        BlockCallbacks callbacks = new BlockCallbacks();
        for (int i = 0; i < 200; i++) {
            for (String mod : mods) {
                callbacks.addedBlocks.add(new Block(mod));
            }
        }
        List<Block> blocks = List.copyOf(callbacks.addedBlocks);
        try {
            callbacks.onBake(BuiltInRegistries.BLOCK);
        } catch (IllegalStateException error) {
            System.out.println("error=" + error.getMessage());
            return;
        }
        boolean ready = blocks.stream()
                .flatMap(block -> block.getStateDefinition().getPossibleStates().stream())
                .allMatch(state -> state.ready);
        ready &= blocks.stream().allMatch(block -> block.lootTable != null);
        System.out.println("ready=" + ready);
        System.out.println("clashes=" + BlockBehaviour.CLASHES + " " + BlockStateCacheImpl.clashed);
        System.out.println("alone=" + (BlockBehaviour.THREADS.size() == 1));
    }
}
