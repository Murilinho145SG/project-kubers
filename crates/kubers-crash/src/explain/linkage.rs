//! Errors Java throws when code asks for something that is not there: the
//! mark of a missing library or of versions that do not match.

use crate::throwable::Throwable;

/// The class an error says is missing, or whose member is, with dots.
pub(crate) fn missing_class(error: &Throwable) -> Option<String> {
    let message = error.message.lines().next()?.trim();
    let class = match error.short_kind() {
        // The other form, "Could not initialize class", is about a class
        // that is there and failed earlier.
        "NoClassDefFoundError" | "ClassNotFoundException" => message,
        // 'void net.minecraft.Foo.bar(int)'
        "NoSuchMethodError" => {
            let signature = message.trim_matches('\'').split('(').next()?;
            signature.rsplit(' ').next()?.rsplit_once('.')?.0
        }
        // Class net.minecraft.Foo does not have member field 'int bar'
        "NoSuchFieldError" => message.strip_prefix("Class ")?.split(' ').next()?,
        _ => return None,
    };
    let class = class.replace('/', ".");
    (class.contains('.') && !class.contains([' ', ':'])).then_some(class)
}
