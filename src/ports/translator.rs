use std::collections::HashMap;

use crate::domain::Locale;

pub trait Translator: Send + Sync {
    fn translate(&self, locale: Locale, key: &str, args: &[(&str, String)]) -> String;

    fn dictionary(&self, locale: Locale) -> HashMap<String, String>;
}
