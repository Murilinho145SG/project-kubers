package com.mojang.authlib;

import com.mojang.authlib.properties.Property;
import java.util.UUID;

/** Mojang's has a map of properties; only that of the textures matters here. */
public record GameProfile(UUID id, String name, Property textures) {}
