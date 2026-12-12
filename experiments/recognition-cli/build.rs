//! Native recognition-only experiment. No production release integration.
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../../scripts/recognition_codegen.rs"]
mod generator;

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn exactly_once<'a>(text: &'a str, marker: &str) -> Result<usize, String> {
    if text.matches(marker).count() != 1 {
        return Err(format!("expected exactly one anchor: {marker:?}"));
    }
    text.find(marker).ok_or_else(|| "anchor missing".to_owned())
}

fn read(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed={}", path.display());
    Ok(fs::read_to_string(path)?)
}

fn module(name: &str, path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let path = path.to_str().ok_or("non-UTF-8 source path")?;
    Ok(format!("#[path = {path:?}]\nmod {name};\n"))
}

fn generate() -> Result<(), Box<dyn std::error::Error>> {
    let target = env::var("CARGO_CFG_TARGET_ARCH")?;
    if target == "wasm32" || target == "wasm64" {
        return Err("this recognition experiment is native-only".into());
    }
    let selected: Vec<_> = [
        ("CARGO_FEATURE_MEMO_6K", 512),
        ("CARGO_FEATURE_MEMO_3K", 256),
        ("CARGO_FEATURE_MEMO_1536", 128),
        ("CARGO_FEATURE_MEMO_768", 64),
        ("CARGO_FEATURE_MEMO_ZERO", 0),
    ]
    .into_iter()
    .filter_map(|(feature, slots)| env::var_os(feature).map(|_| slots))
    .collect();
    if selected.len() > 1 {
        return Err("recognition memo capacity features are mutually exclusive".into());
    }
    if env::var_os("CARGO_FEATURE_COMPACT_MEMO_HALF").is_none()
        || env::var_os("CARGO_FEATURE_SELECTIVE_MEMO_RAFSI").is_none()
    {
        return Err("the recognition experiment requires its default features".into());
    }
    let slots = selected.first().copied().unwrap_or(1024);
    let high = env::var_os("CARGO_FEATURE_MEMO_HASH_HIGH").is_some();
    let fold = env::var_os("CARGO_FEATURE_MEMO_HASH_FOLD").is_some();
    let two = env::var_os("CARGO_FEATURE_MEMO_TWO_CHOICE").is_some();
    let skip = env::var_os("CARGO_FEATURE_MEMO_SKIP_STREAM").is_some();
    let trace = env::var_os("CARGO_FEATURE_MEMO_TRACE").is_some();
    let key_clear = env::var_os("CARGO_FEATURE_MEMO_KEY_CLEAR").is_some();
    let key_bitmap = env::var_os("CARGO_FEATURE_MEMO_KEY_BITMAP").is_some();
    let key_epoch = env::var_os("CARGO_FEATURE_MEMO_KEY_EPOCH").is_some();
    if (key_clear || key_bitmap || key_epoch)
        && (slots != 1024
            || high
            || fold
            || two
            || skip
            || trace
            || ([key_clear, key_bitmap, key_epoch]
                .into_iter()
                .filter(|v| *v)
                .count()
                > 1))
    {
        return Err(
            "compact key requires 1024 slots and exactly one key policy without other diagnostics"
                .into(),
        );
    }
    if (two || skip) && (slots != 128 || high || fold || trace || (two && skip)) {
        return Err(
            "experimental memo policy requires memo-1536 and no other policy or trace".into(),
        );
    }
    if (high && fold) || ((high || fold) && slots != 128) {
        return Err("experimental memo hash requires exactly one hash and memo-1536".into());
    }

    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("missing manifest dir")?)
        .join("../../src")
        .canonicalize()?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    let recognition = out.join("recognition");
    fs::create_dir_all(&recognition)?;
    println!("cargo:rerun-if-changed=../../scripts/recognition_codegen.rs");
    let lib = read(&root.join("lib.rs"))?;
    // Share canonical common definitions, but do not compile the full parser.
    let a = exactly_once(&lib, "pub use crate::ast_names::")?;
    let b = exactly_once(
        &lib,
        "/// 固定容量メモ化キャッシュと AST バッファを備えたロジバン PEG パーサー。",
    )?;
    if a >= b {
        return Err("invalid common definitions boundary".into());
    }
    let common = &lib[a..b];
    let unused = "use crate::tables::{at, cf, F_H, F_SPACE, F_VOWEL};\n";
    exactly_once(common, unused)?;
    let mut body = String::new();
    for name in ["ast_names", "tables", "vy_cache"] {
        body.push_str(&module(name, &root.join(format!("{name}.rs")))?);
    }
    for name in [
        "phonology_generated.rs",
        "selmao_generated.rs",
        "first_generated.rs",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(name).display());
    }
    body.push_str(&common.replacen(unused, "", 1));
    body.push_str(&module("recognition", &recognition.join("mod.rs"))?);
    body.push_str("pub use recognition::RecognitionParser;\n");
    let mut core = generator::core(&lib)?;
    let start = exactly_once(&core, "const MEMO_SLOTS: usize = if cfg!(all(")?;
    let tail = "    } else {\n        2048\n    };";
    let tail_start = exactly_once(&core, tail)?;
    if start >= tail_start {
        return Err("invalid memo slots boundary".into());
    }
    core.replace_range(
        start..tail_start + tail.len(),
        &format!("const MEMO_SLOTS: usize = {slots};"),
    );
    // Direct-mapped full keys remain unchanged. Only the bucket mapping
    // changes; these features are restricted to the 128-entry experiment.
    if high || fold {
        let old = "(((pos as u32).wrapping_mul(2654435761) ^ (rule_id.wrapping_mul(40503))) as usize)\n            & Self::CACHE_MASK";
        exactly_once(&core, old)?;
        let new = if high {
            "(((pos as u32).wrapping_mul(2654435761) ^ rule_id.wrapping_mul(2246822519)) >> 25) as usize"
        } else {
            "let h = (pos as u32).wrapping_mul(2654435761) ^ rule_id.wrapping_mul(40503);\n        ((h ^ (h >> 8) ^ (h >> 16)) as usize) & Self::CACHE_MASK"
        };
        core = core.replacen(old, new, 1);
    }
    if key_clear || key_bitmap || key_epoch {
        for (old, new) in [
            (
                "cache: [Slot; MEMO_SLOTS]",
                "cache: super::compact_key::Cache",
            ),
            (
                "cache: [Slot::ZERO; MEMO_SLOTS]",
                "cache: super::compact_key::Cache::new()",
            ),
            (
                "Self::CACHE_SLOTS * core::mem::size_of::<Slot>()",
                "core::mem::size_of::<super::compact_key::Cache>()",
            ),
            (
                "for slot in self.cache.iter_mut() {\n                slot.key = 0;\n            }",
                "{}",
            ),
            (
                "self.gen_base = self.gen << 10;",
                "self.gen_base = self.gen << 10;\n        self.cache.clear();",
            ),
        ] {
            exactly_once(&core, old)?;
            core = core.replacen(old, new, 1);
        }
        let start = "    #[inline(always)]\n    pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {";
        let end = "    /// 最遠成功位置を更新する。";
        let a = exactly_once(&core, start)?;
        let b = exactly_once(&core, end)?;
        if a >= b {
            return Err("invalid compact key boundary".into());
        }
        core.replace_range(
            a..b,
            r#"    #[inline(always)]
    pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {
        self.memo_get_pure(idx, key).filter(|&val| !self.ast_mode || val < 0)
    }

    #[inline(always)]
    pub(crate) fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {
        self.cache.get(idx & Self::CACHE_MASK, key, self.gen_base)
    }

    #[inline(always)]
    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {
        self.cache.set(idx & Self::CACHE_MASK, key, val, self.gen_base);
    }

"#,
        );
        // The canonical generation introspection is test-only; this
        // package's independent model tests live in tests/compact_key.rs.
        let a = exactly_once(
            &core,
            "    #[cfg(test)]\n    fn memo_generations_valid(&self) -> bool {",
        )?;
        let b = exactly_once(&core, "    /// 固定メモ化キャッシュのバイト容量を返す")?;
        if a >= b {
            return Err("invalid introspection boundary".into());
        }
        core.replace_range(a..b, "");
    }
    if two {
        // Pair the primary direct-map index with its opposite half.
        // Full-key hits and generation-aware empty/stale preference;
        // no recency bits or parser object growth.
        let start = "    #[inline(always)]\n    pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {";
        let end = "    /// 最遠成功位置を更新する。";
        let a = exactly_once(&core, start)?;
        let b = exactly_once(&core, end)?;
        if a >= b {
            return Err("invalid memo policy boundary".into());
        }
        core.replace_range(
            a..b,
            r#"    #[inline(always)]
    pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {
        self.memo_get_pure(idx, key).filter(|&val| !self.ast_mode || val < 0)
    }

    #[inline(always)]
    pub(crate) fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {
        let a = idx & Self::CACHE_MASK;
        let b = a ^ 64;
        for i in [a, b] {
            if let Some(slot) = self.cache.get(i).copied() {
                if slot.key == key {
                    return Some(slot.val);
                }
            }
        }
        None
    }

    #[inline(always)]
    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {
        let a = idx & Self::CACHE_MASK;
        let b = a ^ 64;
        let ka = self.cache.get(a).map_or(0, |slot| slot.key);
        let kb = self.cache.get(b).map_or(0, |slot| slot.key);
        let same_generation = |old: u64| old != 0 && (old as u32 >> 10) == (key as u32 >> 10);
        let dest = if ka == key {
            a
        } else if kb == key {
            b
        } else if !same_generation(ka) {
            a
        } else if !same_generation(kb) {
            b
        } else {
            a
        };
        if let Some(slot) = self.cache.get_mut(dest) {
            *slot = Slot { key, val };
        }
    }

"#,
        );
    }
    if skip {
        // Prospective experiment chosen after inspecting the fixed
        // discovery trace. These six high-volume rules had zero hits.
        // A separate held-out experiment is required for admission.
        for (signature, result) in [
            (
                "pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {",
                "None",
            ),
            (
                "pub(crate) fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {",
                "None",
            ),
            (
                "pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {",
                "()",
            ),
        ] {
            exactly_once(&core, signature)?;
            let replacement = format!(
                "{signature}\n        if matches!(key as u32 & 1023, 11 | 227 | 262 | 268 | 276 | 278) {{ return {result}; }}"
            );
            core = core.replacen(signature, &replacement, 1);
        }
    }
    if trace {
        if slots == 0 {
            return Err("memo trace requires a nonzero direct-mapped cache".into());
        }
        // Diagnostic-only instrumentation. Log the actual resident full
        // key immediately before each lookup or store. No parser field
        // or normal-build code is changed.
        for (signature, op) in [
            (
                "pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {",
                0,
            ),
            (
                "pub(crate) fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {",
                1,
            ),
            (
                "pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {",
                2,
            ),
        ] {
            exactly_once(&core, signature)?;
            let replacement = format!(
                "{signature}\n        super::memo_trace::record({op}, idx & Self::CACHE_MASK, key, self.cache.get(idx & Self::CACHE_MASK).map_or(0, |slot| slot.key));"
            );
            core = core.replacen(signature, &replacement, 1);
        }
    }
    if slots == 0 {
        // Zero entries: get/get_mut on an empty slice always miss; the
        // mask is zero instead of underflowing. Token and vowel-run
        // caches remain enabled. Do not change the canonical core.
        for (old, new) in [
            (
                "const CACHE_MASK: usize = Self::CACHE_SLOTS - 1;",
                "const CACHE_MASK: usize = Self::CACHE_SLOTS.saturating_sub(1);",
            ),
            (
                "assert!(RecognitionParser::CACHE_SLOTS.is_power_of_two());",
                "assert!(RecognitionParser::CACHE_SLOTS == 0);",
            ),
            (
                "assert!(RecognitionParser::CACHE_MASK == RecognitionParser::CACHE_SLOTS - 1);",
                "assert!(RecognitionParser::CACHE_MASK == 0);",
            ),
        ] {
            exactly_once(&core, old)?;
            core = core.replacen(old, new, 1);
        }
    }
    fs::write(recognition.join("mod.rs"), core)?;
    for name in ["grammar", "phonology"] {
        fs::write(
            recognition.join(format!("{name}.rs")),
            generator::child(&read(&root.join(format!("{name}.rs")))?)?,
        )?;
    }
    fs::write(out.join("lib_body.rs"), body)?;
    fs::write(
        out.join("cli.rs"),
        generator::cli(&read(&root.join("main.rs"))?)?,
    )?;
    Ok(())
}

fn main() {
    if let Err(e) = generate() {
        eprintln!("recognition build generation failed: {e}");
        std::process::exit(1);
    }
}
