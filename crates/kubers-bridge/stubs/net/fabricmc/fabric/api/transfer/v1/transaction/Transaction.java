package net.fabricmc.fabric.api.transfer.v1.transaction;

public interface Transaction extends AutoCloseable, TransactionContext {
    void commit();
    @Override void close();
}
