package net.neoforged.neoforgespi.locating;

import net.neoforged.fml.jarcontents.JarContents;

public interface IModFile {
    JarContents getContents();

    ModFileDiscoveryAttributes getDiscoveryAttributes();
}
