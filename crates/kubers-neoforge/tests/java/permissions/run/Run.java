import java.util.UUID;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.server.permissions.PermissionSetSupplier;
import net.neoforged.neoforge.server.permission.nodes.PermissionDynamicContext;
import net.neoforged.neoforge.server.permission.nodes.PermissionNode.PermissionResolver;

/** Asks the mod as the new NeoForge does. */
public final class Run {
    public static void main(String[] arguments) {
        for (PermissionResolver<Object> each : new PermissionResolver[] {Perms.plain(), new Perms().taking(7, "x")}) {
            for (PermissionSetSupplier who :
                    new PermissionSetSupplier[] {new ServerPlayer(), new PermissionSetSupplier() {}, null}) {
                System.out.println(each.resolve(who, new UUID(0, 0), new PermissionDynamicContext<?>[2]));
            }
        }
    }
}
