package net.minecraft.world.item.component;

import java.util.List;
import net.minecraft.network.chat.Component;

public record ItemLore(List<Component> lines) {}
