package net.neoforged.neoforgespi.language;

import java.net.URL;
import java.util.Map;
import java.util.Optional;
import org.apache.maven.artifact.versioning.ArtifactVersion;

public interface IModInfo {
    IModFileInfo getOwningFile();

    String getModId();

    String getDisplayName();

    String getDescription();

    ArtifactVersion getVersion();

    Map<String, Object> getModProperties();

    Optional<URL> getModURL();

    Optional<String> getLogoFile();

    IConfigurable getConfig();
}
