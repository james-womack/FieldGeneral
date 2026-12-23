//! Fails the build of a crate whose results must repeat exactly (13.11).
//!
//! `rules`, `sim`, `maps`, `view` and `filter` run this from their build scripts. It reads every file in `src`, skips
//! comments and text, and refuses the names and numbers below. It also requires `no_std`, so the
//! compiler refuses the system's hash maps, clocks, threads and randomness a second time, and it
//! refuses any dependency that was not listed, since a new one could bring them back.

use std::{env, fs, path::Path};

const HASH_MAP: &str = "hash maps have no fixed order, use an ordered map or a list";
const FLOAT: &str = "floating point is not exact, use whole numbers, Quarters or Fraction";
const CLOCK: &str = "clocks differ between runs, time belongs to `session`";
const THREAD: &str = "threads finish in any order, the simulation uses one";
const RANDOM: &str = "system randomness never repeats, use the match seed";
const SYSTEM: &str =
    "the standard library reaches clocks, threads and files, use `core` or `alloc`";
const HIDDEN: &str = "this can bring in code the check cannot see";

const BANNED: &[(&str, &str)] = &[
    ("HashMap", HASH_MAP),
    ("HashSet", HASH_MAP),
    ("hash_map", HASH_MAP),
    ("hash_set", HASH_MAP),
    ("hashbrown", HASH_MAP),
    ("f16", FLOAT),
    ("f32", FLOAT),
    ("f64", FLOAT),
    ("f128", FLOAT),
    ("Instant", CLOCK),
    ("SystemTime", CLOCK),
    ("UNIX_EPOCH", CLOCK),
    ("thread", THREAD),
    ("thread_local", THREAD),
    ("RandomState", RANDOM),
    ("DefaultHasher", RANDOM),
    ("getrandom", RANDOM),
    ("rand", RANDOM),
    ("std", SYSTEM),
    ("asm", HIDDEN),
    ("global_asm", HIDDEN),
];

/// Checks the crate being built. `allowed` names its only permitted dependencies.
#[allow(dead_code)]
pub fn check_crate(allowed: &[&str]) {
    let root = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets this");
    let root = Path::new(&root);
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=Cargo.toml");
    println!("cargo::rerun-if-changed=../../checks/banned.rs");

    let mut problems = Vec::new();
    for problem in dependencies(&read(&root.join("Cargo.toml")), allowed) {
        problems.push(format!("{}/{problem}", root.display()));
    }
    let library = root.join("src/lib.rs");
    if !tokens(&read(&library)).windows(4).any(|part| {
        let text: Vec<&str> = part.iter().map(|(_, token)| token.as_str()).collect();
        text == ["!", "[", "no_std", "]"]
    }) {
        problems.push(format!("{}: `#![no_std]` is missing", library.display()));
    }
    check_folder(&root.join("src"), &mut problems);

    if !problems.is_empty() {
        for problem in &problems {
            println!("cargo::error={problem}");
        }
        std::process::exit(1);
    }
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn check_folder(folder: &Path, problems: &mut Vec<String>) {
    let entries =
        fs::read_dir(folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
    let mut paths: Vec<_> = entries
        .map(|entry| entry.expect("readable folder").path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            check_folder(&path, problems);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            for (line, problem) in source(&read(&path)) {
                problems.push(format!("{}:{line}: {problem}", path.display()));
            }
        }
    }
}

/// Every banned use in one source file, with its line.
pub fn source(text: &str) -> Vec<(usize, String)> {
    let tokens = tokens(text);
    let near = |index: Option<usize>| {
        index
            .and_then(|i| tokens.get(i))
            .map_or("", |(_, token)| token)
    };
    let mut found = Vec::new();
    for (index, (line, token)) in tokens.iter().enumerate() {
        let (before, after) = (near(index.checked_sub(1)), near(Some(index + 1)));
        let reason = if is_float(token) {
            Some(FLOAT)
        } else if token == "include" && after == "!"
            || token == "path" && after == "=" && matches!(before, "[" | ",")
        {
            Some(HIDDEN)
        } else {
            BANNED
                .iter()
                .find(|(name, _)| name == token)
                .map(|(_, reason)| *reason)
        };
        if let Some(reason) = reason {
            found.push((*line, format!("`{token}` is banned here: {reason}")));
        }
    }
    found
}

/// Every dependency in a `Cargo.toml` that is not allowed.
pub fn dependencies(manifest: &str, allowed: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut inside = false;
    for (index, line) in manifest.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        let mut refuse = |reason: String| found.push(format!("Cargo.toml:{}: {reason}", index + 1));
        if let Some(section) = line.strip_prefix('[') {
            let section = section.trim_end_matches(']');
            // Tests may use anything. A build script never reaches the game.
            inside = section.ends_with("dependencies")
                && section != "dev-dependencies"
                && section != "build-dependencies";
            if section.contains("dependencies.") {
                refuse("write dependencies on one line each, so this check can read them".into());
            }
        } else if inside && let Some((name, value)) = line.split_once('=') {
            let name = name
                .split('.')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"');
            if !allowed.contains(&name) || value.contains("package") {
                refuse(format!(
                    "dependency `{name}` is not on the list in build.rs"
                ));
            }
        }
    }
    found
}

fn is_float(token: &str) -> bool {
    let bytes = token.as_bytes();
    if !bytes[0].is_ascii_digit() {
        return false;
    }
    let digits = token
        .strip_prefix("0x")
        .or(token.strip_prefix("0b"))
        .or(token.strip_prefix("0o"));
    digits.is_none()
        && (token.contains('.')
            || ["f16", "f32", "f64", "f128"]
                .iter()
                .any(|kind| token.ends_with(kind))
            || token
                .trim_start_matches(|c: char| c.is_ascii_digit() || c == '_')
                .starts_with(['e', 'E']))
}

/// Splits Rust source into names, numbers and single symbols, without comments or text.
fn tokens(text: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let at = |index: usize| chars.get(index).copied().unwrap_or('\0');
    let word = |c: char| c == '_' || c.is_alphanumeric();
    let mut found: Vec<(usize, String)> = Vec::new();
    let (mut i, mut line) = (0, 1);
    while i < chars.len() {
        let start = i;
        let c = chars[i];
        if c == '/' && at(i + 1) == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && at(i + 1) == '*' {
            let mut depth = 1;
            i += 2;
            while i < chars.len() && depth > 0 {
                match (chars[i], at(i + 1)) {
                    ('/', '*') => (depth, i) = (depth + 1, i + 2),
                    ('*', '/') => (depth, i) = (depth - 1, i + 2),
                    _ => i += 1,
                }
            }
        } else if c == '"' {
            i = end_of_text(&chars, i, '"');
        } else if c == '\'' {
            // 'a' and '\n' are characters, 'a without a closing mark is a lifetime.
            if at(i + 1) == '\\' || at(i + 2) == '\'' {
                i = end_of_text(&chars, i, '\'');
            } else {
                i += 1;
            }
        } else if c.is_ascii_digit() {
            let dots = found
                .iter()
                .rev()
                .take_while(|(_, token)| token == ".")
                .count();
            let after_dot = dots == 1;
            let plain = !(c == '0' && matches!(at(i + 1), 'x' | 'b' | 'o'));
            while word(at(i)) {
                i += 1;
            }
            // `pair.0.1` is two fields, `1..2` a range and `1.max(2)` a call.
            let next = at(i + 1);
            if plain
                && !after_dot
                && at(i) == '.'
                && next != '.'
                && next != '_'
                && !next.is_alphabetic()
            {
                i += 1;
                while word(at(i)) {
                    i += 1;
                }
            }
            if plain
                && matches!(at(i - 1), 'e' | 'E')
                && matches!(at(i), '+' | '-')
                && at(i + 1).is_ascii_digit()
            {
                i += 1;
                while word(at(i)) {
                    i += 1;
                }
            }
            found.push((line, chars[start..i].iter().collect()));
        } else if word(c) {
            while word(at(i)) {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            let hashes = chars[i..].iter().take_while(|&&c| c == '#').count();
            let raw = matches!(name.as_str(), "r" | "br" | "cr");
            if raw && at(i + hashes) == '"' {
                let close: String = format!("\"{}", "#".repeat(hashes));
                let close: Vec<char> = close.chars().collect();
                i += hashes + 1;
                while i < chars.len() && !chars[i..].starts_with(&close) {
                    i += 1;
                }
                i = (i + close.len()).min(chars.len());
            } else if raw && hashes == 1 && word(at(i + 1)) {
                i += 1; // `r#name` is the plain name.
            } else {
                found.push((line, name));
            }
        } else {
            if !c.is_whitespace() {
                found.push((line, c.to_string()));
            }
            i += 1;
        }
        line += chars[start..i.min(chars.len())]
            .iter()
            .filter(|&&c| c == '\n')
            .count();
    }
    found
}

fn end_of_text(chars: &[char], start: usize, close: char) -> usize {
    let mut i = start + 1;
    while i < chars.len() && chars[i] != close {
        i += if chars[i] == '\\' { 2 } else { 1 };
    }
    (i + 1).min(chars.len())
}
