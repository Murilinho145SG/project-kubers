package net.fabricmc.loader.impl.util;

import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandleProxies;
import java.lang.invoke.MethodHandles;
import java.lang.reflect.Constructor;
import java.lang.reflect.Executable;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.List;
import net.fabricmc.loader.api.LanguageAdapter;
import net.fabricmc.loader.api.LanguageAdapterException;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.impl.FabricLoaderImpl;

/**
 * Makes sense of {@code some.Class}, {@code some.Class::field} and {@code some.Class::method}.
 *
 * <p>Fabric's own API looks for it under this very name.
 */
public final class DefaultLanguageAdapter implements LanguageAdapter {
    /** The one there is. */
    public static final DefaultLanguageAdapter INSTANCE = new DefaultLanguageAdapter();

    private DefaultLanguageAdapter() {}

    @Override
    public <T> T create(ModContainer mod, String value, Class<T> type) throws LanguageAdapterException {
        String[] parts = value.split("::");
        if (parts.length > 2) {
            throw new LanguageAdapterException("Invalid handle format: " + value);
        }
        try {
            Class<?> owner = Class.forName(parts[0], true, FabricLoaderImpl.INSTANCE.loader());
            return parts.length == 1 ? make(owner, type) : member(owner, parts[1], value, type);
        } catch (LanguageAdapterException error) {
            throw error;
        } catch (Exception error) {
            throw new LanguageAdapterException(error);
        }
    }

    private static <T> T make(Class<?> owner, Class<T> type) throws Exception {
        if (!type.isAssignableFrom(owner)) {
            throw new LanguageAdapterException(
                    "Class " + owner.getName() + " cannot be cast to " + type.getName() + "!");
        }
        return type.cast(owner.getDeclaredConstructor().newInstance());
    }

    private static <T> T member(Class<?> owner, String name, String value, Class<T> type) throws Exception {
        List<Executable> methods = new ArrayList<>();
        for (Method method : owner.getDeclaredMethods()) {
            if (method.getName().equals(name)) {
                methods.add(method);
            }
        }
        if (name.equals("<init>")) {
            methods.addAll(List.of(owner.getDeclaredConstructors()));
        }
        for (Field field : owner.getDeclaredFields()) {
            if (field.getName().equals(name)) {
                if (!methods.isEmpty()) {
                    throw new LanguageAdapterException("Ambiguous " + value + " - refers to both field and method!");
                }
                return field(field, value, type);
            }
        }
        if (methods.size() != 1) {
            throw new LanguageAdapterException(
                    methods.isEmpty()
                            ? "Could not find " + value + "!"
                            : "Found multiple method entries of name " + value + "!");
        }
        if (!type.isInterface()) {
            throw new LanguageAdapterException(
                    "Cannot proxy method " + value + " to non-interface type " + type.getName() + "!");
        }
        return MethodHandleProxies.asInterfaceInstance(type, handle(owner, methods.getFirst()));
    }

    private static <T> T field(Field field, String value, Class<T> type) throws Exception {
        if (!Modifier.isStatic(field.getModifiers())) {
            throw new LanguageAdapterException("Field " + value + " must be static!");
        }
        if (!type.isAssignableFrom(field.getType())) {
            throw new LanguageAdapterException("Field " + value + " cannot be cast to " + type.getName() + "!");
        }
        return type.cast(field.get(null));
    }

    private static MethodHandle handle(Class<?> owner, Executable executable) throws Exception {
        MethodHandles.Lookup lookup = MethodHandles.lookup();
        if (executable instanceof Constructor<?> constructor) {
            return lookup.unreflectConstructor(constructor);
        }
        Method method = (Method) executable;
        MethodHandle handle = lookup.unreflect(method);
        return Modifier.isStatic(method.getModifiers())
                ? handle
                : handle.bindTo(owner.getDeclaredConstructor().newInstance());
    }
}
