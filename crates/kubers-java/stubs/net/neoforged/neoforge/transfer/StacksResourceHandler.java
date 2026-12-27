package net.neoforged.neoforge.transfer;

import net.minecraft.core.NonNullList;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;
import net.neoforged.neoforge.transfer.resource.Resource;
import net.neoforged.neoforge.transfer.transaction.TransactionContext;

public abstract class StacksResourceHandler<S, T extends Resource> implements ResourceHandler<T> {
    public void set(int number, T what, int number2) {}

    public boolean isValid(int number, T what) {
        return false;
    }

    protected abstract int getCapacity(int number, T what);

    protected void onContentsChanged(int number, S what) {}

    protected NonNullList<S> stacks;

    protected void setStacks(NonNullList<S> nonNullList) {}

    public void serialize(ValueOutput valueOutput) {}

    public void deserialize(ValueInput valueInput) {}

    public int size() {
        return 0;
    }

    public T getResource(int number) {
        return null;
    }

    public int insert(int number, T what, int number2, TransactionContext transactionContext) {
        return 0;
    }

    public int extract(int number, T what, int number2, TransactionContext transactionContext) {
        return 0;
    }

    public long getAmountAsLong(int number) {
        return 0;
    }

    public long getCapacityAsLong(int number, T what) {
        return 0;
    }
}
