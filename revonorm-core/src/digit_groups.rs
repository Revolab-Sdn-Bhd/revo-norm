//! digit_groups — one grouping rule for every spoken digit readout (account,
//! card, phone, IC): digits are spoken one by one, with a comma between
//! groups so TTS pauses there ("1234-5678" -> "satu dua tiga empat, ...").

use fancy_regex::Regex;
use std::sync::LazyLock;

use crate::langpack::get_pack;

/// Fewer digits than this is not a readout (ranges, postcodes, "03-8888").
const MIN_READOUT_DIGITS: usize = 7;

/// Three alternatives: dashed groups (a dashed pair may carry one
/// space-separated tail, "1234-5678 9012"), a 4x4 spaced card number, and a
/// long undashed run. The guards skip decimals, fractions, percentages,
/// comma-grouped numbers, placeholders and alphanumeric codes.
static RE_READOUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?<![\w.,/:+-])(?:\+?\d+(?:-\d+){2,}|\+?\d+-\d+(?: \d{3,4})?|\d{4}(?: \d{4}){3}|\d{7,})(?![\w%]|[-./:,]\d)",
    )
    .unwrap()
});
static RE_DASHED_DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\d{1,2}-\d{1,2}-(?:\d{2}|\d{4})|\d{4}-\d{1,2}-\d{1,2})$").unwrap()
});

/// Seven or more digits already written as words, with nothing but spaces
/// between them ("sembilan kosong kosong satu ..."), as LLMs often send them.
static RE_SPELLED: LazyLock<Regex> = LazyLock::new(|| {
    let word = r"(?:kosong|sifar|nol|satu|dua|tiga|empat|lima|enam|tujuh|lapan|delapan|sembilan|zero|one|two|three|four|five|six|seven|eight|nine|[零一二三四五六七八九])";
    Regex::new(&format!(r"(?i)(?<![\w-]){word}(?: +{word}){{6,}}(?![\w-])")).unwrap()
});
/// A run after a decimal word is a fraction ("tiga perpuluhan satu empat ...").
static RE_AFTER_DECIMAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:\b(?:perpuluhan|koma|point)|点) *$").unwrap());

fn spelled_digit(word: &str) -> char {
    match word.to_lowercase().as_str() {
        "satu" | "one" | "一" => '1',
        "dua" | "two" | "二" => '2',
        "tiga" | "three" | "三" => '3',
        "empat" | "four" | "四" => '4',
        "lima" | "five" | "五" => '5',
        "enam" | "six" | "六" => '6',
        "tujuh" | "seven" | "七" => '7',
        "lapan" | "delapan" | "eight" | "八" => '8',
        "sembilan" | "nine" | "九" => '9',
        _ => '0',
    }
}

/// Group spelled-out digits exactly as the same number in figures would be,
/// keeping the words as written.
fn group_spelled(text: &str) -> String {
    RE_SPELLED
        .replace_all(text, |c: &fancy_regex::Captures<str>| {
            let before = c.get(0).map_or("", |m| &text[..m.start()]);
            if RE_AFTER_DECIMAL.is_match(before).unwrap_or(false) {
                return c[0].to_string();
            }
            let words: Vec<&str> = c[0].split_whitespace().collect();
            let digits: String = words.iter().map(|w| spelled_digit(w)).collect();
            let is_phone = crate::entities::RE_PHONE
                .find(&digits)
                .ok()
                .flatten()
                .is_some_and(|m| m.as_str().len() == digits.len());
            let groups = if is_phone {
                phone_groups(&digits)
            } else if digits.len() == 12 {
                split_sizes(&digits, &[6, 2])
            } else {
                split_even(&digits)
            };
            let mut rest = words.as_slice();
            groups
                .iter()
                .map(|g| {
                    let (head, tail) = rest.split_at(g.len());
                    rest = tail;
                    head.join(" ")
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
        .into_owned()
}

/// Even groups of at most four digits, larger first: 7 -> 4-3, 10 -> 4-3-3.
fn split_even(digits: &str) -> Vec<&str> {
    let count = digits.len().div_ceil(4).max(1);
    let (size, extra) = (digits.len() / count, digits.len() % count);
    let mut rest = digits;
    (0..count)
        .map(|i| {
            let (head, tail) = rest.split_at(size + usize::from(i < extra));
            rest = tail;
            head
        })
        .collect()
}

/// Speak digit groups: spaces inside a group, a comma between groups.
pub fn speak_groups(groups: &[&str], language: &str) -> String {
    let pack = get_pack(language);
    groups
        .iter()
        .map(|g| g.chars().map(|d| pack.speak_digit(d)).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Split `digits` at the given sizes; the remainder is the last group.
fn split_sizes<'a>(digits: &'a str, sizes: &[usize]) -> Vec<&'a str> {
    let mut rest = digits;
    let mut out = Vec::new();
    for &size in sizes {
        let (head, tail) = rest.split_at(size.min(rest.len()));
        out.push(head);
        rest = tail;
    }
    out.push(rest);
    out.retain(|g| !g.is_empty());
    out
}

fn only_digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// IC: always 6-2-4, however it was written.
pub fn speak_ic(text: &str, language: &str) -> String {
    speak_groups(&split_sizes(&only_digits(text), &[6, 2]), language)
}

/// Phone: prefix, middle, last four — the same however it was written.
pub fn speak_phone(text: &str, language: &str) -> String {
    speak_groups(&phone_groups(&only_digits(text)), language)
}

fn phone_groups(digits: &str) -> Vec<&str> {
    if digits.len() < MIN_READOUT_DIGITS {
        return vec![digits]; // 154xx short codes
    }
    let country = usize::from(digits.starts_with('6'));
    let prefix = country
        + match &digits[country..] {
            d if d.starts_with("01") => 3,
            d if d.starts_with('0') => 2,
            _ => 4, // 1300 / 1400 / 1800
        };
    let middle = digits.len().saturating_sub(prefix + 4);
    split_sizes(digits, &[prefix, middle])
}

/// Speak dashed, card-style and long undashed digit runs in groups. Written
/// groups are kept; an over-long one is split evenly. Digits already spelled
/// out as words get the same grouping.
pub fn expand_readouts(text: &str, language: &str) -> String {
    let zh = matches!(language, "zh" | "zh_my");
    let out = RE_READOUT
        .replace_all(text, |c: &fancy_regex::Captures<str>| {
            let raw = &c[0];
            let written: Vec<&str> = raw.trim_start_matches('+').split(['-', ' ']).collect();
            let total: usize = written.iter().map(|g| g.len()).sum();
            let is_year = |g: &&str| g.len() == 4 && ("1000"..="2099").contains(g);
            let skip = total < MIN_READOUT_DIGITS
                || RE_DASHED_DATE.is_match(raw).unwrap_or(false)
                || (written.len() == 2 && written.iter().all(is_year))
                // en speaks written dashes as "dash", which carries meaning:
                // its language pass keeps handling every dashed number
                || (language == "en" && raw.contains('-'))
                // zh reads undashed numbers as cardinals
                || (zh && written.len() == 1);
            if skip {
                return raw.to_string();
            }
            let groups: Vec<&str> = written
                .into_iter()
                .flat_map(|g| if g.len() < MIN_READOUT_DIGITS { vec![g] } else { split_even(g) })
                .collect();
            speak_groups(&groups, language)
        })
        .into_owned();
    group_spelled(&out)
}

#[cfg(test)]
mod tests {
    use super::{expand_readouts, speak_ic, speak_phone, split_even};

    #[test]
    fn even_split_never_leaves_a_stray_digit() {
        let sizes = |n: usize| split_even(&"1".repeat(n)).iter().map(|g| g.len()).collect::<Vec<_>>();
        assert_eq!(sizes(7), [4, 3]);
        assert_eq!(sizes(9), [3, 3, 3]);
        assert_eq!(sizes(10), [4, 3, 3]);
        assert_eq!(sizes(13), [4, 3, 3, 3]);
        assert_eq!(sizes(16), [4, 4, 4, 4]);
    }

    #[test]
    fn written_form_does_not_change_the_grouping() {
        let phone = "zero one two, three four five, six seven eight nine";
        for t in ["0123456789", "012-345 6789", "012-3456789"] {
            assert_eq!(speak_phone(t, "en"), phone);
        }
        assert_eq!(speak_ic("900101145678", "en"), speak_ic("900101-14-5678", "en"));
    }

    #[test]
    fn english_keeps_written_dashes() {
        for t in ["1234-5678-9012", "5000-10000"] {
            assert_eq!(expand_readouts(t, "en"), t);
        }
        assert_eq!(
            expand_readouts("4111 1111 1111 1111", "en"),
            "four one one one, one one one one, one one one one, one one one one"
        );
        assert_eq!(expand_readouts("7012345", "en"), "seven zero one two, three four five");
    }

    #[test]
    fn non_readouts_pass_through() {
        for t in [
            "15-08-2025", "2025-08-15", "2020-2025", "3-10", "03-8888", "43000",
            "1234567.89", "1,234,567", "1234567%", "1234567/8", "A12-3456-7890",
            "satu dua tiga empat", "tiga perpuluhan satu empat satu lima sembilan dua enam",
            "satu dua tiga empat, lima enam tujuh lapan",
        ] {
            assert_eq!(expand_readouts(t, "ms"), t);
        }
    }
}
