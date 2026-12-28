import net.neoforged.neoforge.server.permission.nodes.PermissionNode.PermissionResolver;

/** A mod as it was built before NeoForge changed. */
public final class Perms {
    private final String own = "own";

    public static PermissionResolver<Object> plain() {
        return (player, id, context) -> "plain " + player;
    }

    public PermissionResolver<Object> taking(long number, String text) {
        return (player, id, context) -> own + " " + number + " " + text + " " + player + " " + context.length;
    }
}
