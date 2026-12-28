package net.neoforged.fml.jarcontents;

import java.io.IOException;
import java.io.InputStream;

public interface JarContents {
    /** Gives null when there is no such file. */
    InputStream openFile(String path) throws IOException;
}
