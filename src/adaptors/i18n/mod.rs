use std::collections::HashMap;

use include_dir::{include_dir, Dir};

use crate::domain::Locale;
use crate::ports::Translator;

static LOCALES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/assets/locales");

pub struct Catalog {
    messages: HashMap<Locale, HashMap<String, String>>,
    fallback: Locale,
}

impl Catalog {
    pub fn load() -> Self {
        let mut messages = HashMap::new();

        for file in LOCALES.files() {
            let Some(code) = file.path().file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            let Some(locale) = Locale::from_code(code) else {
                continue;
            };
            let content = file.contents_utf8().unwrap_or_else(|| {
                panic!("locale file {} is not valid UTF-8", file.path().display())
            });
            let table: HashMap<String, String> = toml::from_str(content).unwrap_or_else(|error| {
                panic!("failed to parse {}: {error}", file.path().display())
            });

            messages.insert(locale, table);
        }

        Self {
            messages,
            fallback: Locale::default(),
        }
    }

    fn table(&self, locale: Locale) -> &HashMap<String, String> {
        self.messages
            .get(&locale)
            .or_else(|| self.messages.get(&self.fallback))
            .expect("default locale is missing")
    }
}

impl Translator for Catalog {
    fn translate(&self, locale: Locale, key: &str, args: &[(&str, String)]) -> String {
        let template = match self.table(locale).get(key) {
            Some(value) => value.as_str(),
            None => {
                tracing::warn!(%key, "missing translation");
                return key.to_string();
            }
        };

        interpolate(template, args)
    }

    fn dictionary(&self, locale: Locale) -> HashMap<String, String> {
        self.table(locale).clone()
    }
}

fn interpolate(template: &str, args: &[(&str, String)]) -> String {
    let mut result = template.to_string();

    for (name, value) in args {
        result = result.replace(&format!("{{{name}}}"), value);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_both_locales() {
        let catalog = Catalog::load();

        assert_eq!(
            catalog.translate(Locale::Ru, "intro.start", &[]),
            "Начать тест"
        );
        assert_eq!(
            catalog.translate(Locale::En, "intro.start", &[]),
            "Start test"
        );
    }

    #[test]
    fn interpolates_arguments() {
        let catalog = Catalog::load();
        let args = [("answered", "2".to_string()), ("total", "18".to_string())];

        assert_eq!(
            catalog.translate(Locale::En, "game.progress", &args),
            "Item 2 of 18"
        );
    }

    #[test]
    fn returns_key_when_translation_is_missing() {
        let catalog = Catalog::load();

        assert_eq!(
            catalog.translate(Locale::En, "missing.key", &[]),
            "missing.key"
        );
    }

    #[test]
    fn dictionaries_share_the_same_keys() {
        let catalog = Catalog::load();
        let mut ru: Vec<_> = catalog.dictionary(Locale::Ru).into_keys().collect();
        let mut en: Vec<_> = catalog.dictionary(Locale::En).into_keys().collect();

        ru.sort();
        en.sort();

        assert_eq!(ru, en);
    }
}
