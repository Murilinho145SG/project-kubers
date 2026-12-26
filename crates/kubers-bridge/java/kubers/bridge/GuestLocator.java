package kubers.bridge;

import java.nio.file.Path;
import net.neoforged.neoforgespi.ILaunchContext;
import net.neoforged.neoforgespi.locating.IDiscoveryPipeline;
import net.neoforged.neoforgespi.locating.IModFileCandidateLocator;
import net.neoforged.neoforgespi.locating.IncompatibleFileReporting;
import net.neoforged.neoforgespi.locating.ModFileDiscoveryAttributes;

/** Shows NeoForge the converted mods in place of the ones it could not load. */
public final class GuestLocator implements IModFileCandidateLocator {
    /** Before the mods folder is looked through, for what is known by then is passed over. */
    @Override
    public int getPriority() {
        return HIGHEST_SYSTEM_PRIORITY + 1;
    }

    @Override
    public void findCandidates(ILaunchContext context, IDiscoveryPipeline pipeline) {
        Path mods = context.gameDirectory().resolve("mods");
        for (String file : Agent.plan().hidden()) {
            context.addLocated(mods.resolve(file));
        }
        for (Plan.Guest guest : Agent.plan().guests()) {
            pipeline.addPath(guest.jar(), ModFileDiscoveryAttributes.DEFAULT, IncompatibleFileReporting.ERROR);
        }
    }

    @Override
    public String toString() {
        return "kubers";
    }
}
