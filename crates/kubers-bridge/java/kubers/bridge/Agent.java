package kubers.bridge;

import java.io.IOException;
import java.lang.instrument.Instrumentation;
import java.nio.file.Path;

/**
 * Gets kubers' part into the game. Being an agent is what makes Java add this jar to its class
 * path, and it is there that NeoForge finds {@link GuestLocator} and {@link ClassTweaks}.
 */
public final class Agent {
    private static Plan plan;

    private Agent() {}

    /** @param planFile what the Rust side wrote */
    public static void premain(String planFile, Instrumentation java) throws IOException {
        plan = Plan.read(Path.of(planFile));
        java.addTransformer(new FabricIds());
    }

    static Plan plan() {
        return plan;
    }
}
