//! Intake gate: the ntranch rule pack, folded in from the dissolved
//! pratique server (pratique fold, 2026-12-21; determination of record
//! in the fold record). The pack data lives in `pack/ntranch/` beside
//! this crate's manifest, byte-identical to primo
//! `/opt/pratique/specs/packs/ntranch/` at fold time (the pack's
//! `audit.jsonl` — the 2026-12-09 proof session, 12 entries — is
//! preserved there as its record; per-file SHA-256 provenance is
//! reported by [`IntakeGate::provenance`], the `gate_status` property
//! carried over).
//!
//! The gate is a pure `decide()` in the shape of pratique's core:
//! no I/O, no clock, no state — the same pack and subject always yield
//! the same verdict. All six checks are enforce-mode (Owner ruling
//! 2026-10-25): an applicable check that finds a match denies.
//!
//! Matching contract (ported from pratique's `matching.rs`):
//! 1. Text is normalized: lowercased, NFD-decomposed, combining marks
//!    stripped. `Séraphine` and `Seraphine` normalize identically.
//! 2. The normalized text is tokenized into maximal runs of
//!    alphanumeric characters; every other character is a boundary.
//! 3. A rule phrase matches by sequence (its tokens contiguous,
//!    whole-token equality), by joined form (one subject token equal
//!    to the phrase's concatenated tokens), or by split letters (a
//!    run of one-character tokens spelling the phrase).
//! 4. Term-list phrases additionally compare tokens under a naive
//!    plural fold (one trailing `s` stripped from tokens longer than
//!    three characters). Cast and owner-name phrases never fold.
//!
//! Divergence bound, stated plainly: pratique normalized with the
//! full Unicode NFD tables. This port lowercases with the standard
//! library and decomposes through a generated table covering the
//! Latin, Greek and Cyrillic ranges (U+00C0–U+024F, U+0370–U+052F,
//! U+1E00–U+1EFF); a precomposed character outside those ranges is
//! not decomposed (combining marks are still stripped). Every
//! character in the pack data and every estate intake text censused
//! at fold time sits inside the covered ranges.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;

/// Hard bound on subject size. Larger subjects are an explicit error,
/// never a silent truncation.
pub const SUBJECT_BYTES_MAX: usize = 1_048_576;

/// Reason code emitted when a check applies and finds nothing.
pub const REASON_OK: &str = "OK";
/// Lane-stamp: the asset carries no stamp at all.
pub const REASON_LANE_STAMP_MISSING: &str = "LANE_STAMP_MISSING";
/// Lane-stamp: the stamp is not of the form `<lane>/<profile>`.
pub const REASON_LANE_STAMP_MALFORMED: &str = "LANE_STAMP_MALFORMED";
/// Lane-stamp: the stamp's lane segment is not the pack's lane.
pub const REASON_LANE_STAMP_LANE_MISMATCH: &str = "LANE_STAMP_LANE_MISMATCH";
/// Lane-stamp: the stamp's profile is not one the pack declares.
pub const REASON_LANE_STAMP_PROFILE_UNKNOWN: &str = "LANE_STAMP_PROFILE_UNKNOWN";
/// Two-model: the named character is not in the pack's character table.
pub const REASON_TWO_MODEL_UNKNOWN_CHARACTER: &str = "TWO_MODEL_UNKNOWN_CHARACTER";
/// Two-model: a referenced model is not in the character's canonical set.
pub const REASON_TWO_MODEL_UNKNOWN_MODEL: &str = "TWO_MODEL_UNKNOWN_MODEL";
/// Two-model: a canonical model is not referenced.
pub const REASON_TWO_MODEL_MISSING_MODEL: &str = "TWO_MODEL_MISSING_MODEL";
/// License: the upload names no model/dataset family.
pub const REASON_LICENSE_FAMILY_MISSING: &str = "LICENSE_FAMILY_MISSING";
/// License: no determination for the family is on record in the pack.
pub const REASON_LICENSE_RECORD_MISSING: &str = "LICENSE_RECORD_MISSING";
/// License: the recorded determination is not `clear`.
pub const REASON_LICENSE_NOT_CLEAR: &str = "LICENSE_NOT_CLEAR";

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

// ---------------------------------------------------------------------
// Matching (port of pratique's matching.rs; see the module docs for
// the normalization divergence bound).
// ---------------------------------------------------------------------

fn is_combining_mark(ch: char) -> bool {
    matches!(ch,
        '\u{0300}'..='\u{036f}'
        | '\u{0483}'..='\u{0489}'
        | '\u{0591}'..='\u{05bd}'
        | '\u{05bf}'
        | '\u{05c1}'..='\u{05c2}'
        | '\u{05c4}'..='\u{05c7}'
        | '\u{0610}'..='\u{061a}'
        | '\u{064b}'..='\u{065f}'
        | '\u{0670}'
        | '\u{06d6}'..='\u{06dc}'
        | '\u{06df}'..='\u{06e4}'
        | '\u{06e7}'..='\u{06e8}'
        | '\u{06ea}'..='\u{06ed}'
        | '\u{1ab0}'..='\u{1aff}'
        | '\u{1dc0}'..='\u{1dff}'
        | '\u{20d0}'..='\u{20ff}'
        | '\u{fe00}'..='\u{fe0f}'
        | '\u{fe20}'..='\u{fe2f}')
}

/// Base letters for a precomposed character, from the generated
/// decomposition table (Latin / Greek / Cyrillic ranges; see the
/// module docs). `None` = the character has no decomposition there.
fn decomposition(ch: char) -> Option<&'static str> {
    Some(match ch {
        '\u{00c0}' => "A",
        '\u{00c1}' => "A",
        '\u{00c2}' => "A",
        '\u{00c3}' => "A",
        '\u{00c4}' => "A",
        '\u{00c5}' => "A",
        '\u{00c7}' => "C",
        '\u{00c8}' => "E",
        '\u{00c9}' => "E",
        '\u{00ca}' => "E",
        '\u{00cb}' => "E",
        '\u{00cc}' => "I",
        '\u{00cd}' => "I",
        '\u{00ce}' => "I",
        '\u{00cf}' => "I",
        '\u{00d1}' => "N",
        '\u{00d2}' => "O",
        '\u{00d3}' => "O",
        '\u{00d4}' => "O",
        '\u{00d5}' => "O",
        '\u{00d6}' => "O",
        '\u{00d9}' => "U",
        '\u{00da}' => "U",
        '\u{00db}' => "U",
        '\u{00dc}' => "U",
        '\u{00dd}' => "Y",
        '\u{00e0}' => "a",
        '\u{00e1}' => "a",
        '\u{00e2}' => "a",
        '\u{00e3}' => "a",
        '\u{00e4}' => "a",
        '\u{00e5}' => "a",
        '\u{00e7}' => "c",
        '\u{00e8}' => "e",
        '\u{00e9}' => "e",
        '\u{00ea}' => "e",
        '\u{00eb}' => "e",
        '\u{00ec}' => "i",
        '\u{00ed}' => "i",
        '\u{00ee}' => "i",
        '\u{00ef}' => "i",
        '\u{00f1}' => "n",
        '\u{00f2}' => "o",
        '\u{00f3}' => "o",
        '\u{00f4}' => "o",
        '\u{00f5}' => "o",
        '\u{00f6}' => "o",
        '\u{00f9}' => "u",
        '\u{00fa}' => "u",
        '\u{00fb}' => "u",
        '\u{00fc}' => "u",
        '\u{00fd}' => "y",
        '\u{00ff}' => "y",
        '\u{0100}' => "A",
        '\u{0101}' => "a",
        '\u{0102}' => "A",
        '\u{0103}' => "a",
        '\u{0104}' => "A",
        '\u{0105}' => "a",
        '\u{0106}' => "C",
        '\u{0107}' => "c",
        '\u{0108}' => "C",
        '\u{0109}' => "c",
        '\u{010a}' => "C",
        '\u{010b}' => "c",
        '\u{010c}' => "C",
        '\u{010d}' => "c",
        '\u{010e}' => "D",
        '\u{010f}' => "d",
        '\u{0112}' => "E",
        '\u{0113}' => "e",
        '\u{0114}' => "E",
        '\u{0115}' => "e",
        '\u{0116}' => "E",
        '\u{0117}' => "e",
        '\u{0118}' => "E",
        '\u{0119}' => "e",
        '\u{011a}' => "E",
        '\u{011b}' => "e",
        '\u{011c}' => "G",
        '\u{011d}' => "g",
        '\u{011e}' => "G",
        '\u{011f}' => "g",
        '\u{0120}' => "G",
        '\u{0121}' => "g",
        '\u{0122}' => "G",
        '\u{0123}' => "g",
        '\u{0124}' => "H",
        '\u{0125}' => "h",
        '\u{0128}' => "I",
        '\u{0129}' => "i",
        '\u{012a}' => "I",
        '\u{012b}' => "i",
        '\u{012c}' => "I",
        '\u{012d}' => "i",
        '\u{012e}' => "I",
        '\u{012f}' => "i",
        '\u{0130}' => "I",
        '\u{0134}' => "J",
        '\u{0135}' => "j",
        '\u{0136}' => "K",
        '\u{0137}' => "k",
        '\u{0139}' => "L",
        '\u{013a}' => "l",
        '\u{013b}' => "L",
        '\u{013c}' => "l",
        '\u{013d}' => "L",
        '\u{013e}' => "l",
        '\u{0143}' => "N",
        '\u{0144}' => "n",
        '\u{0145}' => "N",
        '\u{0146}' => "n",
        '\u{0147}' => "N",
        '\u{0148}' => "n",
        '\u{014c}' => "O",
        '\u{014d}' => "o",
        '\u{014e}' => "O",
        '\u{014f}' => "o",
        '\u{0150}' => "O",
        '\u{0151}' => "o",
        '\u{0154}' => "R",
        '\u{0155}' => "r",
        '\u{0156}' => "R",
        '\u{0157}' => "r",
        '\u{0158}' => "R",
        '\u{0159}' => "r",
        '\u{015a}' => "S",
        '\u{015b}' => "s",
        '\u{015c}' => "S",
        '\u{015d}' => "s",
        '\u{015e}' => "S",
        '\u{015f}' => "s",
        '\u{0160}' => "S",
        '\u{0161}' => "s",
        '\u{0162}' => "T",
        '\u{0163}' => "t",
        '\u{0164}' => "T",
        '\u{0165}' => "t",
        '\u{0168}' => "U",
        '\u{0169}' => "u",
        '\u{016a}' => "U",
        '\u{016b}' => "u",
        '\u{016c}' => "U",
        '\u{016d}' => "u",
        '\u{016e}' => "U",
        '\u{016f}' => "u",
        '\u{0170}' => "U",
        '\u{0171}' => "u",
        '\u{0172}' => "U",
        '\u{0173}' => "u",
        '\u{0174}' => "W",
        '\u{0175}' => "w",
        '\u{0176}' => "Y",
        '\u{0177}' => "y",
        '\u{0178}' => "Y",
        '\u{0179}' => "Z",
        '\u{017a}' => "z",
        '\u{017b}' => "Z",
        '\u{017c}' => "z",
        '\u{017d}' => "Z",
        '\u{017e}' => "z",
        '\u{01a0}' => "O",
        '\u{01a1}' => "o",
        '\u{01af}' => "U",
        '\u{01b0}' => "u",
        '\u{01cd}' => "A",
        '\u{01ce}' => "a",
        '\u{01cf}' => "I",
        '\u{01d0}' => "i",
        '\u{01d1}' => "O",
        '\u{01d2}' => "o",
        '\u{01d3}' => "U",
        '\u{01d4}' => "u",
        '\u{01d5}' => "U",
        '\u{01d6}' => "u",
        '\u{01d7}' => "U",
        '\u{01d8}' => "u",
        '\u{01d9}' => "U",
        '\u{01da}' => "u",
        '\u{01db}' => "U",
        '\u{01dc}' => "u",
        '\u{01de}' => "A",
        '\u{01df}' => "a",
        '\u{01e0}' => "A",
        '\u{01e1}' => "a",
        '\u{01e2}' => "Æ",
        '\u{01e3}' => "æ",
        '\u{01e6}' => "G",
        '\u{01e7}' => "g",
        '\u{01e8}' => "K",
        '\u{01e9}' => "k",
        '\u{01ea}' => "O",
        '\u{01eb}' => "o",
        '\u{01ec}' => "O",
        '\u{01ed}' => "o",
        '\u{01ee}' => "Ʒ",
        '\u{01ef}' => "ʒ",
        '\u{01f0}' => "j",
        '\u{01f4}' => "G",
        '\u{01f5}' => "g",
        '\u{01f8}' => "N",
        '\u{01f9}' => "n",
        '\u{01fa}' => "A",
        '\u{01fb}' => "a",
        '\u{01fc}' => "Æ",
        '\u{01fd}' => "æ",
        '\u{01fe}' => "Ø",
        '\u{01ff}' => "ø",
        '\u{0200}' => "A",
        '\u{0201}' => "a",
        '\u{0202}' => "A",
        '\u{0203}' => "a",
        '\u{0204}' => "E",
        '\u{0205}' => "e",
        '\u{0206}' => "E",
        '\u{0207}' => "e",
        '\u{0208}' => "I",
        '\u{0209}' => "i",
        '\u{020a}' => "I",
        '\u{020b}' => "i",
        '\u{020c}' => "O",
        '\u{020d}' => "o",
        '\u{020e}' => "O",
        '\u{020f}' => "o",
        '\u{0210}' => "R",
        '\u{0211}' => "r",
        '\u{0212}' => "R",
        '\u{0213}' => "r",
        '\u{0214}' => "U",
        '\u{0215}' => "u",
        '\u{0216}' => "U",
        '\u{0217}' => "u",
        '\u{0218}' => "S",
        '\u{0219}' => "s",
        '\u{021a}' => "T",
        '\u{021b}' => "t",
        '\u{021e}' => "H",
        '\u{021f}' => "h",
        '\u{0226}' => "A",
        '\u{0227}' => "a",
        '\u{0228}' => "E",
        '\u{0229}' => "e",
        '\u{022a}' => "O",
        '\u{022b}' => "o",
        '\u{022c}' => "O",
        '\u{022d}' => "o",
        '\u{022e}' => "O",
        '\u{022f}' => "o",
        '\u{0230}' => "O",
        '\u{0231}' => "o",
        '\u{0232}' => "Y",
        '\u{0233}' => "y",
        '\u{0386}' => "Α",
        '\u{0388}' => "Ε",
        '\u{0389}' => "Η",
        '\u{038a}' => "Ι",
        '\u{038c}' => "Ο",
        '\u{038e}' => "Υ",
        '\u{038f}' => "Ω",
        '\u{0390}' => "ι",
        '\u{03aa}' => "Ι",
        '\u{03ab}' => "Υ",
        '\u{03ac}' => "α",
        '\u{03ad}' => "ε",
        '\u{03ae}' => "η",
        '\u{03af}' => "ι",
        '\u{03b0}' => "υ",
        '\u{03ca}' => "ι",
        '\u{03cb}' => "υ",
        '\u{03cc}' => "ο",
        '\u{03cd}' => "υ",
        '\u{03ce}' => "ω",
        '\u{03d3}' => "ϒ",
        '\u{03d4}' => "ϒ",
        '\u{0400}' => "Е",
        '\u{0401}' => "Е",
        '\u{0403}' => "Г",
        '\u{0407}' => "І",
        '\u{040c}' => "К",
        '\u{040d}' => "И",
        '\u{040e}' => "У",
        '\u{0419}' => "И",
        '\u{0439}' => "и",
        '\u{0450}' => "е",
        '\u{0451}' => "е",
        '\u{0453}' => "г",
        '\u{0457}' => "і",
        '\u{045c}' => "к",
        '\u{045d}' => "и",
        '\u{045e}' => "у",
        '\u{0476}' => "Ѵ",
        '\u{0477}' => "ѵ",
        '\u{04c1}' => "Ж",
        '\u{04c2}' => "ж",
        '\u{04d0}' => "А",
        '\u{04d1}' => "а",
        '\u{04d2}' => "А",
        '\u{04d3}' => "а",
        '\u{04d6}' => "Е",
        '\u{04d7}' => "е",
        '\u{04da}' => "Ә",
        '\u{04db}' => "ә",
        '\u{04dc}' => "Ж",
        '\u{04dd}' => "ж",
        '\u{04de}' => "З",
        '\u{04df}' => "з",
        '\u{04e2}' => "И",
        '\u{04e3}' => "и",
        '\u{04e4}' => "И",
        '\u{04e5}' => "и",
        '\u{04e6}' => "О",
        '\u{04e7}' => "о",
        '\u{04ea}' => "Ө",
        '\u{04eb}' => "ө",
        '\u{04ec}' => "Э",
        '\u{04ed}' => "э",
        '\u{04ee}' => "У",
        '\u{04ef}' => "у",
        '\u{04f0}' => "У",
        '\u{04f1}' => "у",
        '\u{04f2}' => "У",
        '\u{04f3}' => "у",
        '\u{04f4}' => "Ч",
        '\u{04f5}' => "ч",
        '\u{04f8}' => "Ы",
        '\u{04f9}' => "ы",
        '\u{1e00}' => "A",
        '\u{1e01}' => "a",
        '\u{1e02}' => "B",
        '\u{1e03}' => "b",
        '\u{1e04}' => "B",
        '\u{1e05}' => "b",
        '\u{1e06}' => "B",
        '\u{1e07}' => "b",
        '\u{1e08}' => "C",
        '\u{1e09}' => "c",
        '\u{1e0a}' => "D",
        '\u{1e0b}' => "d",
        '\u{1e0c}' => "D",
        '\u{1e0d}' => "d",
        '\u{1e0e}' => "D",
        '\u{1e0f}' => "d",
        '\u{1e10}' => "D",
        '\u{1e11}' => "d",
        '\u{1e12}' => "D",
        '\u{1e13}' => "d",
        '\u{1e14}' => "E",
        '\u{1e15}' => "e",
        '\u{1e16}' => "E",
        '\u{1e17}' => "e",
        '\u{1e18}' => "E",
        '\u{1e19}' => "e",
        '\u{1e1a}' => "E",
        '\u{1e1b}' => "e",
        '\u{1e1c}' => "E",
        '\u{1e1d}' => "e",
        '\u{1e1e}' => "F",
        '\u{1e1f}' => "f",
        '\u{1e20}' => "G",
        '\u{1e21}' => "g",
        '\u{1e22}' => "H",
        '\u{1e23}' => "h",
        '\u{1e24}' => "H",
        '\u{1e25}' => "h",
        '\u{1e26}' => "H",
        '\u{1e27}' => "h",
        '\u{1e28}' => "H",
        '\u{1e29}' => "h",
        '\u{1e2a}' => "H",
        '\u{1e2b}' => "h",
        '\u{1e2c}' => "I",
        '\u{1e2d}' => "i",
        '\u{1e2e}' => "I",
        '\u{1e2f}' => "i",
        '\u{1e30}' => "K",
        '\u{1e31}' => "k",
        '\u{1e32}' => "K",
        '\u{1e33}' => "k",
        '\u{1e34}' => "K",
        '\u{1e35}' => "k",
        '\u{1e36}' => "L",
        '\u{1e37}' => "l",
        '\u{1e38}' => "L",
        '\u{1e39}' => "l",
        '\u{1e3a}' => "L",
        '\u{1e3b}' => "l",
        '\u{1e3c}' => "L",
        '\u{1e3d}' => "l",
        '\u{1e3e}' => "M",
        '\u{1e3f}' => "m",
        '\u{1e40}' => "M",
        '\u{1e41}' => "m",
        '\u{1e42}' => "M",
        '\u{1e43}' => "m",
        '\u{1e44}' => "N",
        '\u{1e45}' => "n",
        '\u{1e46}' => "N",
        '\u{1e47}' => "n",
        '\u{1e48}' => "N",
        '\u{1e49}' => "n",
        '\u{1e4a}' => "N",
        '\u{1e4b}' => "n",
        '\u{1e4c}' => "O",
        '\u{1e4d}' => "o",
        '\u{1e4e}' => "O",
        '\u{1e4f}' => "o",
        '\u{1e50}' => "O",
        '\u{1e51}' => "o",
        '\u{1e52}' => "O",
        '\u{1e53}' => "o",
        '\u{1e54}' => "P",
        '\u{1e55}' => "p",
        '\u{1e56}' => "P",
        '\u{1e57}' => "p",
        '\u{1e58}' => "R",
        '\u{1e59}' => "r",
        '\u{1e5a}' => "R",
        '\u{1e5b}' => "r",
        '\u{1e5c}' => "R",
        '\u{1e5d}' => "r",
        '\u{1e5e}' => "R",
        '\u{1e5f}' => "r",
        '\u{1e60}' => "S",
        '\u{1e61}' => "s",
        '\u{1e62}' => "S",
        '\u{1e63}' => "s",
        '\u{1e64}' => "S",
        '\u{1e65}' => "s",
        '\u{1e66}' => "S",
        '\u{1e67}' => "s",
        '\u{1e68}' => "S",
        '\u{1e69}' => "s",
        '\u{1e6a}' => "T",
        '\u{1e6b}' => "t",
        '\u{1e6c}' => "T",
        '\u{1e6d}' => "t",
        '\u{1e6e}' => "T",
        '\u{1e6f}' => "t",
        '\u{1e70}' => "T",
        '\u{1e71}' => "t",
        '\u{1e72}' => "U",
        '\u{1e73}' => "u",
        '\u{1e74}' => "U",
        '\u{1e75}' => "u",
        '\u{1e76}' => "U",
        '\u{1e77}' => "u",
        '\u{1e78}' => "U",
        '\u{1e79}' => "u",
        '\u{1e7a}' => "U",
        '\u{1e7b}' => "u",
        '\u{1e7c}' => "V",
        '\u{1e7d}' => "v",
        '\u{1e7e}' => "V",
        '\u{1e7f}' => "v",
        '\u{1e80}' => "W",
        '\u{1e81}' => "w",
        '\u{1e82}' => "W",
        '\u{1e83}' => "w",
        '\u{1e84}' => "W",
        '\u{1e85}' => "w",
        '\u{1e86}' => "W",
        '\u{1e87}' => "w",
        '\u{1e88}' => "W",
        '\u{1e89}' => "w",
        '\u{1e8a}' => "X",
        '\u{1e8b}' => "x",
        '\u{1e8c}' => "X",
        '\u{1e8d}' => "x",
        '\u{1e8e}' => "Y",
        '\u{1e8f}' => "y",
        '\u{1e90}' => "Z",
        '\u{1e91}' => "z",
        '\u{1e92}' => "Z",
        '\u{1e93}' => "z",
        '\u{1e94}' => "Z",
        '\u{1e95}' => "z",
        '\u{1e96}' => "h",
        '\u{1e97}' => "t",
        '\u{1e98}' => "w",
        '\u{1e99}' => "y",
        '\u{1e9b}' => "ſ",
        '\u{1ea0}' => "A",
        '\u{1ea1}' => "a",
        '\u{1ea2}' => "A",
        '\u{1ea3}' => "a",
        '\u{1ea4}' => "A",
        '\u{1ea5}' => "a",
        '\u{1ea6}' => "A",
        '\u{1ea7}' => "a",
        '\u{1ea8}' => "A",
        '\u{1ea9}' => "a",
        '\u{1eaa}' => "A",
        '\u{1eab}' => "a",
        '\u{1eac}' => "A",
        '\u{1ead}' => "a",
        '\u{1eae}' => "A",
        '\u{1eaf}' => "a",
        '\u{1eb0}' => "A",
        '\u{1eb1}' => "a",
        '\u{1eb2}' => "A",
        '\u{1eb3}' => "a",
        '\u{1eb4}' => "A",
        '\u{1eb5}' => "a",
        '\u{1eb6}' => "A",
        '\u{1eb7}' => "a",
        '\u{1eb8}' => "E",
        '\u{1eb9}' => "e",
        '\u{1eba}' => "E",
        '\u{1ebb}' => "e",
        '\u{1ebc}' => "E",
        '\u{1ebd}' => "e",
        '\u{1ebe}' => "E",
        '\u{1ebf}' => "e",
        '\u{1ec0}' => "E",
        '\u{1ec1}' => "e",
        '\u{1ec2}' => "E",
        '\u{1ec3}' => "e",
        '\u{1ec4}' => "E",
        '\u{1ec5}' => "e",
        '\u{1ec6}' => "E",
        '\u{1ec7}' => "e",
        '\u{1ec8}' => "I",
        '\u{1ec9}' => "i",
        '\u{1eca}' => "I",
        '\u{1ecb}' => "i",
        '\u{1ecc}' => "O",
        '\u{1ecd}' => "o",
        '\u{1ece}' => "O",
        '\u{1ecf}' => "o",
        '\u{1ed0}' => "O",
        '\u{1ed1}' => "o",
        '\u{1ed2}' => "O",
        '\u{1ed3}' => "o",
        '\u{1ed4}' => "O",
        '\u{1ed5}' => "o",
        '\u{1ed6}' => "O",
        '\u{1ed7}' => "o",
        '\u{1ed8}' => "O",
        '\u{1ed9}' => "o",
        '\u{1eda}' => "O",
        '\u{1edb}' => "o",
        '\u{1edc}' => "O",
        '\u{1edd}' => "o",
        '\u{1ede}' => "O",
        '\u{1edf}' => "o",
        '\u{1ee0}' => "O",
        '\u{1ee1}' => "o",
        '\u{1ee2}' => "O",
        '\u{1ee3}' => "o",
        '\u{1ee4}' => "U",
        '\u{1ee5}' => "u",
        '\u{1ee6}' => "U",
        '\u{1ee7}' => "u",
        '\u{1ee8}' => "U",
        '\u{1ee9}' => "u",
        '\u{1eea}' => "U",
        '\u{1eeb}' => "u",
        '\u{1eec}' => "U",
        '\u{1eed}' => "u",
        '\u{1eee}' => "U",
        '\u{1eef}' => "u",
        '\u{1ef0}' => "U",
        '\u{1ef1}' => "u",
        '\u{1ef2}' => "Y",
        '\u{1ef3}' => "y",
        '\u{1ef4}' => "Y",
        '\u{1ef5}' => "y",
        '\u{1ef6}' => "Y",
        '\u{1ef7}' => "y",
        '\u{1ef8}' => "Y",
        '\u{1ef9}' => "y",
        _ => return None,
    })
}

/// Normalize text for matching: lowercase, decompose, strip marks.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        for lowered in ch.to_lowercase() {
            if is_combining_mark(lowered) {
                continue;
            }
            match decomposition(lowered) {
                Some(base) => out.push_str(base),
                None => out.push(lowered),
            }
        }
    }
    out
}

/// Tokenize normalized text into maximal alphanumeric runs.
fn tokenize(normalized: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in normalized.chars() {
        if ch.is_alphanumeric() {
            current.push(ch);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// A rule phrase prepared for matching.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Phrase {
    /// The rule entry exactly as written in the pack data.
    display: String,
    tokens: Vec<String>,
    joined: String,
}

impl Phrase {
    /// Build a phrase from a raw rule entry. `None` when the entry
    /// normalizes to zero tokens (a loader error, never a no-op).
    fn new(display: &str) -> Option<Self> {
        let tokens = tokenize(&normalize(display));
        if tokens.is_empty() {
            return None;
        }
        let joined = tokens.concat();
        Some(Self {
            display: display.to_owned(),
            tokens,
            joined,
        })
    }

    /// The phrase's identity key: its normalized tokens concatenated.
    #[allow(dead_code)]
    fn key(&self) -> &str {
        &self.joined
    }
}

/// Identity key of an arbitrary identifier string, per [`Phrase::key`].
fn joined_key(text: &str) -> String {
    tokenize(&normalize(text)).concat()
}

/// Strip one trailing `s` from tokens longer than three characters.
fn plural_fold(token: &str) -> &str {
    if token.chars().count() > 3 && token.ends_with('s') {
        &token[..token.len() - 1]
    } else {
        token
    }
}

fn token_eq(left: &str, right: &str, fold_plural: bool) -> bool {
    left == right || (fold_plural && plural_fold(left) == plural_fold(right))
}

fn sequence_match(subject: &[String], start: usize, phrase: &Phrase, fold: bool) -> bool {
    if start + phrase.tokens.len() > subject.len() {
        return false;
    }
    phrase
        .tokens
        .iter()
        .enumerate()
        .all(|(offset, token)| token_eq(&subject[start + offset], token, fold))
}

fn joined_match(subject: &[String], start: usize, phrase: &Phrase, fold: bool) -> bool {
    phrase.tokens.len() > 1 && token_eq(&subject[start], &phrase.joined, fold)
}

fn split_letter_match(subject: &[String], start: usize, phrase: &Phrase, fold: bool) -> bool {
    let target_len = phrase.joined.chars().count();
    let mut spelled = String::new();
    let mut consumed = 0usize;
    for token in &subject[start..] {
        if token.chars().count() != 1 {
            break;
        }
        spelled.push_str(token);
        consumed += 1;
        let spelled_len = spelled.chars().count();
        if spelled_len > target_len + 1 {
            return false;
        }
        if consumed >= 2 && spelled_len >= target_len && token_eq(&spelled, &phrase.joined, fold) {
            return true;
        }
    }
    false
}

/// Whether `phrase` matches anywhere in the subject token stream.
fn phrase_matches(subject: &[String], phrase: &Phrase, fold_plural: bool) -> bool {
    (0..subject.len()).any(|start| {
        sequence_match(subject, start, phrase, fold_plural)
            || joined_match(subject, start, phrase, fold_plural)
            || split_letter_match(subject, start, phrase, fold_plural)
    })
}

// ---------------------------------------------------------------------
// Pack loading. The pack is embedded from `pack/ntranch/`; loading is
// fail-closed — a missing data file, malformed JSON, or a rule entry
// that normalizes to nothing is an error. A pack never loads
// partially.
// ---------------------------------------------------------------------

/// The pack's files, embedded at build time: (file name, contents).
const PACK_FILES: [(&str, &str); 9] = [
    ("pack.json", include_str!("../pack/ntranch/pack.json")),
    (
        "owner_name_tokens.json",
        include_str!("../pack/ntranch/owner_name_tokens.json"),
    ),
    (
        "blocklist_terms.json",
        include_str!("../pack/ntranch/blocklist_terms.json"),
    ),
    (
        "lane_profiles.json",
        include_str!("../pack/ntranch/lane_profiles.json"),
    ),
    (
        "character_models.json",
        include_str!("../pack/ntranch/character_models.json"),
    ),
    (
        "license_records.json",
        include_str!("../pack/ntranch/license_records.json"),
    ),
    (
        "lightshow_cast.json",
        include_str!("../pack/ntranch/lightshow_cast.json"),
    ),
    (
        "strobe_cast.json",
        include_str!("../pack/ntranch/strobe_cast.json"),
    ),
    ("audit.jsonl", include_str!("../pack/ntranch/audit.jsonl")),
];

fn pack_file(name: &str) -> Option<&'static str> {
    PACK_FILES
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, contents)| *contents)
}

/// Provenance of one loaded rule data file (the `gate_status`
/// property carried over from pratique).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSource {
    /// File name inside the pack directory.
    pub file: String,
    /// SHA-256 of the file bytes, lowercase hex.
    pub sha256: String,
    /// File size in bytes.
    pub bytes: usize,
}

/// Per-check gate mode. The flip mechanism is pack data only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Findings are reported with `would_deny`; verdict stays allow.
    #[default]
    Audit,
    /// Findings deny the subject.
    Enforce,
}

impl Mode {
    /// Parse the pack-data spelling (`audit` / `enforce`).
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "audit" => Some(Mode::Audit),
            "enforce" => Some(Mode::Enforce),
            _ => None,
        }
    }

    /// The pack-data spelling of this mode.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Audit => "audit",
            Mode::Enforce => "enforce",
        }
    }
}

impl Serialize for Mode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Kind of check a pack entry wires up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckKind {
    CastLaw,
    NameRule,
    TermList,
    LaneStamp,
    TwoModel,
    LicenseRecord,
}

impl CheckKind {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "cast_law" => Some(CheckKind::CastLaw),
            "name_rule" => Some(CheckKind::NameRule),
            "term_list" => Some(CheckKind::TermList),
            "lane_stamp" => Some(CheckKind::LaneStamp),
            "two_model" => Some(CheckKind::TwoModel),
            "license_record" => Some(CheckKind::LicenseRecord),
            _ => None,
        }
    }

    /// Machine-readable reason code emitted when this kind finds a match.
    fn reason_code(self) -> &'static str {
        match self {
            CheckKind::CastLaw => "CAST_LAW_DENIED_NAME",
            CheckKind::NameRule => "NAME_RULE_OWNER_NAME",
            CheckKind::TermList => "TERM_LIST_DENIED_TERM",
            CheckKind::LaneStamp => "LANE_STAMP_INVALID",
            CheckKind::TwoModel => "TWO_MODEL_VIOLATION",
            CheckKind::LicenseRecord => "LICENSE_GATE_FAILED",
        }
    }

    /// Whether this kind compares tokens under the plural fold.
    fn folds_plural(self) -> bool {
        matches!(self, CheckKind::TermList)
    }

    /// Whether this kind evaluates asset subjects rather than text.
    fn is_asset(self) -> bool {
        matches!(
            self,
            CheckKind::LaneStamp | CheckKind::TwoModel | CheckKind::LicenseRecord
        )
    }
}

/// A license determination's standing, as recorded in pack data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LicenseStatus {
    Clear,
    Blocked,
    Undetermined,
}

impl LicenseStatus {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "clear" => Some(LicenseStatus::Clear),
            "blocked" => Some(LicenseStatus::Blocked),
            "undetermined" => Some(LicenseStatus::Undetermined),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            LicenseStatus::Clear => "clear",
            LicenseStatus::Blocked => "blocked",
            LicenseStatus::Undetermined => "undetermined",
        }
    }
}

/// One character's canonical model set, from pack data.
#[derive(Debug, Clone)]
struct CharacterEntry {
    /// Character name as written in the pack data (carried for
    /// parity with the pack record; evaluation binds by key).
    #[allow(dead_code)]
    name: String,
    key: String,
    models: Vec<String>,
    model_keys: Vec<String>,
}

/// One license determination on record, from pack data.
#[derive(Debug, Clone)]
struct LicenseEntry {
    family: String,
    key: String,
    status: LicenseStatus,
    #[allow(dead_code)]
    basis: String,
}

/// One check as loaded: wiring plus its rule data.
#[derive(Debug, Clone)]
struct LoadedCheck {
    id: String,
    kind: CheckKind,
    enabled: bool,
    mode: Mode,
    applies_lanes: Vec<String>,
    applies_kinds: Vec<String>,
    /// Cast law: names legitimate in scope. Informational; never
    /// denied by the check.
    #[allow(dead_code)]
    allowed_phrases: Vec<Phrase>,
    /// Phrases whose presence is a finding.
    denied_phrases: Vec<Phrase>,
    /// Lane-stamp data: identity keys of the declared profiles.
    profiles: Vec<String>,
    /// Two-model data: canonical model sets by character.
    characters: Vec<CharacterEntry>,
    /// License data: determinations on record by family.
    licenses: Vec<LicenseEntry>,
}

#[derive(Deserialize)]
struct PackMeta {
    pack_id: String,
    lane: String,
    version: String,
    checks: Vec<CheckMeta>,
}

#[derive(Deserialize)]
struct CheckMeta {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    mode: String,
    enabled: bool,
    applies_to: AppliesTo,
    tokens_file: Option<String>,
    terms_file: Option<String>,
    allowed_names_file: Option<String>,
    denied_names_file: Option<String>,
    profiles_file: Option<String>,
    models_file: Option<String>,
    licenses_file: Option<String>,
}

#[derive(Deserialize)]
struct AppliesTo {
    lanes: Vec<String>,
    kinds: Vec<String>,
}

#[derive(Deserialize)]
struct LicenseMeta {
    family: String,
    status: String,
    #[serde(default)]
    basis: String,
}

/// Errors the intake gate can return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntakeError {
    /// Subject exceeded the size bound.
    SubjectTooLarge {
        /// Actual subject size in bytes.
        bytes: usize,
        /// Configured maximum in bytes.
        max: usize,
    },
    /// The embedded pack failed to load; the gate never loads partially.
    PackMalformed(String),
}

impl fmt::Display for IntakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IntakeError::SubjectTooLarge { bytes, max } => {
                write!(f, "subject is {bytes} bytes, over the {max}-byte bound")
            }
            IntakeError::PackMalformed(why) => write!(f, "intake pack is malformed: {why}"),
        }
    }
}

impl std::error::Error for IntakeError {}

fn malformed(why: impl Into<String>) -> IntakeError {
    IntakeError::PackMalformed(why.into())
}

fn required_file(
    check: &CheckMeta,
    name: Option<&String>,
    field: &str,
) -> Result<String, IntakeError> {
    let name = name.ok_or_else(|| malformed(format!("check {}: missing {field}", check.id)))?;
    pack_file(name).map(str::to_owned).ok_or_else(|| {
        malformed(format!(
            "check {}: pack file {name} is not embedded",
            check.id
        ))
    })
}

fn phrase_list(check: &CheckMeta, name: &str, raw: &str) -> Result<Vec<Phrase>, IntakeError> {
    let entries: Vec<String> = serde_json::from_str(raw).map_err(|e| {
        malformed(format!(
            "check {}: {name} is not a string list: {e}",
            check.id
        ))
    })?;
    let mut phrases = Vec::with_capacity(entries.len());
    for entry in &entries {
        phrases.push(Phrase::new(entry).ok_or_else(|| {
            malformed(format!(
                "check {}: entry {entry:?} in {name} normalizes to nothing",
                check.id
            ))
        })?);
    }
    if phrases.is_empty() {
        return Err(malformed(format!("check {}: {name} is empty", check.id)));
    }
    Ok(phrases)
}

// ---------------------------------------------------------------------
// Subjects and verdicts.
// ---------------------------------------------------------------------

/// A text subject presented to the gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSubject {
    /// Raw subject text (bounded by [`SUBJECT_BYTES_MAX`]).
    pub text: String,
    /// Subject lane tag (e.g. `ntranch`, `qompass`).
    pub lane: String,
    /// Subject kind tag (e.g. `strobe`, `generic`).
    pub kind: String,
}

impl TextSubject {
    /// Build a subject, enforcing the size bound.
    ///
    /// # Errors
    /// Returns [`IntakeError::SubjectTooLarge`] over [`SUBJECT_BYTES_MAX`].
    pub fn new(text: String, lane: String, kind: String) -> Result<Self, IntakeError> {
        if text.len() > SUBJECT_BYTES_MAX {
            return Err(IntakeError::SubjectTooLarge {
                bytes: text.len(),
                max: SUBJECT_BYTES_MAX,
            });
        }
        Ok(Self { text, lane, kind })
    }

    /// SHA-256 of the subject text — the only form of this subject an
    /// audit record ever stores.
    #[must_use]
    pub fn audit_hash(&self) -> String {
        sha256_hex(self.text.as_bytes())
    }
}

/// An asset subject presented to the gate: structured metadata about
/// one asset, not prose. The same fields serve registration
/// ([`IntakeGate::decide_asset`]) and the upload gate
/// ([`IntakeGate::decide_upload`]); which checks run is decided by
/// the pack's `applies_to` scopes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetSubject {
    /// Subject lane tag (e.g. `ntranch`).
    pub lane: String,
    /// The lane/profile stamp the asset carries, spelled as carried
    /// (expected form: `<lane>/<profile>`). `None` = unstamped.
    pub stamp: Option<String>,
    /// Character the asset names, if any. `None` = the two-model rule
    /// has nothing to bind to and does not apply.
    pub character: Option<String>,
    /// Model identifiers the asset references.
    pub models: Vec<String>,
    /// Model/dataset family the asset derives from (upload gate).
    /// `None` = no family claimed.
    pub family: Option<String>,
}

impl AssetSubject {
    /// Build an asset subject, enforcing the size bound over its
    /// canonical serialization (the same bytes the audit hash covers).
    ///
    /// # Errors
    /// Returns [`IntakeError::SubjectTooLarge`] over [`SUBJECT_BYTES_MAX`].
    pub fn new(
        lane: String,
        stamp: Option<String>,
        character: Option<String>,
        models: Vec<String>,
        family: Option<String>,
    ) -> Result<Self, IntakeError> {
        let subject = Self {
            lane,
            stamp,
            character,
            models,
            family,
        };
        let bytes = subject.canonical_bytes().len();
        if bytes > SUBJECT_BYTES_MAX {
            return Err(IntakeError::SubjectTooLarge {
                bytes,
                max: SUBJECT_BYTES_MAX,
            });
        }
        Ok(subject)
    }

    /// The canonical byte form of this subject: its JSON serialization
    /// in field order. Deterministic for a given subject value.
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        // Serialization of plain strings/options/vecs cannot fail.
        serde_json::to_vec(self).unwrap_or_default()
    }

    /// SHA-256 of the canonical bytes — the only form of this subject
    /// an audit record ever stores.
    #[must_use]
    pub fn audit_hash(&self) -> String {
        sha256_hex(&self.canonical_bytes())
    }
}

/// Overall or per-check verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// The subject (or check) passes.
    Allow,
    /// The subject (or check) is refused.
    Deny,
}

/// One check's outcome inside an [`IntakeDecision`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckVerdict {
    /// Check identifier from the pack.
    pub check_id: String,
    /// Whether the check applied to this subject's lane/kind.
    pub applicable: bool,
    /// Effective mode the check ran under.
    pub mode: Mode,
    /// This check's verdict.
    pub verdict: Verdict,
    /// True when the check found a match (it would deny under enforce).
    pub would_deny: bool,
    /// Machine-readable reason codes (`OK` when clean).
    pub reason_codes: Vec<String>,
    /// Rule entries that matched, spelled as written in the pack data.
    pub matched_terms: Vec<String>,
}

/// The gate's full answer for one subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IntakeDecision {
    /// Pack that produced this decision.
    pub pack_id: String,
    /// Lane of the pack that produced this decision.
    pub pack_lane: String,
    /// Lane tag of the subject.
    pub subject_lane: String,
    /// Kind tag of the subject.
    pub subject_kind: String,
    /// SHA-256 of the subject — the only subject form an audit
    /// record stores.
    pub subject_sha256: String,
    /// Deny only when an applicable enforce-mode check found a match.
    pub overall: Verdict,
    /// Per-check outcomes, enabled checks only, in pack order.
    pub checks: Vec<CheckVerdict>,
}

// ---------------------------------------------------------------------
// The gate.
// ---------------------------------------------------------------------

/// The loaded ntranch intake gate.
#[derive(Debug, Clone)]
pub struct IntakeGate {
    pack_id: String,
    lane: String,
    version: String,
    checks: Vec<LoadedCheck>,
    sources: Vec<RuleSource>,
}

impl IntakeGate {
    /// Load the embedded ntranch pack. Fail-closed: any defect in the
    /// embedded data is an error, never a partial gate.
    ///
    /// # Errors
    /// Returns [`IntakeError::PackMalformed`] on any pack defect.
    pub fn ntranch() -> Result<Self, IntakeError> {
        let mut sources = Vec::with_capacity(PACK_FILES.len());
        for (name, contents) in PACK_FILES {
            sources.push(RuleSource {
                file: name.to_owned(),
                sha256: sha256_hex(contents.as_bytes()),
                bytes: contents.len(),
            });
        }
        let meta_raw = pack_file("pack.json").ok_or_else(|| malformed("pack.json missing"))?;
        let meta: PackMeta = serde_json::from_str(meta_raw)
            .map_err(|e| malformed(format!("pack.json does not parse: {e}")))?;
        let mut checks = Vec::with_capacity(meta.checks.len());
        for check in &meta.checks {
            checks.push(load_check(check)?);
        }
        Ok(Self {
            pack_id: meta.pack_id,
            lane: meta.lane,
            version: meta.version,
            checks,
            sources,
        })
    }

    /// Pack identifier, as written in the pack data.
    #[must_use]
    pub fn pack_id(&self) -> &str {
        &self.pack_id
    }

    /// Pack version, as written in the pack data.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Per-file provenance of the loaded pack (SHA-256 + size).
    #[must_use]
    pub fn provenance(&self) -> &[RuleSource] {
        &self.sources
    }

    /// Decide one text subject. Pure: no I/O, no clock. An empty
    /// subject is valid input and passes every check (there is
    /// nothing to match).
    ///
    /// # Errors
    /// Returns [`IntakeError::SubjectTooLarge`] over the bound.
    pub fn decide_text(&self, subject: &TextSubject) -> Result<IntakeDecision, IntakeError> {
        if subject.text.len() > SUBJECT_BYTES_MAX {
            return Err(IntakeError::SubjectTooLarge {
                bytes: subject.text.len(),
                max: SUBJECT_BYTES_MAX,
            });
        }
        let tokens = tokenize(&normalize(&subject.text));
        let checks: Vec<CheckVerdict> = self
            .checks
            .iter()
            .filter(|check| check.enabled && !check.kind.is_asset())
            .map(|check| evaluate_text_check(check, subject, &tokens))
            .collect();
        Ok(self.decision(&subject.lane, &subject.kind, subject.audit_hash(), checks))
    }

    /// Decide an asset registration subject (kind `asset`): the
    /// pack's asset checks whose scope covers registrations — lane
    /// stamp and two-model in the shipped pack. Pure.
    ///
    /// # Errors
    /// Returns [`IntakeError::SubjectTooLarge`] over the bound.
    pub fn decide_asset(&self, subject: &AssetSubject) -> Result<IntakeDecision, IntakeError> {
        self.decide_asset_kind(subject, "asset")
    }

    /// Decide an upload subject (kind `upload`): every asset check
    /// whose scope covers uploads — in the shipped pack, lane stamp
    /// and two-model plus the license record check. This is the gate
    /// entry point the upload path invokes before an upload. Pure.
    ///
    /// # Errors
    /// Returns [`IntakeError::SubjectTooLarge`] over the bound.
    pub fn decide_upload(&self, subject: &AssetSubject) -> Result<IntakeDecision, IntakeError> {
        self.decide_asset_kind(subject, "upload")
    }

    fn decide_asset_kind(
        &self,
        subject: &AssetSubject,
        kind_tag: &str,
    ) -> Result<IntakeDecision, IntakeError> {
        let bytes = subject.canonical_bytes().len();
        if bytes > SUBJECT_BYTES_MAX {
            return Err(IntakeError::SubjectTooLarge {
                bytes,
                max: SUBJECT_BYTES_MAX,
            });
        }
        let checks: Vec<CheckVerdict> = self
            .checks
            .iter()
            .filter(|check| check.enabled && check.kind.is_asset())
            .map(|check| evaluate_asset_check(check, &self.lane, subject, kind_tag))
            .collect();
        Ok(self.decision(&subject.lane, kind_tag, subject.audit_hash(), checks))
    }

    fn decision(
        &self,
        subject_lane: &str,
        subject_kind: &str,
        subject_sha256: String,
        checks: Vec<CheckVerdict>,
    ) -> IntakeDecision {
        let overall = if checks.iter().any(|check| check.verdict == Verdict::Deny) {
            Verdict::Deny
        } else {
            Verdict::Allow
        };
        IntakeDecision {
            pack_id: self.pack_id.clone(),
            pack_lane: self.lane.clone(),
            subject_lane: subject_lane.to_owned(),
            subject_kind: subject_kind.to_owned(),
            subject_sha256,
            overall,
            checks,
        }
    }
}

fn load_check(check: &CheckMeta) -> Result<LoadedCheck, IntakeError> {
    let kind = CheckKind::parse(&check.kind)
        .ok_or_else(|| malformed(format!("check {}: unknown type {:?}", check.id, check.kind)))?;
    let mode = Mode::parse(&check.mode)
        .ok_or_else(|| malformed(format!("check {}: unknown mode {:?}", check.id, check.mode)))?;
    let mut loaded = LoadedCheck {
        id: check.id.clone(),
        kind,
        enabled: check.enabled,
        mode,
        applies_lanes: check.applies_to.lanes.clone(),
        applies_kinds: check.applies_to.kinds.clone(),
        allowed_phrases: Vec::new(),
        denied_phrases: Vec::new(),
        profiles: Vec::new(),
        characters: Vec::new(),
        licenses: Vec::new(),
    };
    match kind {
        CheckKind::CastLaw => {
            if let Some(name) = &check.allowed_names_file {
                let raw = required_file(check, Some(name), "allowed_names_file")?;
                loaded.allowed_phrases = phrase_list(check, name, &raw)?;
            }
            let name = check.denied_names_file.as_deref().ok_or_else(|| {
                malformed(format!("check {}: missing denied_names_file", check.id))
            })?;
            let raw = required_file(check, check.denied_names_file.as_ref(), "denied_names_file")?;
            loaded.denied_phrases = phrase_list(check, name, &raw)?;
        }
        CheckKind::NameRule => {
            let name = check
                .tokens_file
                .as_deref()
                .ok_or_else(|| malformed(format!("check {}: missing tokens_file", check.id)))?;
            let raw = required_file(check, check.tokens_file.as_ref(), "tokens_file")?;
            loaded.denied_phrases = phrase_list(check, name, &raw)?;
        }
        CheckKind::TermList => {
            let name = check
                .terms_file
                .as_deref()
                .ok_or_else(|| malformed(format!("check {}: missing terms_file", check.id)))?;
            let raw = required_file(check, check.terms_file.as_ref(), "terms_file")?;
            loaded.denied_phrases = phrase_list(check, name, &raw)?;
        }
        CheckKind::LaneStamp => {
            let name = check
                .profiles_file
                .as_deref()
                .ok_or_else(|| malformed(format!("check {}: missing profiles_file", check.id)))?;
            let raw = required_file(check, check.profiles_file.as_ref(), "profiles_file")?;
            let profiles: Vec<String> = serde_json::from_str(&raw).map_err(|e| {
                malformed(format!(
                    "check {}: {name} is not a string list: {e}",
                    check.id
                ))
            })?;
            if profiles.is_empty() {
                return Err(malformed(format!("check {}: {name} is empty", check.id)));
            }
            loaded.profiles = profiles.iter().map(|p| joined_key(p)).collect();
        }
        CheckKind::TwoModel => {
            let name = check
                .models_file
                .as_deref()
                .ok_or_else(|| malformed(format!("check {}: missing models_file", check.id)))?;
            let raw = required_file(check, check.models_file.as_ref(), "models_file")?;
            let table: BTreeMap<String, Vec<String>> = serde_json::from_str(&raw).map_err(|e| {
                malformed(format!(
                    "check {}: {name} is not a name-to-models map: {e}",
                    check.id
                ))
            })?;
            if table.is_empty() {
                return Err(malformed(format!("check {}: {name} is empty", check.id)));
            }
            for (character, models) in table {
                if models.is_empty() {
                    return Err(malformed(format!(
                        "check {}: character {character:?} declares no models",
                        check.id
                    )));
                }
                loaded.characters.push(CharacterEntry {
                    key: joined_key(&character),
                    model_keys: models.iter().map(|m| joined_key(m)).collect(),
                    name: character,
                    models,
                });
            }
        }
        CheckKind::LicenseRecord => {
            let name = check
                .licenses_file
                .as_deref()
                .ok_or_else(|| malformed(format!("check {}: missing licenses_file", check.id)))?;
            let raw = required_file(check, check.licenses_file.as_ref(), "licenses_file")?;
            let entries: Vec<LicenseMeta> = serde_json::from_str(&raw).map_err(|e| {
                malformed(format!(
                    "check {}: {name} is not a license list: {e}",
                    check.id
                ))
            })?;
            if entries.is_empty() {
                return Err(malformed(format!("check {}: {name} is empty", check.id)));
            }
            for entry in entries {
                let status = LicenseStatus::parse(&entry.status).ok_or_else(|| {
                    malformed(format!(
                        "check {}: family {:?} has unknown status {:?}",
                        check.id, entry.family, entry.status
                    ))
                })?;
                loaded.licenses.push(LicenseEntry {
                    key: joined_key(&entry.family),
                    family: entry.family,
                    status,
                    basis: entry.basis,
                });
            }
        }
    }
    Ok(loaded)
}

fn scope_matches(scope: &[String], value: &str) -> bool {
    scope.is_empty() || scope.iter().any(|entry| entry == "*" || entry == value)
}

/// The verdict for a check that does not apply to this subject.
fn not_applicable(check: &LoadedCheck) -> CheckVerdict {
    CheckVerdict {
        check_id: check.id.clone(),
        applicable: false,
        mode: check.mode,
        verdict: Verdict::Allow,
        would_deny: false,
        reason_codes: vec![REASON_OK.to_owned()],
        matched_terms: Vec::new(),
    }
}

fn evaluate_text_check(
    check: &LoadedCheck,
    subject: &TextSubject,
    tokens: &[String],
) -> CheckVerdict {
    let applicable = scope_matches(&check.applies_lanes, &subject.lane)
        && scope_matches(&check.applies_kinds, &subject.kind);
    if !applicable {
        return not_applicable(check);
    }
    let fold = check.kind.folds_plural();
    let mut matched_terms: Vec<String> = check
        .denied_phrases
        .iter()
        .filter(|phrase| phrase_matches(tokens, phrase, fold))
        .map(|phrase| phrase.display.clone())
        .collect();
    matched_terms.sort();
    matched_terms.dedup();
    let found = !matched_terms.is_empty();
    let verdict = if found && check.mode == Mode::Enforce {
        Verdict::Deny
    } else {
        Verdict::Allow
    };
    CheckVerdict {
        check_id: check.id.clone(),
        applicable: true,
        mode: check.mode,
        verdict,
        would_deny: found,
        reason_codes: if found {
            vec![check.kind.reason_code().to_owned()]
        } else {
            vec![REASON_OK.to_owned()]
        },
        matched_terms,
    }
}

/// Build a verdict from an asset check's findings. `codes` holds one
/// reason code per violation class found (empty = clean); `terms`
/// holds the offending subject values.
fn findings_verdict(
    check: &LoadedCheck,
    mut codes: Vec<String>,
    mut terms: Vec<String>,
) -> CheckVerdict {
    codes.dedup();
    terms.sort();
    terms.dedup();
    let found = !codes.is_empty();
    let verdict = if found && check.mode == Mode::Enforce {
        Verdict::Deny
    } else {
        Verdict::Allow
    };
    CheckVerdict {
        check_id: check.id.clone(),
        applicable: true,
        mode: check.mode,
        verdict,
        would_deny: found,
        reason_codes: if found {
            codes
        } else {
            vec![REASON_OK.to_owned()]
        },
        matched_terms: terms,
    }
}

/// Lane-stamp evaluation. The stamp is consistent when its lane
/// segment keys to the pack's lane and its profile segment keys to a
/// profile the pack declares. Identifier comparison is by identity
/// key, so case and punctuation spelling cannot evade — or falsely
/// fail — the check.
fn eval_lane_stamp(
    check: &LoadedCheck,
    pack_lane: &str,
    subject: &AssetSubject,
) -> (Vec<String>, Vec<String>) {
    let Some(stamp) = &subject.stamp else {
        return (vec![REASON_LANE_STAMP_MISSING.to_owned()], Vec::new());
    };
    let claimed = vec![stamp.clone()];
    let parts: Vec<&str> = stamp.split('/').collect();
    if parts.len() != 2
        || parts
            .iter()
            .any(|part| part.is_empty() || part.chars().any(char::is_whitespace))
    {
        return (vec![REASON_LANE_STAMP_MALFORMED.to_owned()], claimed);
    }
    if joined_key(parts[0]) != joined_key(pack_lane) {
        return (vec![REASON_LANE_STAMP_LANE_MISMATCH.to_owned()], claimed);
    }
    if !check
        .profiles
        .iter()
        .any(|key| key == &joined_key(parts[1]))
    {
        return (vec![REASON_LANE_STAMP_PROFILE_UNKNOWN.to_owned()], claimed);
    }
    (Vec::new(), Vec::new())
}

/// Two-model evaluation: the referenced model set must equal the
/// canonical set the pack declares for the named character — no
/// extra models, no missing ones, and the character itself must
/// resolve.
fn eval_two_model(check: &LoadedCheck, subject: &AssetSubject) -> (Vec<String>, Vec<String>) {
    let character = subject
        .character
        .as_ref()
        .expect("applicability is decided by the caller");
    let key = joined_key(character);
    let Some(entry) = check.characters.iter().find(|entry| entry.key == key) else {
        return (
            vec![REASON_TWO_MODEL_UNKNOWN_CHARACTER.to_owned()],
            vec![character.clone()],
        );
    };
    let mut codes: Vec<String> = Vec::new();
    let mut terms: Vec<String> = Vec::new();
    let mut subject_keys: Vec<String> = Vec::new();
    for model in &subject.models {
        let model_key = joined_key(model);
        if subject_keys.contains(&model_key) {
            continue;
        }
        subject_keys.push(model_key.clone());
        if !entry.model_keys.contains(&model_key) {
            codes.push(REASON_TWO_MODEL_UNKNOWN_MODEL.to_owned());
            terms.push(model.clone());
        }
    }
    for (display, model_key) in entry.models.iter().zip(&entry.model_keys) {
        if !subject_keys.contains(model_key) {
            codes.push(REASON_TWO_MODEL_MISSING_MODEL.to_owned());
            terms.push(display.clone());
        }
    }
    (codes, terms)
}

/// License evaluation: the upload's family must have a determination
/// on record in the pack, and that determination must be `clear`.
/// Anything else — no family claimed, no record, a blocked or
/// undetermined record — is a finding. Uploads never fail-open.
fn eval_license(check: &LoadedCheck, subject: &AssetSubject) -> (Vec<String>, Vec<String>) {
    let Some(family) = &subject.family else {
        return (vec![REASON_LICENSE_FAMILY_MISSING.to_owned()], Vec::new());
    };
    let key = joined_key(family);
    match check.licenses.iter().find(|entry| entry.key == key) {
        None => (
            vec![REASON_LICENSE_RECORD_MISSING.to_owned()],
            vec![family.clone()],
        ),
        Some(entry) if entry.status != LicenseStatus::Clear => (
            vec![REASON_LICENSE_NOT_CLEAR.to_owned()],
            vec![entry.family.clone(), entry.status.as_str().to_owned()],
        ),
        Some(_) => (Vec::new(), Vec::new()),
    }
}

fn evaluate_asset_check(
    check: &LoadedCheck,
    pack_lane: &str,
    subject: &AssetSubject,
    kind_tag: &str,
) -> CheckVerdict {
    let applicable = scope_matches(&check.applies_lanes, &subject.lane)
        && scope_matches(&check.applies_kinds, kind_tag);
    if !applicable {
        return not_applicable(check);
    }
    let (codes, terms) = match check.kind {
        CheckKind::LaneStamp => eval_lane_stamp(check, pack_lane, subject),
        CheckKind::TwoModel => {
            if subject.character.is_none() {
                // The asset names no character: the rule has nothing
                // to bind to and does not apply.
                return not_applicable(check);
            }
            eval_two_model(check, subject)
        }
        CheckKind::LicenseRecord => eval_license(check, subject),
        // Text kinds are filtered out before this point.
        _ => return not_applicable(check),
    };
    findings_verdict(check, codes, terms)
}
