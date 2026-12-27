package kubers.krs;

import java.util.List;
import java.util.UUID;

/** What a mod's program can do with creatures: its own, and all others. */
public interface Mobs {
    /** Those so many blocks around a place, of one kind or, with an empty text, of all. */
    List<Event.Mob> near(World.Place place, float distance, String kind);

    /** Whether the game has creatures of that name. */
    boolean isKind(String kind);

    /** Puts a new one somewhere, or gives null when that cannot be done. */
    Event.Mob summon(World.Place place, String kind);

    /** Where it is, or null when it is not there any more. */
    World.Place placeOf(UUID mob);

    /** In half hearts, 0 for those that are not there. */
    float health(UUID mob);

    int heal(UUID mob, float halfHearts);

    int hurt(UUID mob, float halfHearts);

    int effect(UUID mob, String effect, int seconds, int level);

    /** Has it walk to a place, as fast as it does at 1. */
    int walkTo(UUID mob, World.Place place, float speed);

    int move(UUID mob, World.Place place);

    /** Has it go for a player or another creature. */
    int attack(UUID mob, UUID whom);

    /** Has it leave whom it goes for alone. */
    int calm(UUID mob);

    /** Gives it a name, which an empty text takes away. */
    int name(UUID mob, String name);

    /** Has it show one of the animations that its own body has. */
    int play(UUID mob, String animation);

    /** Has it be gone, without dying. */
    int remove(UUID mob);
}
