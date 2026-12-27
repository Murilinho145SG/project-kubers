package net.neoforged.neoforge.transfer.energy;

import net.neoforged.neoforge.transfer.transaction.TransactionContext;

public class SimpleEnergyHandler implements EnergyHandler {
    protected int energy;
    protected int capacity;

    public SimpleEnergyHandler(int capacity, int maxInsert, int maxExtract) {}

    public void set(int amount) {}

    protected void onEnergyChanged(int before) {}

    @Override
    public long getAmountAsLong() {
        return 0;
    }

    @Override
    public long getCapacityAsLong() {
        return 0;
    }

    @Override
    public int insert(int amount, TransactionContext transaction) {
        return 0;
    }

    @Override
    public int extract(int amount, TransactionContext transaction) {
        return 0;
    }
}
