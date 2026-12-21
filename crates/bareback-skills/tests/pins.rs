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
        version: "1.0.0".to_owned(),
        files,
    }
}

fn pin(body: &[u8]) -> SkillPin {
    let mut file_digests = BTreeMap::new();
    file_digests.insert("SKILL.md".to_owned(), sha256_digest(body));
    SkillPin {
        name: "re-census".to_owned(),
        version: "1.0.0".to_owned(),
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
