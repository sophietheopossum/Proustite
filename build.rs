//! Turns Proustite.qml's `readonly property` lines into Rust constants, so
//! the palette is written in one place. A colour `surfaceRaised: "#1e161a"`
//! becomes `SURFACE_RAISED: u32 = 0x1e161a`; `fontFamily`, `monoFamily` and
//! `fontSize` become `FONT_FAMILY`, `MONO_FAMILY` and `FONT_SIZE`. A property
//! of any other kind stops the build, so a new token is never dropped
//! silently.

use std::fmt::Write as _;
use std::path::PathBuf;

/// QML takes one font family and Rust takes a list: the toolkit skips a
/// family that is not installed without saying so, and Roboto Flex is in no
/// official Arch repo (AUR: ttf-roboto-flex).
const FONT_FALLBACK: &str = "Noto Sans";

fn main() {
    let qml = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("Proustite.qml");
    println!("cargo::rerun-if-changed={}", qml.display());
    let source = std::fs::read_to_string(&qml)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", qml.display()));

    let mut out = String::new();
    for (n, line) in source.lines().enumerate() {
        let Some(decl) = line.trim().strip_prefix("readonly property ") else {
            continue;
        };
        let (kind, rest) = decl.split_once(' ').unwrap_or((decl, ""));
        let (name, value) = rest
            .split_once(':')
            .map(|(n, v)| (n.trim(), v.trim()))
            .unwrap_or_else(|| panic!("Proustite.qml:{}: no value in `{}`", n + 1, line.trim()));
        let konst = screaming(name);
        let doc = format!("/// `{name}` in Proustite.qml.\n");
        match kind {
            "color" => {
                let hex = unquote(value)
                    .and_then(|v| v.strip_prefix('#'))
                    .filter(|h| h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()))
                    .unwrap_or_else(|| {
                        panic!("Proustite.qml:{}: {name} is not a \"#rrggbb\" colour", n + 1)
                    });
                write!(out, "{doc}pub const {konst}: u32 = 0x{};\n", hex.to_ascii_lowercase()).unwrap();
            }
            "string" if name == "fontFamily" => {
                let family = unquote(value).expect("fontFamily is a quoted string");
                write!(out, "{doc}pub const {konst}: &str = \"{family}, {FONT_FALLBACK}\";\n").unwrap();
            }
            "string" => {
                let s = unquote(value).expect("a string property is a quoted string");
                write!(out, "{doc}pub const {konst}: &str = \"{s}\";\n").unwrap();
            }
            "int" => {
                let v: i32 = value.parse().expect("an int property is a number");
                write!(out, "{doc}pub const {konst}: f32 = {v}.0;\n").unwrap();
            }
            other => panic!(
                "Proustite.qml:{}: {name} is a `{other}`; teach Proustite/build.rs that kind",
                n + 1
            ),
        }
    }
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("tokens.rs");
    std::fs::write(dest, out).unwrap();
}

fn unquote(v: &str) -> Option<&str> {
    v.strip_prefix('"')?.strip_suffix('"')
}

/// `surfaceRaised` to `SURFACE_RAISED`.
fn screaming(camel: &str) -> String {
    let mut s = String::new();
    for c in camel.chars() {
        if c.is_ascii_uppercase() && !s.is_empty() {
            s.push('_');
        }
        s.push(c.to_ascii_uppercase());
    }
    s
}
