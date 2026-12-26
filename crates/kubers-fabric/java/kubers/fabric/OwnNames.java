package kubers.fabric;

import java.util.Collection;
import java.util.Set;
import net.fabricmc.loader.api.MappingResolver;

/** Every name is what it is: the game no longer hides them, so there is nothing to translate. */
public final class OwnNames implements MappingResolver {
    private static final String NAMES = "official";

    @Override
    public Collection<String> getNamespaces() {
        return Set.of(NAMES);
    }

    @Override
    public String getCurrentRuntimeNamespace() {
        return NAMES;
    }

    @Override
    public String mapClassName(String namespace, String className) {
        return className;
    }

    @Override
    public String unmapClassName(String targetNamespace, String className) {
        return className;
    }

    @Override
    public String mapFieldName(String namespace, String owner, String name, String descriptor) {
        return name;
    }

    @Override
    public String mapMethodName(String namespace, String owner, String name, String descriptor) {
        return name;
    }
}
