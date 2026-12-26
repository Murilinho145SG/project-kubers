package net.minecraft.resources;

public record Identifier(String namespace) {
    public String getNamespace() {
        return namespace;
    }
}
