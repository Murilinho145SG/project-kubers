package kubers.fabric;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import net.fabricmc.loader.api.Version;
import net.fabricmc.loader.api.VersionParsingException;
import net.fabricmc.loader.api.metadata.ModDependency;
import net.fabricmc.loader.api.metadata.version.VersionInterval;
import net.fabricmc.loader.api.metadata.version.VersionPredicate;

/** Another mod that a manifest names, with the versions meant. */
record NamedMod(Kind getKind, String getModId, Collection<VersionPredicate> getVersionRequirements)
        implements ModDependency {
    NamedMod(Kind kind, String id, List<String> versions) throws VersionParsingException {
        this(kind, id, VersionPredicate.parse(versions));
    }

    @Override
    public boolean matches(Version version) {
        return getVersionRequirements.stream().anyMatch(versions -> versions.test(version));
    }

    @Override
    public List<VersionInterval> getVersionIntervals() {
        List<VersionInterval> intervals = new ArrayList<>();
        for (VersionPredicate versions : getVersionRequirements) {
            intervals = new ArrayList<>(VersionInterval.or(intervals, versions.getInterval()));
        }
        return intervals;
    }
}
