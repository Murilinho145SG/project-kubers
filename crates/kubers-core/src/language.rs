/// The languages kubers speaks to players in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// English.
    English,
    /// Brazilian Portuguese.
    Portuguese,
}

impl Language {
    /// The language of a locale such as `pt_BR.UTF-8`, English when there is
    /// no translation for it.
    #[must_use]
    pub fn from_locale(locale: &str) -> Self {
        if locale.starts_with("pt") {
            Self::Portuguese
        } else {
            Self::English
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_without_a_translation_get_english() {
        assert_eq!(Language::from_locale("pt_BR.UTF-8"), Language::Portuguese);
        assert_eq!(Language::from_locale("de_DE"), Language::English);
    }
}
