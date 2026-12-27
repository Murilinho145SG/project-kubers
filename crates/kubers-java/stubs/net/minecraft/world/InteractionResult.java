package net.minecraft.world;

public interface InteractionResult {
    Success SUCCESS = null;
    Pass PASS = null;

    record Success() implements InteractionResult {}

    record Pass() implements InteractionResult {}

    Fail FAIL = null;

    record Fail() implements InteractionResult {}
}
