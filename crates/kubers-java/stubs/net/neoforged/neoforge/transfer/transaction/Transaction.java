package net.neoforged.neoforge.transfer.transaction;

public final class Transaction implements AutoCloseable, TransactionContext {
    public static Transaction openRoot() {
        return null;
    }

    public void commit() {}

    @Override
    public void close() {}
}
