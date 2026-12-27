package com.mojang.brigadier.arguments;

import com.mojang.brigadier.context.CommandContext;

public abstract class StringArgumentType implements ArgumentType<String> {
    public static StringArgumentType greedyString() {
        return null;
    }

    public static String getString(CommandContext<?> context, String name) {
        return null;
    }
}
