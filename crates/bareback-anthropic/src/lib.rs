//! The Anthropic Rust SDK, isolated in one pinned crate.
//!
//! The SDK is public beta with same-day breaking changes already on
//! record (0.1.0 → 0.2.0 → 0.3.0 within three days), so it is pinned
//! exactly (`anthropic = "=0.3.0"` in this crate's manifest) and no
//! SDK type crosses this crate's boundary. This stub holds the pin and
//! the no-spend contract: API labour is an optional accelerant,
//! enabled per run only under an Owner authorisation naming it; the
//! harness is fully functional at $0 API spend without it.

/// The exact SDK version this crate pins. A bump is a gated
/// refinement, never a drive-by.
pub const PINNED_SDK_VERSION: &str = "0.3.0";

/// Compile-time proof the pinned dependency is the real crate: the
/// SDK's client type exists at the pinned version's API surface. The
/// harness constructs no client here — construction happens only in a
/// future, separately authorised API-labour act.
#[must_use]
pub fn sdk_client_type_name() -> &'static str {
    std::any::type_name::<anthropic::Client>()
}

/// Whether API labour is authorised for a run. Default and only
/// current state: not authorised — the stub dispatches nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApiAuthorisation {
    pub authorised: bool,
}

impl ApiAuthorisation {
    #[must_use]
    pub fn none() -> Self {
        Self { authorised: false }
    }
}
