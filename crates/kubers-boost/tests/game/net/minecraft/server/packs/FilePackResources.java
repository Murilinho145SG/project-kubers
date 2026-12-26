package net.minecraft.server.packs;

import java.util.Enumeration;
import java.util.function.Consumer;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

public class FilePackResources {
    private final ZipFile zip;
    private final String prefix;
    public int looked;

    public FilePackResources(ZipFile zip, String prefix) {
        this.zip = zip;
        this.prefix = prefix;
    }

    private String addPrefix(String path) {
        return prefix.isEmpty() ? path : prefix + "/" + path;
    }

    public void listResources(PackType type, String namespace, String path, Consumer<String> output) {
        Enumeration<? extends ZipEntry> entries = zip.entries();
        String folder = addPrefix(type.getDirectory() + "/" + namespace + "/");
        String wanted = folder + path + "/";
        while (entries.hasMoreElements()) {
            ZipEntry entry = entries.nextElement();
            looked++;
            if (!entry.isDirectory() && entry.getName().startsWith(wanted)) {
                output.accept(entry.getName().substring(folder.length()));
            }
        }
    }
}
