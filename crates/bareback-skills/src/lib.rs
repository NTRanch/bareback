//! Bareback skills layer: skills over MCP (gunsmith, SEP-2640) with
//! per-run pins. A skill is identified by (server identity, URI) and
//! pinned by name + per-file SHA-256 digests in `sha256:{hex}` form;
//! a version is pinned (and verified) only when the serving surface
//! reports one. Production fact (loop grill, 2026-12-20): estate
//! skill frontmatter — which SEP-2640 manifest entries carry
//! verbatim — has no version field, and neither does the skill-trust
//! registry of record, so the production pin shape is name +
//! digests. Fetched bodies are digest-verified before use; a
//! fallback to another source is recorded in the run, never silent.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// A per-run skill pin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillPin {
    pub name: String,
    /// Pinned only when the serving surface reports versions;
    /// `None` is the production shape today (see crate docs).
    pub version: Option<String>,
    /// File path → expected digest, `sha256:{hex}`.
    pub file_digests: BTreeMap<String, String>,
}

/// A skill as fetched from a source: identity + verbatim files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchedSkill {
    pub server_id: String,
    pub uri: String,
    pub name: String,
    /// As reported by the source; `None` when the served manifest
    /// carries no version (the estate's current frontmatter shape).
    pub version: Option<String>,
    pub files: BTreeMap<String, Vec<u8>>,
}

impl FetchedSkill {
    /// The identity rule: a served skill is the pair
    /// (server identity, URI), never the URI alone.
    #[must_use]
    pub fn identity(&self) -> String {
        format!("{}:{}", self.server_id, self.uri)
    }
}

/// A skills source (gunsmith's SEP-2640 serving in production; fakes
/// in tests). `source_id` names the route for the run record.
pub trait SkillSource {
    fn source_id(&self) -> &str;
    fn fetch(&mut self, name: &str) -> Result<FetchedSkill, String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillError {
    Fetch {
        source: String,
        message: String,
    },
    PinMismatch {
        field: String,
        pinned: String,
        observed: String,
    },
    DigestMismatch {
        file: String,
        pinned: String,
        observed: String,
    },
    MissingFile {
        file: String,
    },
}

impl std::fmt::Display for SkillError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SkillError::Fetch { source, message } => {
                write!(f, "fetch from {source} failed: {message}")
            }
            SkillError::PinMismatch {
                field,
                pinned,
                observed,
            } => {
                write!(
                    f,
                    "skill pin mismatch on {field}: pinned {pinned}, observed {observed}"
                )
            }
            SkillError::DigestMismatch {
                file,
                pinned,
                observed,
            } => {
                write!(
                    f,
                    "digest mismatch for {file}: pinned {pinned}, observed {observed}"
                )
            }
            SkillError::MissingFile { file } => {
                write!(f, "pinned file {file} absent from the fetch")
            }
        }
    }
}

impl std::error::Error for SkillError {}

#[must_use]
pub fn sha256_digest(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("sha256:{:x}", hasher.finalize())
}

/// A resolved skill: verified against its pin, with the source that
/// served it recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedSkill {
    pub pin: SkillPin,
    pub identity: String,
    pub served_by: String,
    /// Set when the primary source failed and a fallback served the
    /// skill. Recorded in the run, per the design.
    pub fallback_reason: Option<String>,
}

/// Resolve a pin against a primary source, verifying name, version,
/// and every pinned file digest.
pub fn resolve(source: &mut dyn SkillSource, pin: &SkillPin) -> Result<ResolvedSkill, SkillError> {
    let fetched = source
        .fetch(&pin.name)
        .map_err(|message| SkillError::Fetch {
            source: source.source_id().to_owned(),
            message,
        })?;
    verify(&fetched, pin)?;
    Ok(ResolvedSkill {
        pin: pin.clone(),
        identity: fetched.identity(),
        served_by: source.source_id().to_owned(),
        fallback_reason: None,
    })
}

/// Resolve with a recorded fallback: if the primary source fails, the
/// fallback serves — and the reason rides in the run record.
pub fn resolve_with_fallback(
    primary: &mut dyn SkillSource,
    fallback: &mut dyn SkillSource,
    pin: &SkillPin,
) -> Result<ResolvedSkill, SkillError> {
    match resolve(primary, pin) {
        Ok(resolved) => Ok(resolved),
        Err(primary_err) => {
            let mut resolved = resolve(fallback, pin)?;
            resolved.fallback_reason = Some(format!(
                "primary source {} failed: {primary_err}; served by fallback {}",
                primary.source_id(),
                fallback.source_id()
            ));
            Ok(resolved)
        }
    }
}

fn verify(fetched: &FetchedSkill, pin: &SkillPin) -> Result<(), SkillError> {
    if fetched.name != pin.name {
        return Err(SkillError::PinMismatch {
            field: "name".to_owned(),
            pinned: pin.name.clone(),
            observed: fetched.name.clone(),
        });
    }
    if let Some(pinned) = &pin.version {
        match &fetched.version {
            Some(observed) if observed == pinned => {}
            Some(observed) => {
                return Err(SkillError::PinMismatch {
                    field: "version".to_owned(),
                    pinned: pinned.clone(),
                    observed: observed.clone(),
                });
            }
            None => {
                return Err(SkillError::PinMismatch {
                    field: "version".to_owned(),
                    pinned: pinned.clone(),
                    observed: "none reported".to_owned(),
                });
            }
        }
    }
    for (file, pinned_digest) in &pin.file_digests {
        let bytes = fetched
            .files
            .get(file)
            .ok_or_else(|| SkillError::MissingFile { file: file.clone() })?;
        let observed = sha256_digest(bytes);
        if observed != *pinned_digest {
            return Err(SkillError::DigestMismatch {
                file: file.clone(),
                pinned: pinned_digest.clone(),
                observed,
            });
        }
    }
    Ok(())
}
