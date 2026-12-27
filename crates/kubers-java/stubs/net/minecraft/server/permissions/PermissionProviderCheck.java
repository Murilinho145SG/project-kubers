package net.minecraft.server.permissions;

import java.util.function.Predicate;

public record PermissionProviderCheck<T extends PermissionSetSupplier>(PermissionCheck check) implements Predicate<T> {
    @Override
    public boolean test(T asked) {
        return false;
    }
}
