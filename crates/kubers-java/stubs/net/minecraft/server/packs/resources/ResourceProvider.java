package net.minecraft.server.packs.resources;

import java.io.BufferedReader;
import java.io.IOException;
import net.minecraft.resources.Identifier;

public interface ResourceProvider {
    default BufferedReader openAsReader(Identifier identifier) throws IOException {
        return null;
    }
}
