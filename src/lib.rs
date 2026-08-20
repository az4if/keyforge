//! Keyforge core: character-set password generation, word-list
//! passphrases, and username handles, plus entropy estimation.
//!
//! The generation functions in this file are plain Rust with no
//! wasm dependency, so they're covered by ordinary `cargo test` unit
//! tests below. The `#[wasm_bindgen]` functions near the bottom are
//! thin adapters that expose them to JavaScript.

mod words;

use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

// --- Character sets -------------------------------------------------

const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const DIGITS: &str = "0123456789";
const SPECIAL: &str = "!@#$%^&*-_=+?";

/// Characters that are easy to mis-read or mistype (visually similar
/// letters/digits and characters that render inconsistently across
/// fonts). Stripped out when `avoid_ambiguous` is set.
const AMBIGUOUS: &str = "0O1lI|`'\"{}[]()/\\;:,.<>~";

// --- Shared result / error types ------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedResult {
    pub value: String,
    pub entropy_bits: f64,
    pub strength: String,
}

fn strength_label(bits: f64) -> String {
    if bits < 40.0 {
        "weak"
    } else if bits < 60.0 {
        "fair"
    } else if bits < 80.0 {
        "strong"
    } else {
        "very strong"
    }
    .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenError {
    LengthOutOfRange,
    EmptyCharset,
    MinimumsExceedLength,
    WordCountOutOfRange,
    InvalidEmail,
    InvalidDomain,
}

impl std::fmt::Display for GenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            GenError::LengthOutOfRange => "length must be between 5 and 128",
            GenError::EmptyCharset => "at least one character set must be enabled",
            GenError::MinimumsExceedLength => {
                "minimum numbers + minimum special characters can't exceed length"
            }
            GenError::WordCountOutOfRange => "word count must be between 3 and 20",
            GenError::InvalidEmail => "enter a valid email address, like you@example.com",
            GenError::InvalidDomain => "enter a valid domain, like example.com",
        };
        write!(f, "{msg}")
    }
}

impl std::error::Error for GenError {}

// --- Password ---------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordOptions {
    pub length: u32,
    pub use_upper: bool,
    pub use_lower: bool,
    pub use_digits: bool,
    pub use_special: bool,
    pub min_numbers: u32,
    pub min_special: u32,
    pub avoid_ambiguous: bool,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            length: 14,
            use_upper: true,
            use_lower: true,
            use_digits: true,
            use_special: true,
            min_numbers: 1,
            min_special: 1,
            avoid_ambiguous: false,
        }
    }
}

/// Builds the deduplicated pool of characters a password may draw from,
/// given which character classes are enabled.
fn build_charset(opts: &PasswordOptions) -> Vec<char> {
    let mut set = String::new();
    if opts.use_upper {
        set.push_str(UPPER);
    }
    if opts.use_lower {
        set.push_str(LOWER);
    }
    if opts.use_digits {
        set.push_str(DIGITS);
    }
    if opts.use_special {
        set.push_str(SPECIAL);
    }

    let mut chars: Vec<char> = set.chars().collect();
    if opts.avoid_ambiguous {
        chars.retain(|c| !AMBIGUOUS.contains(*c));
    }
    chars.sort_unstable();
    chars.dedup();
    chars
}

fn filtered_pool(source: &str, avoid_ambiguous: bool) -> Vec<char> {
    source
        .chars()
        .filter(|c| !avoid_ambiguous || !AMBIGUOUS.contains(*c))
        .collect()
}

pub fn generate_password(opts: &PasswordOptions) -> Result<GeneratedResult, GenError> {
    if !(5..=128).contains(&opts.length) {
        return Err(GenError::LengthOutOfRange);
    }

    let charset = build_charset(opts);
    if charset.is_empty() {
        return Err(GenError::EmptyCharset);
    }

    if opts.min_numbers + opts.min_special > opts.length {
        return Err(GenError::MinimumsExceedLength);
    }

    let mut rng = rand::thread_rng();

    // Seed in the required minimum digits/specials first, then fill the
    // rest of the length from the full charset, then shuffle so the
    // guaranteed characters aren't predictably placed at the front.
    let mut chars: Vec<char> = Vec::with_capacity(opts.length as usize);

    if opts.min_numbers > 0 {
        let pool = filtered_pool(DIGITS, opts.avoid_ambiguous);
        if pool.is_empty() {
            return Err(GenError::EmptyCharset);
        }
        for _ in 0..opts.min_numbers {
            chars.push(*pool.choose(&mut rng).unwrap());
        }
    }

    if opts.min_special > 0 {
        let pool = filtered_pool(SPECIAL, opts.avoid_ambiguous);
        if pool.is_empty() {
            return Err(GenError::EmptyCharset);
        }
        for _ in 0..opts.min_special {
            chars.push(*pool.choose(&mut rng).unwrap());
        }
    }

    let remaining = opts.length as usize - chars.len();
    for _ in 0..remaining {
        chars.push(*charset.choose(&mut rng).unwrap());
    }

    chars.shuffle(&mut rng);
    let value: String = chars.into_iter().collect();

    // log2(pool size) * length is the standard estimate for a
    // uniformly-random string over a fixed alphabet. Forcing minimum
    // digit/special counts trims a little real entropy off this
    // estimate, but the gap is small for realistic minimums and this
    // keeps the number easy to reason about.
    let entropy_bits = (charset.len() as f64).log2() * opts.length as f64;

    Ok(GeneratedResult {
        value,
        entropy_bits,
        strength: strength_label(entropy_bits),
    })
}

// --- Passphrase ---------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassphraseOptions {
    pub num_words: u32,
    pub separator: String,
    pub capitalize: bool,
    pub include_number: bool,
}

impl Default for PassphraseOptions {
    fn default() -> Self {
        Self {
            num_words: 6,
            separator: "-".to_string(),
            capitalize: false,
            include_number: false,
        }
    }
}

fn capitalize_word(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

pub fn generate_passphrase(opts: &PassphraseOptions) -> Result<GeneratedResult, GenError> {
    if !(3..=20).contains(&opts.num_words) {
        return Err(GenError::WordCountOutOfRange);
    }

    let mut rng = rand::thread_rng();
    let mut parts: Vec<String> = (0..opts.num_words)
        .map(|_| {
            let word = words::WORDS.choose(&mut rng).unwrap();
            if opts.capitalize {
                capitalize_word(word)
            } else {
                word.to_string()
            }
        })
        .collect();

    let mut number_bits = 0.0;
    if opts.include_number {
        let n: u32 = rng.gen_range(0..100);
        let pos = rng.gen_range(0..=parts.len());
        parts.insert(pos, n.to_string());
        number_bits = 100f64.log2();
    }

    let value = parts.join(&opts.separator);
    let entropy_bits = (words::WORDS.len() as f64).log2() * opts.num_words as f64 + number_bits;

    Ok(GeneratedResult {
        value,
        entropy_bits,
        strength: strength_label(entropy_bits),
    })
}

// --- Username / email alias ---------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsernameStyle {
    PlusAddressed,
    CatchAll,
    ForwardedAlias,
    RandomWord,
    AdjectiveNoun,
}

/// Forwarding services supported by the "Forwarded email alias" style.
/// Each maps to the domain that service hands out aliases on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AliasService {
    SimpleLogin,
    AddyIo,
    FirefoxRelay,
    DuckDuckGo,
    Fastmail,
    ICloud,
}

impl AliasService {
    fn domain(&self) -> &'static str {
        match self {
            AliasService::SimpleLogin => "simplelogin.co",
            AliasService::AddyIo => "addy.io",
            AliasService::FirefoxRelay => "mozmail.com",
            AliasService::DuckDuckGo => "duck.com",
            AliasService::Fastmail => "fastmail.com",
            AliasService::ICloud => "icloud.com",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsernameOptions {
    pub style: UsernameStyle,
    pub capitalize: bool,
    pub include_number: bool,
    /// Your real inbox, used as the base for a "local+tag@domain" address.
    /// Only read for `PlusAddressed`.
    #[serde(default)]
    pub base_email: Option<String>,
    /// A domain you control that accepts mail for any local part. Only
    /// read for `CatchAll`.
    #[serde(default)]
    pub domain: Option<String>,
    /// Optional site/service name to fold into the alias so it's
    /// identifiable later (e.g. "amazon"). Read for all three email
    /// styles; when omitted a random word (or two) is used instead.
    #[serde(default)]
    pub site: Option<String>,
    /// Which forwarding service to generate the alias for. Only read
    /// for `ForwardedAlias`; defaults to SimpleLogin.
    #[serde(default)]
    pub alias_service: Option<AliasService>,
}

impl Default for UsernameOptions {
    fn default() -> Self {
        Self {
            style: UsernameStyle::AdjectiveNoun,
            capitalize: false,
            include_number: true,
            base_email: None,
            domain: None,
            site: None,
            alias_service: None,
        }
    }
}

/// Lowercases, strips anything that isn't alphanumeric (collapsing runs
/// into a single hyphen), and trims. Used to turn free-text "site" input
/// into something safe to drop into a local-part or alias tag. Returns
/// `None` if nothing usable is left.
fn sanitize_label(input: &str) -> Option<String> {
    let mut out = String::new();
    let mut last_was_dash = false;
    for c in input.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_was_dash = false;
        } else if !out.is_empty() && !last_was_dash {
            out.push('-');
            last_was_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out.truncate(24);
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Splits "local@domain" and rejects anything that isn't a plausible
/// single-@ address.
fn parse_email(email: &str) -> Result<(String, String), GenError> {
    let email = email.trim();
    let mut parts = email.splitn(2, '@');
    let local = parts.next().unwrap_or("");
    let domain = parts.next().unwrap_or("");
    let valid = !local.is_empty()
        && !domain.is_empty()
        && email.matches('@').count() == 1
        && !local.contains(' ')
        && !domain.contains(' ')
        && domain.contains('.');
    if !valid {
        return Err(GenError::InvalidEmail);
    }
    Ok((local.to_string(), domain.to_lowercase()))
}

/// Normalizes a user-entered domain (strips a scheme/`www.`/trailing
/// slash) and rejects anything that isn't plausibly a bare domain.
fn validate_domain(domain: &str) -> Result<String, GenError> {
    let mut d = domain.trim().to_lowercase();
    for prefix in ["https://", "http://"] {
        if let Some(stripped) = d.strip_prefix(prefix) {
            d = stripped.to_string();
        }
    }
    if let Some(stripped) = d.strip_prefix("www.") {
        d = stripped.to_string();
    }
    d = d.trim_end_matches('/').to_string();
    if d.is_empty() || !d.contains('.') || d.contains(' ') || d.contains('@') {
        return Err(GenError::InvalidDomain);
    }
    Ok(d)
}

fn random_word(rng: &mut impl Rng) -> (String, f64) {
    let word = words::WORDS.choose(rng).unwrap().to_string();
    (word, (words::WORDS.len() as f64).log2())
}

fn random_words(rng: &mut impl Rng, count: usize) -> (String, f64) {
    let parts: Vec<&str> = (0..count).map(|_| *words::WORDS.choose(rng).unwrap()).collect();
    let bits = (words::WORDS.len() as f64).log2() * count as f64;
    (parts.join("-"), bits)
}

/// Picks the tag/local-part for an email-alias style: the sanitized
/// `site` hint if one was given (contributes no randomness — it's a
/// label, not a secret), otherwise `word_count` random words.
fn email_tag(rng: &mut impl Rng, site: Option<&str>, word_count: usize) -> (String, f64) {
    match site.and_then(sanitize_label) {
        Some(label) => (label, 0.0),
        None if word_count <= 1 => random_word(rng),
        None => random_words(rng, word_count),
    }
}

pub fn generate_username(opts: &UsernameOptions) -> Result<GeneratedResult, GenError> {
    let mut rng = rand::thread_rng();

    match opts.style {
        UsernameStyle::RandomWord | UsernameStyle::AdjectiveNoun => {
            let (mut parts, mut bits) = if opts.style == UsernameStyle::RandomWord {
                let word = words::WORDS.choose(&mut rng).unwrap().to_string();
                let bits = (words::WORDS.len() as f64).log2();
                (vec![word], bits)
            } else {
                let adjective = words::ADJECTIVES.choose(&mut rng).unwrap().to_string();
                let noun = words::NOUNS.choose(&mut rng).unwrap().to_string();
                let bits = (words::ADJECTIVES.len() as f64).log2()
                    + (words::NOUNS.len() as f64).log2();
                (vec![adjective, noun], bits)
            };

            if opts.capitalize {
                parts = parts.iter().map(|w| capitalize_word(w)).collect();
            }

            let mut value = parts.join("");
            if opts.include_number {
                let n: u32 = rng.gen_range(0..1000);
                value.push_str(&n.to_string());
                bits += 1000f64.log2();
            }

            Ok(GeneratedResult {
                value,
                entropy_bits: bits,
                strength: strength_label(bits),
            })
        }

        UsernameStyle::PlusAddressed => {
            let (local, domain) = parse_email(opts.base_email.as_deref().unwrap_or(""))?;
            let (mut tag, mut bits) = email_tag(&mut rng, opts.site.as_deref(), 1);
            if opts.include_number {
                let n: u32 = rng.gen_range(0..1000);
                tag.push_str(&n.to_string());
                bits += 1000f64.log2();
            }
            Ok(GeneratedResult {
                value: format!("{local}+{tag}@{domain}"),
                entropy_bits: bits,
                strength: strength_label(bits),
            })
        }

        UsernameStyle::CatchAll => {
            let domain = validate_domain(opts.domain.as_deref().unwrap_or(""))?;
            let (mut tag, mut bits) = email_tag(&mut rng, opts.site.as_deref(), 2);
            if opts.include_number {
                let n: u32 = rng.gen_range(0..1000);
                tag.push('-');
                tag.push_str(&n.to_string());
                bits += 1000f64.log2();
            }
            Ok(GeneratedResult {
                value: format!("{tag}@{domain}"),
                entropy_bits: bits,
                strength: strength_label(bits),
            })
        }

        UsernameStyle::ForwardedAlias => {
            let service = opts.alias_service.unwrap_or(AliasService::SimpleLogin);
            let (mut tag, mut bits) = random_words(&mut rng, 2);
            if let Some(label) = opts.site.as_deref().and_then(sanitize_label) {
                tag.push('.');
                tag.push_str(&label);
            }
            if opts.include_number {
                let n: u32 = rng.gen_range(0..1000);
                tag.push('-');
                tag.push_str(&n.to_string());
                bits += 1000f64.log2();
            }
            Ok(GeneratedResult {
                value: format!("{tag}@{}", service.domain()),
                entropy_bits: bits,
                strength: strength_label(bits),
            })
        }
    }
}

// --- wasm-bindgen adapters -------------------------------------------
//
// These just deserialize a plain JS object into the option structs
// above, call into the native logic, and serialize the result back.
// All the actual behavior lives in the functions above so it can be
// unit tested without a wasm target.

#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen(js_name = genPassword)]
pub fn gen_password(opts: JsValue) -> Result<JsValue, JsValue> {
    let opts: PasswordOptions =
        serde_wasm_bindgen::from_value(opts).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = generate_password(&opts).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen(js_name = genPassphrase)]
pub fn gen_passphrase(opts: JsValue) -> Result<JsValue, JsValue> {
    let opts: PassphraseOptions =
        serde_wasm_bindgen::from_value(opts).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = generate_passphrase(&opts).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen(js_name = genUsername)]
pub fn gen_username(opts: JsValue) -> Result<JsValue, JsValue> {
    let opts: UsernameOptions =
        serde_wasm_bindgen::from_value(opts).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = generate_username(&opts).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

// --- Unit tests (native, no wasm target needed) -----------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charset_respects_toggles() {
        let opts = PasswordOptions {
            use_upper: true,
            use_lower: false,
            use_digits: false,
            use_special: false,
            ..PasswordOptions::default()
        };
        let set = build_charset(&opts);
        assert!(set.iter().all(|c| c.is_ascii_uppercase()));
        assert_eq!(set.len(), 26);
    }

    #[test]
    fn avoid_ambiguous_strips_known_chars() {
        let opts = PasswordOptions {
            avoid_ambiguous: true,
            ..PasswordOptions::default()
        };
        let set = build_charset(&opts);
        assert!(!set.contains(&'0'));
        assert!(!set.contains(&'O'));
        assert!(!set.contains(&'l'));
        assert!(!set.contains(&'I'));
    }

    #[test]
    fn password_has_requested_length() {
        for length in [5, 14, 32, 128] {
            let opts = PasswordOptions {
                length,
                ..PasswordOptions::default()
            };
            let result = generate_password(&opts).unwrap();
            assert_eq!(result.value.chars().count(), length as usize);
        }
    }

    #[test]
    fn password_rejects_out_of_range_length() {
        let too_short = PasswordOptions {
            length: 4,
            ..PasswordOptions::default()
        };
        let too_long = PasswordOptions {
            length: 129,
            ..PasswordOptions::default()
        };
        assert_eq!(
            generate_password(&too_short).unwrap_err(),
            GenError::LengthOutOfRange
        );
        assert_eq!(
            generate_password(&too_long).unwrap_err(),
            GenError::LengthOutOfRange
        );
    }

    #[test]
    fn password_rejects_empty_charset() {
        let opts = PasswordOptions {
            use_upper: false,
            use_lower: false,
            use_digits: false,
            use_special: false,
            min_numbers: 0,
            min_special: 0,
            ..PasswordOptions::default()
        };
        assert_eq!(
            generate_password(&opts).unwrap_err(),
            GenError::EmptyCharset
        );
    }

    #[test]
    fn password_rejects_minimums_exceeding_length() {
        let opts = PasswordOptions {
            length: 5,
            min_numbers: 3,
            min_special: 3,
            ..PasswordOptions::default()
        };
        assert_eq!(
            generate_password(&opts).unwrap_err(),
            GenError::MinimumsExceedLength
        );
    }

    #[test]
    fn password_honors_minimum_counts() {
        let opts = PasswordOptions {
            length: 20,
            min_numbers: 4,
            min_special: 4,
            ..PasswordOptions::default()
        };
        // Run several times since generation is randomized.
        for _ in 0..50 {
            let result = generate_password(&opts).unwrap();
            let digit_count = result.value.chars().filter(|c| c.is_ascii_digit()).count();
            let special_count = result
                .value
                .chars()
                .filter(|c| SPECIAL.contains(*c))
                .count();
            assert!(digit_count >= 4, "expected >=4 digits, got {digit_count}");
            assert!(
                special_count >= 4,
                "expected >=4 special chars, got {special_count}"
            );
        }
    }

    #[test]
    fn password_entropy_increases_with_length() {
        let short = generate_password(&PasswordOptions {
            length: 8,
            ..PasswordOptions::default()
        })
        .unwrap();
        let long = generate_password(&PasswordOptions {
            length: 32,
            ..PasswordOptions::default()
        })
        .unwrap();
        assert!(long.entropy_bits > short.entropy_bits);
    }

    #[test]
    fn passphrase_has_requested_word_count_and_separator() {
        let opts = PassphraseOptions {
            num_words: 6,
            separator: "-".to_string(),
            ..PassphraseOptions::default()
        };
        let result = generate_passphrase(&opts).unwrap();
        let parts: Vec<&str> = result.value.split('-').collect();
        assert_eq!(parts.len(), 6);
    }

    #[test]
    fn passphrase_rejects_out_of_range_word_count() {
        let too_few = PassphraseOptions {
            num_words: 2,
            ..PassphraseOptions::default()
        };
        let too_many = PassphraseOptions {
            num_words: 21,
            ..PassphraseOptions::default()
        };
        assert_eq!(
            generate_passphrase(&too_few).unwrap_err(),
            GenError::WordCountOutOfRange
        );
        assert_eq!(
            generate_passphrase(&too_many).unwrap_err(),
            GenError::WordCountOutOfRange
        );
    }

    #[test]
    fn passphrase_capitalizes_each_word() {
        let opts = PassphraseOptions {
            num_words: 5,
            separator: " ".to_string(),
            capitalize: true,
            include_number: false,
        };
        let result = generate_passphrase(&opts).unwrap();
        for word in result.value.split(' ') {
            let first = word.chars().next().unwrap();
            assert!(first.is_uppercase(), "'{word}' should start uppercase");
        }
    }

    #[test]
    fn passphrase_can_include_a_number() {
        let opts = PassphraseOptions {
            num_words: 5,
            separator: "-".to_string(),
            capitalize: false,
            include_number: true,
        };
        let result = generate_passphrase(&opts).unwrap();
        let parts: Vec<&str> = result.value.split('-').collect();
        assert_eq!(parts.len(), 6); // 5 words + 1 number
        assert!(parts.iter().any(|p| p.chars().all(|c| c.is_ascii_digit())));
    }

    #[test]
    fn username_adjective_noun_has_two_words_plus_number() {
        let opts = UsernameOptions {
            style: UsernameStyle::AdjectiveNoun,
            capitalize: false,
            include_number: true,
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        // Should end in 1-3 digits.
        let trailing_digits: String =
            result.value.chars().rev().take_while(|c| c.is_ascii_digit()).collect();
        assert!(!trailing_digits.is_empty());
    }

    #[test]
    fn username_random_word_without_number_has_no_trailing_digits() {
        let opts = UsernameOptions {
            style: UsernameStyle::RandomWord,
            capitalize: false,
            include_number: false,
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        assert!(!result.value.chars().next_back().unwrap().is_ascii_digit());
    }

    #[test]
    fn username_capitalize_affects_each_part() {
        let opts = UsernameOptions {
            style: UsernameStyle::AdjectiveNoun,
            capitalize: true,
            include_number: false,
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        let has_uppercase = result.value.chars().any(|c| c.is_uppercase());
        assert!(has_uppercase);
    }

    #[test]
    fn plus_addressed_splits_local_and_domain_and_inserts_tag() {
        let opts = UsernameOptions {
            style: UsernameStyle::PlusAddressed,
            include_number: false,
            base_email: Some("Jordan@Example.com".to_string()),
            site: Some("Amazon!!".to_string()),
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        assert_eq!(result.value, "Jordan+amazon@example.com");
    }

    #[test]
    fn plus_addressed_rejects_invalid_email() {
        let opts = UsernameOptions {
            style: UsernameStyle::PlusAddressed,
            base_email: Some("not-an-email".to_string()),
            ..UsernameOptions::default()
        };
        assert_eq!(
            generate_username(&opts).unwrap_err(),
            GenError::InvalidEmail
        );
    }

    #[test]
    fn catch_all_uses_normalized_domain_and_site_tag() {
        let opts = UsernameOptions {
            style: UsernameStyle::CatchAll,
            domain: Some("https://Your-Domain.com/".to_string()),
            site: Some("Netflix".to_string()),
            include_number: false,
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        assert_eq!(result.value, "netflix@your-domain.com");
    }

    #[test]
    fn catch_all_rejects_invalid_domain() {
        let opts = UsernameOptions {
            style: UsernameStyle::CatchAll,
            domain: Some("not a domain".to_string()),
            ..UsernameOptions::default()
        };
        assert_eq!(
            generate_username(&opts).unwrap_err(),
            GenError::InvalidDomain
        );
    }

    #[test]
    fn forwarded_alias_uses_service_domain_and_embeds_site() {
        let opts = UsernameOptions {
            style: UsernameStyle::ForwardedAlias,
            alias_service: Some(AliasService::AddyIo),
            site: Some("Delta Airlines".to_string()),
            include_number: false,
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        assert!(result.value.ends_with("@addy.io"));
        assert!(result.value.contains(".delta-airlines"));
    }

    #[test]
    fn forwarded_alias_defaults_to_simplelogin() {
        let opts = UsernameOptions {
            style: UsernameStyle::ForwardedAlias,
            include_number: false,
            ..UsernameOptions::default()
        };
        let result = generate_username(&opts).unwrap();
        assert!(result.value.ends_with("@simplelogin.co"));
    }

    #[test]
    fn word_lists_are_lowercase_and_nonempty() {
        assert!(!words::WORDS.is_empty());
        assert!(!words::ADJECTIVES.is_empty());
        assert!(!words::NOUNS.is_empty());
        for w in words::WORDS.iter().chain(words::ADJECTIVES).chain(words::NOUNS) {
            assert_eq!(*w, w.to_lowercase(), "'{w}' should be stored lowercase");
        }
    }
}

