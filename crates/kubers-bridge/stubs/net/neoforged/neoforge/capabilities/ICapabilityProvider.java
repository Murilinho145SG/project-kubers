package net.neoforged.neoforge.capabilities;

public interface ICapabilityProvider<O, C, T> {
    T getCapability(O object, C context);
}
