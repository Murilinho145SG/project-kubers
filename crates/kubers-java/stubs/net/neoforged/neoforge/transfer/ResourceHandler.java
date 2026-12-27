package net.neoforged.neoforge.transfer;

import net.neoforged.neoforge.transfer.resource.Resource;
import net.neoforged.neoforge.transfer.transaction.TransactionContext;

public interface ResourceHandler<T extends Resource> {
    default int extract(T resource, int count, TransactionContext transaction) {
        return 0;
    }

    default int size() {
        return 0;
    }

    default T getResource(int number) {
        return null;
    }

    default long getAmountAsLong(int number) {
        return 0;
    }

    default int getAmountAsInt(int number) {
        return 0;
    }

    default long getCapacityAsLong(int number, T what) {
        return 0;
    }

    default boolean isValid(int number, T what) {
        return false;
    }

    default int insert(int number, T what, int number2, TransactionContext transactionContext) {
        return 0;
    }

    default int extract(int number, T what, int number2, TransactionContext transactionContext) {
        return 0;
    }

    default int insert(T what, int number, TransactionContext transactionContext) {
        return 0;
    }
}
