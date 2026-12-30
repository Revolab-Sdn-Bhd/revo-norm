//! English pack — mirrors revo_norm/langpack.py's "en" entry.


use crate::langpack::LanguagePack;

pub fn pack() -> &'static LanguagePack {
    static PACK: std::sync::LazyLock<LanguagePack> = std::sync::LazyLock::new(|| LanguagePack {
        code: "en",
        currency_names: Default::default(),
        symbol_words: [
            ('&', "and".to_string()),
            ('+', "plus".to_string()),
            ('=', "equals".to_string()),
            ('@', "at".to_string()),
            ('#', "hash".to_string()),
            ('*', String::new()), // dropped silently
            ('%', "percent".to_string()),
            ('$', "dollar".to_string()),
            ('©', "copyright".to_string()),
            ('®', "registered".to_string()),
            ('™', "trademark".to_string()),
            ('<', "less than".to_string()),
            ('>', "greater than".to_string()),
            ('|', "bar".to_string()),
            ('~', "tilde".to_string()),
            ('^', "caret".to_string()),
        ]
        .into_iter()
        .collect(),
        symbol_words_multi: [
            ("EUR", "euro".to_string()),
            ("GBP", "pound".to_string()),
        ]
        .into_iter()
        .collect(),
        digit_words: [
            ('0', "zero"),
            ('1', "one"),
            ('2', "two"),
            ('3', "three"),
            ('4', "four"),
            ('5', "five"),
            ('6', "six"),
            ('7', "seven"),
            ('8', "eight"),
            ('9', "nine"),
        ]
        .into_iter()
        .collect(),
        negative_word: "negative",
        month_names: [
            ("1", "January"),
            ("2", "February"),
            ("3", "March"),
            ("4", "April"),
            ("5", "May"),
            ("6", "June"),
            ("7", "July"),
            ("8", "August"),
            ("9", "September"),
            ("10", "October"),
            ("11", "November"),
            ("12", "December"),
        ]
        .into_iter()
        .collect(),
        // "!" kept: the pause it gives the voice is wanted (issue #81);
        // id/zh already kept it.
        drops_exclamation: false,
        distance_units: [
            ("km", "kilometers"), ("m", "meters"), ("cm", "centimeters"),
            ("mm", "millimeters"), ("ft", "feet"), ("in", "inches"),
            ("yd", "yards"), ("mi", "miles"), ("batu", "miles"),
            ("kaki", "feet"), ("inci", "inches"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        volume_units: [
            ("ml", "milliliters"), ("l", "liters"), ("gal", "gallons"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        weight_units: [
            ("kg", "kilograms"), ("g", "grams"), ("mg", "milligrams"),
            ("lb", "pounds"), ("oz", "ounces"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        duration_units: [
            ("jam", "hours"), ("minit", "minutes"), ("saat", "seconds"),
            ("hour", "hour"), ("hours", "hours"), ("minute", "minute"),
            ("minutes", "minutes"), ("second", "second"), ("seconds", "seconds"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        area_units: [
            ("sq ft", "square feet"), ("sqft", "square feet"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        temperature_units: [
            ("c", "celsius"), ("f", "fahrenheit"), ("k", "kelvin"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        fraction_word: "over",
        times_word: "times",
        hijri_suffix: "Hijri",
    });
    &PACK
}
