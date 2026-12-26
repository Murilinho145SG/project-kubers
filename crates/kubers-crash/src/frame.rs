//! One line of a stack trace, with what NeoForge adds to it.

/// A method being run when the error happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Frame {
    /// The class, with dots.
    pub(crate) class: String,
    pub(crate) method: String,
    /// The Java module, which NeoForge names after the mod.
    pub(crate) module: Option<String>,
    /// The mods NeoForge says have changed the class.
    pub(crate) changed_by: Vec<String>,
}

impl Frame {
    /// Reads a line such as
    /// `at TRANSFORMER/create@6.0.8/com.simibubi.create.Create.init(Create.java:9) ~[…] {…}`.
    pub(crate) fn parse(line: &str) -> Option<Self> {
        let (path, rest) = line.trim().strip_prefix("at ")?.split_once('(')?;
        // Lambdas have a slash of their own: `Create$$Lambda/0x01.run`.
        let (path, method) = match path.split_once("$$Lambda/") {
            Some((class, _)) => (class, "lambda"),
            None => path.rsplit_once('.')?,
        };
        let (prefix, class) = path.rsplit_once('/').unwrap_or(("", path));
        let module = prefix
            .rsplit('/')
            .next()
            .filter(|module| !module.is_empty());
        Some(Self {
            class: class.to_owned(),
            method: method.to_owned(),
            module: module.map(|module| {
                module
                    .split_once('@')
                    .map_or(module, |(name, _)| name)
                    .to_owned()
            }),
            changed_by: rest
                .split(" from mod ")
                .skip(1)
                .filter_map(|after| after.split([',', '}', ' ']).next())
                .map(str::to_owned)
                .collect(),
        })
    }

    /// The mod a method was added to the class by. Mixin names those
    /// `handler$bjb000$omegaconfig$onReturn`.
    pub(crate) fn added_by(&self) -> Option<&str> {
        let mut parts = self.method.split('$');
        let (_kind, unique, by) = (parts.next()?, parts.next()?, parts.next()?);
        let is_unique = unique.len() == 6
            && unique[..3].bytes().all(|byte| byte.is_ascii_lowercase())
            && unique[3..].bytes().all(|byte| byte.is_ascii_hexdigit());
        (is_unique && parts.next().is_some()).then_some(by)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neoforge_frames_name_the_module_and_who_changed_the_class() {
        let frame = Frame::parse(
            "\tat TRANSFORMER/minecraft@1.21.1/net.minecraft.client.main.Main.main(Main.java:214) \
             ~[client.jar%23669!/:?] {re:mixin,pl:mixin:APP:a.mixins.json:MainMixin from mod a_mod,\
             pl:mixin:APP:b.mixins.json:client.MainMixin from mod b_mod,pl:mixin:A}",
        )
        .unwrap();
        assert_eq!(frame.class, "net.minecraft.client.main.Main");
        assert_eq!(frame.method, "main");
        assert_eq!(frame.module.as_deref(), Some("minecraft"));
        assert_eq!(frame.changed_by, ["a_mod", "b_mod"]);
    }

    #[test]
    fn plain_and_lambda_frames_are_read() {
        let plain = Frame::parse("at com.a.B$1.<init>(B.java:1)").unwrap();
        assert_eq!((plain.class.as_str(), plain.module), ("com.a.B$1", None));
        let lambda = Frame::parse("at m@1/com.a.B$$Lambda/0x0f.run(Unknown Source)").unwrap();
        assert_eq!(
            (lambda.class.as_str(), lambda.module.as_deref()),
            ("com.a.B", Some("m"))
        );
        assert_eq!(Frame::parse("... 12 more"), None);
    }

    #[test]
    fn methods_added_by_mixins_tell_their_mod() {
        let added_by = |method: &str| {
            let frame = Frame::parse(&format!("at a.B.{method}(B.java)")).unwrap();
            frame.added_by().map(str::to_owned)
        };
        assert_eq!(
            added_by("handler$bjb000$omegaconfig$onReturn").as_deref(),
            Some("omegaconfig")
        );
        assert_eq!(added_by("mixinextras$bridge$get$1"), None);
        assert_eq!(added_by("lambda$run$0"), None);
    }
}
