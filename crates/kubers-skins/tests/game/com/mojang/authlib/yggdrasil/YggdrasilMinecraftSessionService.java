package com.mojang.authlib.yggdrasil;

import com.mojang.authlib.GameProfile;
import com.mojang.authlib.properties.Property;

public class YggdrasilMinecraftSessionService {
    public Property getPackedTextures(GameProfile profile) {
        return profile.textures();
    }
}
