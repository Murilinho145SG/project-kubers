package net.neoforged.neoforgespi.language;

import java.util.Optional;

public interface IConfigurable {
    <T> Optional<T> getConfigElement(String... key);
}
