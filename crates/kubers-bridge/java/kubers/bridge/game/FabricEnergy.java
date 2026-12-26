package kubers.bridge.game;

import net.fabricmc.fabric.api.transfer.v1.transaction.Transaction;
import net.fabricmc.fabric.impl.transfer.transaction.NeoTransactions;
import net.neoforged.neoforge.transfer.energy.EnergyHandler;
import net.neoforged.neoforge.transfer.transaction.TransactionContext;
import team.reborn.energy.api.EnergyStorage;

/** A Fabric machine's energy, for NeoForge's to use. */
record FabricEnergy(EnergyStorage storage) implements EnergyHandler {
    @Override
    public long getAmountAsLong() {
        return storage.getAmount();
    }

    @Override
    public long getCapacityAsLong() {
        return storage.getCapacity();
    }

    @Override
    public int insert(int amount, TransactionContext transaction) {
        try (Transaction inner = NeoTransactions.openNested(transaction)) {
            // Never more than asked for, which fits.
            int moved = (int) storage.insert(amount, inner);
            inner.commit();
            return moved;
        }
    }

    @Override
    public int extract(int amount, TransactionContext transaction) {
        try (Transaction inner = NeoTransactions.openNested(transaction)) {
            int moved = (int) storage.extract(amount, inner);
            inner.commit();
            return moved;
        }
    }
}
