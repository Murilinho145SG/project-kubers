import com.mojang.authlib.GameProfile;
import com.mojang.authlib.properties.Property;
import com.mojang.authlib.yggdrasil.YggdrasilMinecraftSessionService;
import java.util.Base64;
import java.util.UUID;

/** Tells what the game would show of three players: this one, one like them, and one with a skin. */
public class Game {
    public static void main(String[] arguments) {
        var service = new YggdrasilMinecraftSessionService();
        UUID own = UUID.fromString(arguments[0]);
        Property bought = new Property("textures", Base64.getEncoder().encodeToString("bought".getBytes()));
        for (GameProfile profile : new GameProfile[] {
            new GameProfile(own, "Me", null),
            new GameProfile(new UUID(1, 2), "Me", null),
            new GameProfile(own, "Me", bought)
        }) {
            Property textures = service.getPackedTextures(profile);
            System.out.println(textures == null ? "none" : new String(Base64.getDecoder().decode(textures.value())));
        }
    }
}
