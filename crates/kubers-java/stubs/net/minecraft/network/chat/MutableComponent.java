package net.minecraft.network.chat;

import java.util.function.UnaryOperator;
import net.minecraft.ChatFormatting;

public final class MutableComponent implements Component {
    public MutableComponent withStyle(ChatFormatting style) {
        return null;
    }

    public MutableComponent withStyle(UnaryOperator<Style> style) {
        return null;
    }
}
