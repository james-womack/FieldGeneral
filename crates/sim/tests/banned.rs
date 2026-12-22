//! Tests the check that `build.rs` runs on `sim` and `rules` (13.11).
#[path = "../../../checks/banned.rs"]
mod banned;

fn refused(source: &str) -> bool {
    !banned::source(source).is_empty()
}

#[test]
fn refuses_what_could_change_results() {
    for source in [
        "use std::collections::HashMap;",
        "use std::collections::{BTreeMap, HashSet};",
        "extern crate hashbrown;",
        "fn half(x: f32) {}",
        "let x = 1.5;",
        "let x = 1.;",
        "let x = 1e3;",
        "let x = 1.5e-3;",
        "let x = 2f64;",
        "let x = 1_f32;",
        "let t = Instant::now();",
        "core::time::SystemTime",
        "std::thread::spawn(run);",
        "let s = RandomState::new();",
        "extern crate std;",
        "use r#std::io;",
        "include!(\"other.txt\");",
        "#[path = \"../other.rs\"] mod other;",
        "for i in 0..2.5 {}",
    ] {
        assert!(refused(source), "should refuse: {source}");
    }
}

#[test]
fn allows_exact_code() {
    for source in [
        "use alloc::collections::BTreeMap;",
        "// f64 and HashMap in a comment",
        "/* f64 /* nested */ Instant */ fn f() {}",
        "let s = \"1.5 f64 \\\" HashMap\";",
        "let s = r#\"a \" f64\"#;",
        "let c = '\"'; let d = '\\''; fn f<'a>(x: &'a u8) {}",
        "let x = pair.0.1;",
        "let path = route; include(path);",
        "for i in 0..10 {}",
        "let x = 1.max(2);",
        "let x = 0x1e5 + 0xf32;",
        "let x = 1_000u64;",
        "include_str!(\"data.ron\");",
    ] {
        assert_eq!(banned::source(source), [], "should allow: {source}");
    }
}

#[test]
fn names_the_line() {
    let source = "/* one\ntwo */\nlet s = \"a\nb\";\nlet x: f64;\n";
    assert_eq!(banned::source(source)[0].0, 5);
}

#[test]
fn refuses_unlisted_dependencies() {
    let check = |manifest: &str| banned::dependencies(manifest, &["rules"]).len();
    assert_eq!(
        check("[dependencies]\nrules = { path = \"../rules\" } # ours\n"),
        0
    );
    assert_eq!(check("[dev-dependencies]\nproptest = \"1\"\n"), 0);
    assert_eq!(check("[dependencies]\nrand = \"0.9\"\n"), 1);
    assert_eq!(check("[dependencies]\nrand.workspace = true\n"), 1);
    assert_eq!(
        check("[dependencies]\nrules = { package = \"rand\", version = \"1\" }\n"),
        1
    );
    assert_eq!(
        check("[target.'cfg(unix)'.dependencies]\nrand = \"0.9\"\n"),
        1
    );
    assert_eq!(check("[dependencies.rand]\nversion = \"0.9\"\n"), 1);
}
