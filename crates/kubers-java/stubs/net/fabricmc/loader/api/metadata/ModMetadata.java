package net.fabricmc.loader.api.metadata;

import java.util.Collection;
import java.util.Optional;
import net.fabricmc.loader.api.Version;

public interface ModMetadata {
    String getId();

    String getName();

    String getDescription();

    Version getVersion();

    Collection<Person> getAuthors();

    Collection<String> getLicense();

    ContactInformation getContact();

    Optional<String> getIconPath(int size);
}
