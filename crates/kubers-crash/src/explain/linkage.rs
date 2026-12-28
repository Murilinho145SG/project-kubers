//! Errors Java throws when code asks for something that is not there: the
//! mark of a missing library or of versions that do not match.

use crate::throwable::Throwable;

/// The class that was built with another version of what is missing, with
/// dots, where the error itself names it.
pub(crate) fn built_with_another(error: &Throwable) -> Option<String> {
    let is_so = error.short_kind() == "AbstractMethodError";
    let (class, _) = is_so.then(|| broken_promise(&error.message))??;
    Some(class.replace('/', "."))
}

/// Reads who lacks a method, and who asks for it:
///
/// ```text
/// Receiver class a.B$$Lambda/0x01 does not define or inherit an implementation of
/// the resolved method 'abstract void run()' of interface c.D.
/// ```
fn broken_promise(message: &str) -> Option<(&str, &str)> {
    let (class, after) = message
        .strip_prefix("Receiver class ")?
        .split_once(" does not define or inherit")?;
    let (_, by) = after.rsplit_once("' of ")?;
    // `interface c.D.` or `abstract class c.D.`
    let by = by.lines().next()?.trim().trim_end_matches('.');
    let class = class.split("$$Lambda").next()?;
    Some((class, by.rsplit(' ').next()?))
}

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
        "AbstractMethodError" => broken_promise(message)?.1,
        _ => return None,
    };
    let class = class.replace('/', ".");
    (class.contains('.') && !class.contains([' ', ':'])).then_some(class)
}
