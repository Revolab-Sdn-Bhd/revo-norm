//! shared — port of revo_norm/shared_features.py + the shared-feature
//! entity types from entity_extractor.py (milestone 3).
//!
//! Two surfaces:
//!   1. Text passes that run BEFORE the language normalizer:
//!      measurements (distance/volume/weight/duration/area).
//!   2. Entity types with spoken converters: TEMPERATURE, FRACTION,
//!      X_KALI, HIJRI, HARI_BULAN, IC (extracted like milestone-2 types).

use fancy_regex::Regex;
use std::sync::LazyLock;

use crate::langpack::get_pack;

/// Language-aware cardinal dispatch.
fn cardinal_for(n: u128, language: &str) -> String {
    match language {
        "id" => crate::num2word::to_cardinal_id(n),
        "en" => crate::num2word_en::to_cardinal_en(n),
        _ => crate::num2word::to_cardinal(n),
    }
}


// --- measurement patterns (shared_features.py) ----------------------------
static RE_DISTANCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(-?\d+(?:[\.,]\d+)?)\s*(km|m|cm|mm|ft|in|yd|mi|batu|kaki|inci)\b").unwrap()
});
static RE_VOLUME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(-?\d+(?:[\.,]\d+)?)\s*(ml|l|gal)\b").unwrap());
static RE_WEIGHT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(-?\d+(?:[\.,]\d+)?)\s*(kg|g|mg|lb|oz)\b").unwrap());
static RE_DURATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(\d+)\s*(jam|minit|saat|hours?|minutes?|seconds?)\b").unwrap()
});
static RE_AREA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(-?\d+(?:[\.,]\d+)?)\s*(sq\s+ft|sqft)\b").unwrap());

// --- shared-feature entity patterns (entity_extractor.py) -----------------
static RE_TEMPERATURE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?<![A-Za-z0-9_])(-?\d+(?:[\.,]\d+)?)\s*(?:°)?([CFK])(?![A-Za-z0-9_])").unwrap()
});
static RE_FRACTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<![\d/])(\d+)\s*/\s*(\d+)(?![/\d])").unwrap());
static RE_X_KALI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d+)\s*[xX]\b").unwrap());
static RE_IC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(\d{6})-?(\d{2})-?(\d{4})\b").unwrap());
static RE_HARI_BULAN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([1-9]|[12]\d|3[01])\s*[Hh][Bb]\b").unwrap());
static RE_HIJRI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(\d{3,4})\s*[Hh]\b").unwrap());



/// Language-aware digit speaker from the pack.
/// Measurements pass — before the language normalizer so "5km" never
/// becomes "lima K M". Values spoken via the malay cardinal engine (ms
/// milestone); units via the pack tables.
pub fn normalize_measurements(text: &str, language: &str) -> String {
    let zh = matches!(language, "zh" | "zh_my");
    // Issue #81: a single digit 2-6 with a capital G is a mobile network
    // generation ("5G"), not grams — grams are written lowercase "g". Must
    // run before the weight table so it never sees "5G" as 5 grams.
    let text = if zh {
        text.to_string()
    } else {
        expand_mobile_generations(text, language)
    };
    // Issue #81: data rates ("100Mbps") and storage sizes ("1.5TB"). The
    // case-sensitive b/B split (bit/byte) only applies to latin text; id
    // keeps its own dotted-number conventions, so ms/en only.
    let text = if matches!(language, "ms" | "en") {
        normalize_data_units(&text, language)
    } else {
        text
    };
    let pack = get_pack(language);
    let speak = |v: &str| -> String {
        let cleaned = v.replace(',', ".");
        if let Ok(n) = cleaned.parse::<u128>() {
            cardinal_for(n, language)
        } else if let Ok(f) = cleaned.parse::<f64>() {
            // decimals: whole koma digits
            let s = format!("{f}");
            if let Some((w, frac)) = s.split_once('.') {
                let digits: String = frac.chars().map(|d| cardinal_for(d.to_digit(10).unwrap_or(0) as u128, language)).collect::<Vec<_>>().join(" ");
                return format!("{} perpuluhan {digits}", cardinal_for(w.parse().unwrap_or(0), language));
            }
            cardinal_for(f as u128, language)
        } else {
            v.to_string()
        }
    };

    let sub_units = |re: &Regex, table: &std::collections::HashMap<String, String>, out: String| -> String {
        let zh = matches!(language, "zh" | "zh_my");
        re.replace_all(&out, move |c: &fancy_regex::Captures<str>| {
            let unit = c.get(2).map(|m| m.as_str().to_lowercase()).unwrap_or_default();
            match table.get(&unit) {
                Some(spoken) => {
                    let value = c.get(1).map(|m| m.as_str()).unwrap_or("0");
                    if zh {
                        let v = value.replace(',', ".");
                        if let Some((w, f)) = v.split_once('.') {
                            let dec: String = f.chars()
                                .map(|d| crate::normalize_zh::to_cardinal_zh(d.to_digit(10).unwrap_or(0) as u128))
                                .collect();
                            format!(
                                "{}点{dec}{spoken}",
                                crate::normalize_zh::to_cardinal_zh(w.parse().unwrap_or(0))
                            )
                        } else {
                            format!("{}{spoken}", crate::normalize_zh::to_cardinal_zh(v.parse().unwrap_or(0)))
                        }
                    } else {
                        format!("{} {spoken}", speak(value))
                    }
                }
                None => c.get(0).map(|m| m.as_str().to_string()).unwrap_or_default(),
            }
        })
        .into_owned()
    };

    let out = sub_units(&RE_DISTANCE, &pack.distance_units, text);
    let out = sub_units(&RE_VOLUME, &pack.volume_units, out);
    let out = sub_units(&RE_WEIGHT, &pack.weight_units, out);
    let out = sub_units(&RE_DURATION, &pack.duration_units, out);
    sub_units(&RE_AREA, &pack.area_units, out)
}

// --- mobile generations + data units (issue #81) ----------------------------

/// One generation token, or several joined by slashes as a list:
/// "data 5G" -> "data lima G", "5G/4G" -> "lima G, empat G". Capital G only,
/// with at most one space before it; lowercase "5g" stays a weight for the
/// unit table.
static RE_GEN_RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<![A-Za-z0-9])[2-6] ?G(?:/[2-6] ?G)*(?![A-Za-z0-9])").unwrap());

pub fn expand_mobile_generations(text: &str, language: &str) -> String {
    RE_GEN_RUN
        .replace_all(text, |c: &fancy_regex::Captures<str>| {
            c[0]
                .split('/')
                .map(|tok| {
                    let digit = tok.as_bytes()[0] - b'0';
                    format!("{} G", cardinal_for(digit as u128, language))
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
        .into_owned()
}

/// Value for a data unit: integers as cardinals, decimals as
/// "satu perpuluhan lima" / "one point five".
fn speak_data_value(value: &str, language: &str) -> String {
    let cleaned = value.replace(',', ".");
    if let Some((whole, frac)) = cleaned.split_once('.') {
        let joiner = if language == "en" { "point" } else { "perpuluhan" };
        let digits = frac
            .chars()
            .map(|d| cardinal_for(d.to_digit(10).unwrap_or(0) as u128, language))
            .collect::<Vec<_>>()
            .join(" ");
        return format!(
            "{} {joiner} {digits}",
            cardinal_for(whole.parse().unwrap_or(0), language)
        );
    }
    cardinal_for(cleaned.parse().unwrap_or(0), language)
}

/// Case-sensitive data units: lowercase b is bits, capital B is bytes.
/// "Mbps" -> "megabit sesaat" / "megabits per second"; "TB" ->
/// "terabyte" / "terabytes". Longest alternatives first.
static RE_DATA_UNIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?<![A-Za-z0-9])(\d+(?:[.,]\d+)?) ?(kbps|Kbps|kb/s|Mbps|mbps|mb/s|Gbps|gbps|gb/s|Tbps|tbps|tb/s|KB/s|kB/s|MB/s|mB/s|GB/s|gB/s|TB/s|tB/s|KB|kB|MB|GB|TB)(?![A-Za-z0-9/])",
    )
    .unwrap()
});

fn data_unit_words(unit: &str, language: &str) -> String {
    let prefix = match unit.as_bytes()[0] {
        b'k' | b'K' => "kilo",
        b'm' | b'M' => "mega",
        b'g' | b'G' => "giga",
        _ => "tera",
    };
    let (noun, per_second) = match &unit[1..] {
        "bps" | "b/s" => ("bit", true),
        "B/s" => ("byte", true),
        _ => ("byte", false),
    };
    match (language, per_second) {
        ("en", true) => format!("{prefix}{noun}s per second"),
        ("en", false) => format!("{prefix}{noun}s"),
        (_, true) => format!("{prefix}{noun} sesaat"),
        (_, false) => format!("{prefix}{noun}"),
    }
}

pub fn normalize_data_units(text: &str, language: &str) -> String {
    RE_DATA_UNIT
        .replace_all(text, |c: &fancy_regex::Captures<str>| {
            format!(
                "{} {}",
                speak_data_value(&c[1], language),
                data_unit_words(&c[2], language)
            )
        })
        .into_owned()
}

// --- spoken converters for shared-feature entities -------------------------

pub fn spoken_temperature(text: &str, language: &str) -> String {
    let pack = get_pack(language);
    if let Ok(Some(c)) = RE_TEMPERATURE.captures(text) {
        let value = c.get(1).map(|m| m.as_str()).unwrap_or("0").replace(',', ".");
        let unit = c.get(2).map(|m| m.as_str().to_lowercase()).unwrap_or_default();
        if let Some(spoken) = pack.temperature_units.get(&unit) {
            let zh = matches!(language, "zh" | "zh_my");
            if let Some((w, frac)) = value.split_once('.') {
                if zh {
                    let digits: String = frac.chars().map(|d| crate::normalize_zh::to_cardinal_zh(d.to_digit(10).unwrap_or(0) as u128)).collect();
                    return format!("{}点{digits}{spoken}", crate::normalize_zh::to_cardinal_zh(w.parse().unwrap_or(0)));
                }
                let digits: String = frac.chars().map(|d| cardinal_for(d.to_digit(10).unwrap_or(0) as u128, language)).collect::<Vec<_>>().join(" ");
                return format!("{} perpuluhan {digits} {spoken}", cardinal_for(w.parse().unwrap_or(0), language));
            }
            if zh {
                return format!("{}{spoken}", crate::normalize_zh::to_cardinal_zh(value.parse().unwrap_or(0)));
            }
            return format!("{} {spoken}", cardinal_for(value.parse().unwrap_or(0), language));
        }
    }
    text.to_string()
}

/// "24/7" is the always-on idiom, not twenty-four sevenths (issue #81):
/// "dua puluh empat tujuh" / "twenty four seven" — spaces, not the
/// cardinal engine's hyphens.
static RE_ALWAYS_ON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^24\s*/\s*7$").unwrap());

pub fn spoken_fraction(text: &str, language: &str) -> String {
    if !matches!(language, "zh" | "zh_my") && RE_ALWAYS_ON.is_match(text.trim()).unwrap_or(false) {
        let say = |n: u128| cardinal_for(n, language).replace('-', " ");
        return format!("{} {}", say(24), say(7));
    }
    if let Ok(Some(c)) = RE_FRACTION.captures(text) {
        let n = c.get(1).map(|m| m.as_str()).unwrap_or("0");
        let d = c.get(2).map(|m| m.as_str()).unwrap_or("0");
        if matches!(language, "zh" | "zh_my") {
            // zh: denominator + 分之 + numerator, joined without spaces
            return format!(
                "{}分之{}",
                crate::normalize_zh::to_cardinal_zh(d.parse().unwrap_or(0)),
                crate::normalize_zh::to_cardinal_zh(n.parse().unwrap_or(0))
            );
        }
        let pack = get_pack(language);
        return format!("{} {} {}", cardinal_for(n.parse().unwrap_or(0), language), pack.fraction_word, cardinal_for(d.parse().unwrap_or(0), language));
    }
    text.to_string()
}

pub fn spoken_x_kali(text: &str, language: &str) -> String {
    if let Ok(Some(c)) = RE_X_KALI.captures(text) {
        let n = c.get(1).map(|m| m.as_str()).unwrap_or("0");
        if matches!(language, "zh" | "zh_my") {
            let n_word = crate::normalize_zh::to_cardinal_zh(n.parse().unwrap_or(0));
            if n_word == "二" {
                return "两次".to_string();
            }
            return format!("{n_word}次");
        }
        let pack = get_pack(language);
        return format!("{} {}", cardinal_for(n.parse().unwrap_or(0), language), pack.times_word);
    }
    text.to_string()
}

pub fn spoken_hari_bulan(text: &str, language: &str) -> String {
    if let Ok(Some(c)) = RE_HARI_BULAN.captures(text) {
        let day = c.get(1).map(|m| m.as_str()).unwrap_or("0");
        return format!("{} hari bulan", cardinal_for(day.parse().unwrap_or(0), language));
    }
    text.to_string()
}

pub fn spoken_hijri(text: &str, language: &str) -> String {
    let pack = get_pack(language);
    if let Ok(Some(c)) = RE_HIJRI.captures(text) {
        let year = c.get(1).map(|m| m.as_str()).unwrap_or("0");
        let digits: String = year
            .chars()
            .map(|d| pack.speak_digit(d))
            .collect::<Vec<_>>()
            .join(" ");
        let pack2 = get_pack(language);
        return format!("{digits} {}", pack2.hijri_suffix);
    }
    text.to_string()
}

/// Patterns for the shared-feature entity types, exposed for the entity
/// module's extraction loop (python pattern order: after DATE/TIME come
/// TEMPERATURE, FRACTION, X_KALI, IC, HARI_BULAN, HIJRI).
pub fn shared_pattern(tag: &str) -> Option<&'static Regex> {
    Some(match tag {
        "TEMPERATURE" => &RE_TEMPERATURE,
        "FRACTION" => &RE_FRACTION,
        "X_KALI" => &RE_X_KALI,
        "IC" => &RE_IC,
        "HARI_BULAN" => &RE_HARI_BULAN,
        "HIJRI" => &RE_HIJRI,
        _ => return None,
    })
}

pub fn shared_spoken(tag: &str, text: &str, language: &str) -> Option<String> {
    Some(match tag {
        "TEMPERATURE" => spoken_temperature(text, language),
        "FRACTION" => spoken_fraction(text, language),
        "X_KALI" => spoken_x_kali(text, language),
        "IC" => crate::digit_groups::speak_ic(text, language),
        "HARI_BULAN" => spoken_hari_bulan(text, language),
        "HIJRI" => spoken_hijri(text, language),
        _ => return None,
    })
}

#[cfg(test)]
mod issue81_tests {
    use super::{expand_mobile_generations, normalize_data_units, spoken_fraction};

    #[test]
    fn digit_capital_g_is_a_generation_not_grams() {
        assert_eq!(expand_mobile_generations("data 5G", "ms"), "data lima G");
        assert_eq!(expand_mobile_generations("5 G", "ms"), "lima G");
        assert_eq!(expand_mobile_generations("data 5G", "en"), "data five G");
        assert_eq!(expand_mobile_generations("5G/4G", "ms"), "lima G, empat G");
        assert_eq!(expand_mobile_generations("5G/4G", "en"), "five G, four G");
        for t in ["data 5g", "100Mbps", "64GB", "1.5GB"] {
            assert_eq!(expand_mobile_generations(t, "ms"), t);
        }
    }

    #[test]
    fn data_rates_and_sizes_speak() {
        assert_eq!(normalize_data_units("100Mbps", "ms"), "seratus megabit sesaat");
        assert_eq!(normalize_data_units("100Mbps", "en"), "one hundred megabits per second");
        assert_eq!(normalize_data_units("1.5TB", "ms"), "satu perpuluhan lima terabyte");
        assert_eq!(normalize_data_units("1.5TB", "en"), "one point five terabytes");
        assert_eq!(normalize_data_units("20MB/s", "en"), "twenty megabytes per second");
        assert_eq!(normalize_data_units("5 GB", "en"), "five gigabytes");
        for t in ["100km", "2kg", "RM45"] {
            assert_eq!(normalize_data_units(t, "en"), t);
        }
    }

    #[test]
    fn twenty_four_seven_is_the_idiom() {
        assert_eq!(spoken_fraction("24/7", "ms"), "dua puluh empat tujuh");
        assert_eq!(spoken_fraction("24/7", "en"), "twenty four seven");
    }

    #[test]
    fn real_fractions_stay_fractions() {
        assert_eq!(spoken_fraction("3/4", "ms"), "tiga per empat");
        assert_eq!(spoken_fraction("3/4", "en"), "three over four");
    }
}
