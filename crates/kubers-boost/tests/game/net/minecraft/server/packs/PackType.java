package net.minecraft.server.packs;

public enum PackType {
    SERVER_DATA;

    public String getDirectory() {
        return "data";
    }
}
