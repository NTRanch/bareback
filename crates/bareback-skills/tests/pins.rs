use bareback_skills::*;
use std::collections::BTreeMap;

struct FakeSource {
    id: String,
    skill: Option<FetchedSkill>,
    fail: bool,
}

impl SkillSource for FakeSource {
    fn source_id(&self) -> &str {
        &self.id
    }
    fn fetch(&mut self, _name: &str) -> Result<FetchedSkill, String> {
        if self.fail {
            return Err("gunsmith unreachable".to_owned());
        }
        self.skill.clone().ok_or_else(|| "not found".to_owned())
    }
}

fn skill(body: &[u8]) -> FetchedSkill {
    let mut files = BTreeMap::new();
    files.insert("SKILL.md".to_owned(), body.to_vec());
    FetchedSkill {
        server_id: "gunsmith".to_owned(),
        uri: "skill://re-census".to_owned(),
        name: "re-census".to_owned(),
        version: Some("1.0.0".to_owned()),
        files,
    }
}

fn pin(body: &[u8]) -> SkillPin {
    let mut file_digests = BTreeMap::new();
    file_digests.insert("SKILL.md".to_owned(), sha256_digest(body));
    SkillPin {
        name: "re-census".to_owned(),
        version: Some("1.0.0".to_owned()),
        file_digests,
    }
}

#[test]
fn digest_verified_resolution_records_identity_pair() {
    let mut source = FakeSource {
        id: "gunsmith-sep2640".to_owned(),
        skill: Some(skill(b"body")),
        fail: false,
    };
    let resolved = resolve(&mut source, &pin(b"body")).unwrap();
    assert_eq!(resolved.identity, "gunsmith:skill://re-census");
    assert_eq!(resolved.served_by, "gunsmith-sep2640");
    assert!(resolved.fallback_reason.is_none());
}

#[test]
fn tampered_body_fails_digest_verification() {
    let mut source = FakeSource {
        id: "gunsmith-sep2640".to_owned(),
        skill: Some(skill(b"tampered")),
        fail: false,
    };
    match resolve(&mut source, &pin(b"body")) {
        Err(SkillError::DigestMismatch { .. }) => {}
        other => panic!("expected DigestMismatch, got {other:?}"),
    }
}

#[test]
fn fallback_is_recorded_never_silent() {
    let mut primary = FakeSource {
        id: "gunsmith-sep2640".to_owned(),
        skill: None,
        fail: true,
    };
    let mut fallback = FakeSource {
        id: "hatch-authoring-set".to_owned(),
        skill: Some(skill(b"body")),
        fail: false,
    };
    let resolved = resolve_with_fallback(&mut primary, &mut fallback, &pin(b"body")).unwrap();
    assert_eq!(resolved.served_by, "hatch-authoring-set");
    let reason = resolved.fallback_reason.expect("fallback must be recorded");
    assert!(reason.contains("gunsmith unreachable"), "{reason}");
}

#[test]
fn versionless_production_shape_resolves_on_name_and_digests() {
    // The production shape (loop grill, 2026-12-20): served estate
    // skills carry no version in their frontmatter, so neither does
    // the pin. Resolution rests on name + per-file digests.
    let mut fetched = skill(b"body");
    fetched.version = None;
    let mut p = pin(b"body");
    p.version = None;
    let mut source = FakeSource {
        id: "gunsmith-sep2640".to_owned(),
        skill: Some(fetched),
        fail: false,
    };
    let resolved = resolve(&mut source, &p).unwrap();
    assert_eq!(resolved.identity, "gunsmith:skill://re-census");
}

#[test]
fn pinned_version_against_versionless_fetch_is_refused() {
    // Fail-closed: a pin that names a version must not silently
    // accept a source that reports none.
    let mut fetched = skill(b"body");
    fetched.version = None;
    let mut source = FakeSource {
        id: "gunsmith-sep2640".to_owned(),
        skill: Some(fetched),
        fail: false,
    };
    match resolve(&mut source, &pin(b"body")) {
        Err(SkillError::PinMismatch { field, .. }) => assert_eq!(field, "version"),
        other => panic!("expected version PinMismatch, got {other:?}"),
    }
}
