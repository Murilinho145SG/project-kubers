package example;

import net.fabricmc.loader.api.entrypoint.PreLaunchEntrypoint;
import org.spongepowered.asm.service.MixinService;

public class Early implements PreLaunchEntrypoint {
    @Override
    public void onPreLaunch() {
        // Mods for several loaders tell them apart by this.
        System.out.println("before the game of " + MixinService.getService().getName());
    }
}
