package kubers.krs.game;

import java.util.List;
import java.util.Optional;
import java.util.stream.Stream;
import net.minecraft.world.level.block.state.properties.Property;

/** What a block looks like, for those that have more than one look. */
final class Look extends Property<String> {
    static final String PLAIN = "plain";

    private final List<String> looks;

    Look(List<Content.LookAbout> others) {
        super("look", String.class);
        looks = Stream.concat(Stream.of(PLAIN), others.stream().map(Content.LookAbout::id))
                .toList();
    }

    @Override
    public List<String> getPossibleValues() {
        return looks;
    }

    @Override
    public String getName(String look) {
        return look;
    }

    @Override
    public Optional<String> getValue(String name) {
        return looks.contains(name) ? Optional.of(name) : Optional.empty();
    }

    @Override
    public int getInternalIndex(String look) {
        return looks.indexOf(look);
    }
}
