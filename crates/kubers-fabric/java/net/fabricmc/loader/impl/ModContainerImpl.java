package net.fabricmc.loader.impl;

import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.impl.metadata.LoaderModMetadata;

/** What Fabric Loader calls a loaded mod. Some mods, such as Cupboard, use it by this name. */
public abstract class ModContainerImpl implements ModContainer {
    @Override
    public abstract LoaderModMetadata getMetadata();
}
