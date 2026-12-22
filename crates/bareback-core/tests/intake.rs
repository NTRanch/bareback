//! Intake-gate tests: the folded ntranch pack (pratique fold,
//! 2026-12-21) exercised check by check — one allow path and one
//! deny path per check, plus the pack's byte-identity pins against
//! the /opt originals it was folded from.

use bareback_core::intake::{
    AssetSubject, IntakeError, IntakeGate, REASON_LANE_STAMP_LANE_MISMATCH,
    REASON_LANE_STAMP_MALFORMED, REASON_LANE_STAMP_MISSING, REASON_LANE_STAMP_PROFILE_UNKNOWN,
    REASON_LICENSE_FAMILY_MISSING, REASON_LICENSE_NOT_CLEAR, REASON_LICENSE_RECORD_MISSING,
    REASON_TWO_MODEL_MISSING_MODEL, REASON_TWO_MODEL_UNKNOWN_CHARACTER,
    REASON_TWO_MODEL_UNKNOWN_MODEL, SUBJECT_BYTES_MAX, TextSubject, Verdict,
};

fn gate() -> IntakeGate {
    IntakeGate::ntranch().expect("embedded pack loads")
}

fn text(text: &str, lane: &str, kind: &str) -> TextSubject {
    TextSubject::new(text.to_owned(), lane.to_owned(), kind.to_owned()).unwrap()
}

fn check<'a>(
    decision: &'a bareback_core::intake::IntakeDecision,
    id: &str,
) -> &'a bareback_core::intake::CheckVerdict {
    decision
        .checks
        .iter()
        .find(|c| c.check_id == id)
        .unwrap_or_else(|| panic!("check {id} present"))
}

#[test]
fn pack_provenance_matches_the_opt_originals() {
    let gate = gate();
    assert_eq!(gate.pack_id(), "ntranch");
    assert_eq!(gate.version(), "1.2.0");
    // SHA-256 of the pack files as they stood in primo
    // /opt/pratique/specs/packs/ntranch/ at fold time.
    let expected = [
        (
            "pack.json",
            "57f31fd2b8701d2fa2c077ccb9d29dd5987a001ca3e9cdc7150ceffde74ce9dc",
        ),
        (
            "owner_name_tokens.json",
            "ce79c79ef0a97f320464469711119fb964bfe202c6196619cb1c1084f48e2838",
        ),
        (
            "blocklist_terms.json",
            "a0cbb89148525d13041ff434bda71137cbebff53fb98836d9b31eed8f55de9ba",
        ),
        (
            "lane_profiles.json",
            "0b5ccaa6cdd8450596905df3f529f3ade5ea6d3ea475d83bb11c15183ffadc57",
        ),
        (
            "character_models.json",
            "1f03314aea9bea6ecebf361fe1bff796e3938ade6288093c027050e18039f179",
        ),
        (
            "license_records.json",
            "d5d4de0576fd6bd87b0aaaf40ade482e722fd05cb1e792716123b01f5c27eb57",
        ),
        (
            "lightshow_cast.json",
            "8edb500b27eea65b11d98ddfdb0a3be1a357762cb525ea1b0be9dccac5da5d71",
        ),
        (
            "strobe_cast.json",
            "066f7b51108fee68f9527283838d7934a1a2a8efbe3fff0641c87862df85cf37",
        ),
        (
            "audit.jsonl",
            "28c8188e5a0fc59f11de601a91feb1131d2378e8c3c9fa20b7dc8a4e7aaec76e",
        ),
    ];
    assert_eq!(gate.provenance().len(), expected.len());
    for (file, sha) in expected {
        let source = gate
            .provenance()
            .iter()
            .find(|s| s.file == file)
            .unwrap_or_else(|| panic!("{file} in provenance"));
        assert_eq!(
            source.sha256, sha,
            "{file} byte-identical to the /opt original"
        );
    }
}

#[test]
fn clean_strobe_text_allows() {
    let gate = gate();
    let decision = gate
        .decide_text(&text(
            "Vivienne rehearses the new scene.",
            "ntranch",
            "strobe",
        ))
        .unwrap();
    assert_eq!(decision.overall, Verdict::Allow);
    assert!(check(&decision, "cast_law").applicable);
    assert!(!check(&decision, "cast_law").would_deny);
}

#[test]
fn cast_law_denies_a_foreign_cast_name() {
    let gate = gate();
    for spelling in [
        "Séraphine arrives.",
        "Seraphine arrives.",
        "SÉRAPHINE arrives.",
    ] {
        let decision = gate
            .decide_text(&text(spelling, "ntranch", "strobe"))
            .unwrap();
        assert_eq!(decision.overall, Verdict::Deny, "{spelling}");
        let cast = check(&decision, "cast_law");
        assert_eq!(cast.reason_codes, ["CAST_LAW_DENIED_NAME"]);
        assert_eq!(cast.matched_terms, ["Séraphine"]);
    }
}

#[test]
fn cast_law_does_not_apply_outside_strobe_kind() {
    let gate = gate();
    let decision = gate
        .decide_text(&text("Séraphine arrives.", "ntranch", "generic"))
        .unwrap();
    assert_eq!(decision.overall, Verdict::Allow);
    assert!(!check(&decision, "cast_law").applicable);
}

#[test]
fn name_rule_denies_every_owner_form() {
    let gate = gate();
    for form in [
        "Matthew Porter",
        "Matt Porter",
        "Matthew Anthony Porter",
        "Matthew A. Porter",
    ] {
        let decision = gate
            .decide_text(&text(&format!("Written by {form}."), "ntranch", "generic"))
            .unwrap();
        assert_eq!(decision.overall, Verdict::Deny, "{form}");
        assert_eq!(check(&decision, "name_rule").matched_terms, [form]);
    }
    // Upstream attribution is not an owner token.
    let decision = gate
        .decide_text(&text(
            "Copyright (c) 2026 Matt Pocock",
            "ntranch",
            "generic",
        ))
        .unwrap();
    assert!(!check(&decision, "name_rule").would_deny);
}

#[test]
fn blocklist_denies_terms_with_plural_fold() {
    let gate = gate();
    for term_text in ["a teen model", "two teens talking", "the young girl waved"] {
        let decision = gate
            .decide_text(&text(term_text, "ntranch", "generic"))
            .unwrap();
        assert_eq!(decision.overall, Verdict::Deny, "{term_text}");
        assert_eq!(
            check(&decision, "blocklist").reason_codes,
            ["TERM_LIST_DENIED_TERM"]
        );
    }
    // The blocklist check also scopes to the qompass lane (pack data).
    let decision = gate
        .decide_text(&text("a minor detail", "qompass", "generic"))
        .unwrap();
    assert_eq!(decision.overall, Verdict::Deny);
}

fn asset(
    stamp: Option<&str>,
    character: Option<&str>,
    models: &[&str],
    family: Option<&str>,
) -> AssetSubject {
    AssetSubject::new(
        "ntranch".to_owned(),
        stamp.map(str::to_owned),
        character.map(str::to_owned),
        models.iter().map(|m| (*m).to_owned()).collect(),
        family.map(str::to_owned),
    )
    .unwrap()
}

#[test]
fn lane_stamp_accepts_a_declared_profile() {
    let gate = gate();
    let decision = gate
        .decide_asset(&asset(Some("ntranch/atelier"), None, &[], None))
        .unwrap();
    assert_eq!(decision.overall, Verdict::Allow);
    // Spelling cannot evade or falsely fail: identity-key comparison.
    let decision = gate
        .decide_asset(&asset(Some("NTRanch/Corpus-Factory"), None, &[], None))
        .unwrap();
    assert_eq!(decision.overall, Verdict::Allow);
}

#[test]
fn lane_stamp_refusals_are_named() {
    let gate = gate();
    let cases: [(Option<&str>, &str); 4] = [
        (None, REASON_LANE_STAMP_MISSING),
        (Some("atelier"), REASON_LANE_STAMP_MALFORMED),
        (Some("qompass/atelier"), REASON_LANE_STAMP_LANE_MISMATCH),
        (Some("ntranch/unknown"), REASON_LANE_STAMP_PROFILE_UNKNOWN),
    ];
    for (stamp, code) in cases {
        let decision = gate.decide_asset(&asset(stamp, None, &[], None)).unwrap();
        assert_eq!(decision.overall, Verdict::Deny, "{stamp:?}");
        assert_eq!(
            check(&decision, "lane_stamp").reason_codes,
            [code],
            "{stamp:?}"
        );
    }
}

#[test]
fn two_model_requires_exactly_the_canonical_set() {
    let gate = gate();
    let ok = gate
        .decide_asset(&asset(
            Some("ntranch/rose"),
            Some("Kaisa"),
            &["kaisa-chibi", "kaisa-mature"],
            None,
        ))
        .unwrap();
    assert_eq!(ok.overall, Verdict::Allow);

    let extra = gate
        .decide_asset(&asset(
            Some("ntranch/rose"),
            Some("Kaisa"),
            &["kaisa-chibi", "kaisa-mature", "kaisa-third"],
            None,
        ))
        .unwrap();
    assert_eq!(extra.overall, Verdict::Deny);
    assert_eq!(
        check(&extra, "two_model").reason_codes,
        [REASON_TWO_MODEL_UNKNOWN_MODEL]
    );

    let missing = gate
        .decide_asset(&asset(
            Some("ntranch/rose"),
            Some("Kaisa"),
            &["kaisa-chibi"],
            None,
        ))
        .unwrap();
    assert_eq!(
        check(&missing, "two_model").reason_codes,
        [REASON_TWO_MODEL_MISSING_MODEL]
    );

    let unknown = gate
        .decide_asset(&asset(Some("ntranch/rose"), Some("Nobody"), &[], None))
        .unwrap();
    assert_eq!(
        check(&unknown, "two_model").reason_codes,
        [REASON_TWO_MODEL_UNKNOWN_CHARACTER]
    );

    // No character named: the rule has nothing to bind to.
    let unbound = gate
        .decide_asset(&asset(Some("ntranch/rose"), None, &[], None))
        .unwrap();
    assert!(!check(&unbound, "two_model").applicable);
}

#[test]
fn license_gate_only_passes_clear_families_on_upload() {
    let gate = gate();
    let clear = gate
        .decide_upload(&asset(
            Some("ntranch/atelier"),
            None,
            &[],
            Some("wan-lightx2v"),
        ))
        .unwrap();
    assert_eq!(clear.overall, Verdict::Allow);

    for (family, code) in [
        (Some("illustrious"), REASON_LICENSE_NOT_CLEAR),
        (Some("pony-diffusion-v6-xl"), REASON_LICENSE_NOT_CLEAR),
        (Some("never-heard-of-it"), REASON_LICENSE_RECORD_MISSING),
        (None, REASON_LICENSE_FAMILY_MISSING),
    ] {
        let decision = gate
            .decide_upload(&asset(Some("ntranch/atelier"), None, &[], family))
            .unwrap();
        assert_eq!(decision.overall, Verdict::Deny, "{family:?}");
        assert_eq!(
            check(&decision, "license_record").reason_codes,
            [code],
            "{family:?}"
        );
    }

    // Registration (kind asset) never runs the license check.
    let registration = gate
        .decide_asset(&asset(Some("ntranch/atelier"), None, &[], None))
        .unwrap();
    assert!(!check(&registration, "license_record").applicable);
}

#[test]
fn oversize_subjects_are_errors_not_truncations() {
    let gate = gate();
    let big = "x".repeat(SUBJECT_BYTES_MAX + 1);
    assert!(matches!(
        TextSubject::new(big.clone(), "ntranch".to_owned(), "generic".to_owned()),
        Err(IntakeError::SubjectTooLarge { .. })
    ));
    let mut subject = text("ok", "ntranch", "generic");
    subject.text = big;
    assert!(matches!(
        gate.decide_text(&subject),
        Err(IntakeError::SubjectTooLarge { .. })
    ));
}

#[test]
fn decisions_are_deterministic_with_stable_audit_hashes() {
    let gate = gate();
    let subject = text("Vivienne and Kaisa, on set.", "ntranch", "strobe");
    let first = gate.decide_text(&subject).unwrap();
    let second = gate.decide_text(&subject).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.subject_sha256, subject.audit_hash());
    assert_eq!(first.subject_sha256.len(), 64);
}
