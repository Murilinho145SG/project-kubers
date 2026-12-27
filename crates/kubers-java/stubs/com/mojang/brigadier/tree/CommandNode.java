package com.mojang.brigadier.tree;

public abstract class CommandNode<S> {
    public CommandNode<S> getChild(String name) {
        return null;
    }
}
