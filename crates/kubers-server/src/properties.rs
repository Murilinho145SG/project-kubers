//! Java's format for settings, as far as the game writes it.

/// The value of a setting, if it is there.
pub(crate) fn get<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    // Java goes by the last one.
    text.lines().rev().find_map(|line| value(line, name))
}

/// Gives the text with a setting changed or added.
pub(crate) fn set(text: &str, name: &str, to: &str) -> String {
    let others = text.lines().filter(|line| value(line, name).is_none());
    let ours = format!("{name}={to}");
    let lines: Vec<&str> = others.chain([ours.as_str()]).collect();
    lines.join("\n") + "\n"
}

fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let (found, value) = line.split_once('=')?;
    (found.trim() == name).then(|| value.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_setting_changes_and_the_others_stay() {
        let text = "#Minecraft\nmotd=a=b\nserver-ip=\nserver-ip-x=1\n";
        let changed = set(text, "server-ip", "127.0.0.1");
        assert_eq!(
            changed,
            "#Minecraft\nmotd=a=b\nserver-ip-x=1\nserver-ip=127.0.0.1\n"
        );
        assert_eq!(set(&changed, "server-ip", "127.0.0.1"), changed);
        assert_eq!(get(&changed, "server-ip"), Some("127.0.0.1"));
        assert_eq!(get(&changed, "motd"), Some("a=b"));
        assert_eq!(get(&changed, "online-mode"), None);
        assert_eq!(set("", "x", "1"), "x=1\n");
    }
}
