package net.minecraft.client.renderer.texture;

import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.resources.metadata.texture.TextureMetadataSection;

public record TextureContents(NativeImage image, TextureMetadataSection metadata)
        implements TextureProvider.IntermediaryResources {}
