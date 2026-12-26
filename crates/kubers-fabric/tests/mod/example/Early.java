package example;

import net.fabricmc.loader.api.entrypoint.PreLaunchEntrypoint;

public class Early implements PreLaunchEntrypoint {
    @Override
    public void onPreLaunch() {
        System.out.println("before the game");
    }
}
