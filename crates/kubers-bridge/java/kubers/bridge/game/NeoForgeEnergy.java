package kubers.bridge.game;

import net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext;
import net.fabricmc.fabric.impl.transfer.transaction.NeoTransactions;
import net.neoforged.neoforge.transfer.energy.EnergyHandler;
import team.reborn.energy.api.EnergyStorage;

/** A NeoForge machine's energy, for Fabric's to use. */
record NeoForgeEnergy(EnergyHandler handler) implements EnergyStorage {
    @Override
    public long insert(long amount, TransactionContext transaction) {
        return handler.insert(whole(amount), NeoTransactions.unwrapContext(transaction));
    }

    @Override
    public long extract(long amount, TransactionContext transaction) {
        return handler.extract(whole(amount), NeoTransactions.unwrapContext(transaction));
    }

    @Override
    public long getAmount() {
        return handler.getAmountAsLong();
    }

    @Override
    public long getCapacity() {
        return handler.getCapacityAsLong();
    }

    /** NeoForge moves no more than this at once. */
    private static int whole(long amount) {
        return (int) Math.min(amount, Integer.MAX_VALUE);
    }
}
