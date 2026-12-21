//! Bareback MCP precision layer.
//!
//! Bindings from the capability evaluation, as mechanism:
//! - A rung plan may only name tools the *deployed* server's card
//!   actually enumerates (the availability gate; gap-register S-1).
//! - Invocations are schema-validated before send and digest-logged.
//! - Refusals are classified and routed by the driver; a byte-identical
//!   retry is refused by the driver itself. Error recovery is a
//!   property of this layer, never of the caller (the local model
//!   re-ran an identical failing script 11 times in evaluation).
//! - Synchronous calls are bounded by the fleet's 30 s ceiling;
//!   anything longer returns a pending handle for the Tasks/brokered
//!   route instead of blocking.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::time::Duration;

/// The fleet synchronous-call ceiling (D6).
pub const SYNC_CEILING: Duration = Duration::from_secs(30);

fn digest(value: &Value) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.to_string().as_bytes());
    format!("{:x}", hasher.finalize())
}

/// One tool as the server's card enumerates it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolDescriptor {
    pub name: String,
    pub input_schema: Value,
}

/// A server's deployed card: identity, self-reported version, tools.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerCard {
    pub server_id: String,
    pub version: String,
    pub tools: Vec<ToolDescriptor>,
}

/// The per-run pin: server identity + version + tools/list hash,
/// recorded before the first call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolManifest {
    pub server_id: String,
    pub version: String,
    pub tools_hash: String,
    pub tool_names: Vec<String>,
}

impl ToolManifest {
    #[must_use]
    pub fn pin(card: &ServerCard) -> Self {
        let mut tools: Vec<(&String, &Value)> = card
            .tools
            .iter()
            .map(|t| (&t.name, &t.input_schema))
            .collect();
        tools.sort_by(|a, b| a.0.cmp(b.0));
        let canonical = Value::Array(
            tools
                .iter()
                .map(|(name, schema)| serde_json::json!({"name": name, "input_schema": schema}))
                .collect(),
        );
        Self {
            server_id: card.server_id.clone(),
            version: card.version.clone(),
            tools_hash: digest(&canonical),
            tool_names: card.tools.iter().map(|t| t.name.clone()).collect(),
        }
    }

    /// A mid-run surface is checked against the pin: any drift in
    /// version or tool surface is a blocker, not a surprise.
    pub fn verify_surface(&self, card: &ServerCard) -> Result<(), McpError> {
        let now = ToolManifest::pin(card);
        if now.server_id != self.server_id
            || now.version != self.version
            || now.tools_hash != self.tools_hash
        {
            return Err(McpError::SurfaceChanged {
                pinned_version: self.version.clone(),
                observed_version: card.version.clone(),
                pinned_tools_hash: self.tools_hash.clone(),
                observed_tools_hash: now.tools_hash,
            });
        }
        Ok(())
    }

    #[must_use]
    pub fn contains(&self, tool: &str) -> bool {
        self.tool_names.iter().any(|n| n == tool)
    }

    /// THE AVAILABILITY GATE: a rung plan may only name tools this
    /// manifest enumerates. Missing names are returned in full — the
    /// plan stops at intake with the landing act named, instead of a
    /// lane stopping mid-title.
    pub fn check_plan(&self, planned: &[&str]) -> Result<(), McpError> {
        let missing: Vec<String> = planned
            .iter()
            .filter(|t| !self.contains(t))
            .map(|t| (*t).to_owned())
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(McpError::RungsUnavailable { missing })
        }
    }
}

/// How a call is waited on. Sync and async are the same machinery with
/// different waiters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallMode {
    Sync,
    /// Long work: submitted as a brokered/Tasks job; the caller polls
    /// the handle. Never a blocking call pretending to be sync.
    Brokered {
        job_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallOutcome {
    Completed { value: Value, elapsed_ms: u64 },
    Pending { handle: String },
}

/// The transport the client drives. Production transports wrap a real
/// MCP client (or the server's CLI face where the protocol era
/// requires it); tests drive fakes.
///
/// Transport contract (grill cure, 2026-12-21): a `Sync` call MUST
/// self-bound at [`SYNC_CEILING`] \u{2014} work that cannot complete
/// inside the ceiling returns `CallOutcome::Pending` with a handle
/// instead of blocking past it. The trait call is blocking, so the
/// ceiling cannot be imposed from outside the transport; the
/// client's post-hoc check over the transport-reported elapsed time
/// is the honesty net that fails the run if a transport overruns
/// anyway. A transport that blocks past the ceiling in `Sync` mode
/// is out of contract, not merely slow.
pub trait Transport {
    /// The server's CURRENT card, if this transport can re-report it.
    /// The client re-verifies its pinned manifest against this card
    /// before every call, so a mid-run surface change surfaces as
    /// `McpError::SurfaceChanged` \u{2014} a blocker \u{2014} instead of
    /// a surprise. `None` (the default) means the transport cannot
    /// re-report; drift is then detectable only at pin time, and the
    /// caller must re-pin explicitly.
    fn surface_card(&mut self) -> Option<ServerCard> {
        None
    }

    fn call(
        &mut self,
        server_id: &str,
        tool: &str,
        args: &Value,
        mode: &CallMode,
    ) -> Result<CallOutcome, String>;
}

/// One digest-logged invocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallRecord {
    pub tool: String,
    pub args_digest: String,
    pub result_digest: Option<String>,
    pub elapsed_ms: Option<u64>,
    pub mode: CallMode,
    pub refusal: Option<RefusalClass>,
}

/// Refusal classes, routed by the driver — never by the caller's
/// memory or a model's judgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalClass {
    InvalidInput,
    AccessDenied,
    RefusedByName,
    Budget,
    Transient,
    Unknown,
}

#[must_use]
pub fn classify_refusal(message: &str) -> RefusalClass {
    let m = message.to_ascii_lowercase();
    if m.contains("is required") || m.contains("invalid") || m.contains("schema") {
        RefusalClass::InvalidInput
    } else if m.contains("outside every configured target root")
        || m.contains("access denied")
        || m.contains("not in") && m.contains("allow")
    {
        RefusalClass::AccessDenied
    } else if m.contains("refused") || m.contains("by name") {
        RefusalClass::RefusedByName
    } else if m.contains("budget") || m.contains("too large") {
        RefusalClass::Budget
    } else if m.contains("timeout") || m.contains("temporarily") || m.contains("try again") {
        RefusalClass::Transient
    } else {
        RefusalClass::Unknown
    }
}

/// What the driver does with a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalRoute {
    /// Correctable: retry only with a *changed* input.
    RetryWithChangedInput,
    /// Broker/availability wait: not a failure.
    Wait,
    /// Terminal for this call: surface as a blocker.
    Stop,
}

#[must_use]
pub fn route_refusal(class: RefusalClass) -> RefusalRoute {
    match class {
        RefusalClass::InvalidInput => RefusalRoute::RetryWithChangedInput,
        RefusalClass::Transient => RefusalRoute::Wait,
        RefusalClass::AccessDenied
        | RefusalClass::RefusedByName
        | RefusalClass::Budget
        | RefusalClass::Unknown => RefusalRoute::Stop,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpError {
    SurfaceChanged {
        pinned_version: String,
        observed_version: String,
        pinned_tools_hash: String,
        observed_tools_hash: String,
    },
    RungsUnavailable {
        missing: Vec<String>,
    },
    SchemaInvalid {
        tool: String,
        detail: String,
    },
    IdenticalRetryRefused {
        tool: String,
    },
    SyncCeilingExceeded {
        tool: String,
        elapsed_ms: u64,
    },
    SyncCallPending {
        tool: String,
    },
    TransportRefusal {
        tool: String,
        class: RefusalClass,
        message: String,
    },
}

impl std::fmt::Display for McpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            McpError::SurfaceChanged { .. } => {
                write!(f, "the server's tool surface changed against the run's pin")
            }
            McpError::RungsUnavailable { missing } => {
                write!(
                    f,
                    "rung plan names tools absent from the deployed card: {}",
                    missing.join(", ")
                )
            }
            McpError::SchemaInvalid { tool, detail } => {
                write!(f, "arguments for {tool} failed schema validation: {detail}")
            }
            McpError::IdenticalRetryRefused { tool } => {
                write!(f, "byte-identical retry of {tool} refused by the driver")
            }
            McpError::SyncCeilingExceeded { tool, elapsed_ms } => {
                write!(
                    f,
                    "sync call to {tool} exceeded the 30s ceiling ({elapsed_ms}ms)"
                )
            }
            McpError::SyncCallPending { tool } => {
                write!(
                    f,
                    "sync call to {tool} returned a pending handle; route it brokered"
                )
            }
            McpError::TransportRefusal {
                tool,
                class,
                message,
            } => {
                write!(f, "{tool} refused ({class:?}): {message}")
            }
        }
    }
}

impl std::error::Error for McpError {}

/// Validate `args` against the subset of JSON Schema the fleet's tool
/// cards use: `type`, `required`, `properties`,
/// `additionalProperties`, `enum`, `items`.
pub fn validate_schema(schema: &Value, args: &Value, path: &str) -> Result<(), String> {
    if let Some(choices) = schema.get("enum").and_then(Value::as_array)
        && !choices.iter().any(|c| c == args)
    {
        return Err(format!("{path}: value not in enum"));
    }
    let Some(expected) = schema.get("type").and_then(Value::as_str) else {
        return Ok(());
    };
    match expected {
        "object" => {
            let obj = args
                .as_object()
                .ok_or_else(|| format!("{path}: expected object"))?;
            if let Some(required) = schema.get("required").and_then(Value::as_array) {
                for name in required.iter().filter_map(Value::as_str) {
                    if !obj.contains_key(name) {
                        return Err(format!("{path}: argument '{name}' is required"));
                    }
                }
            }
            let props: BTreeMap<String, Value> = schema
                .get("properties")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .collect();
            let no_additional = schema.get("additionalProperties") == Some(&Value::Bool(false));
            for (key, value) in obj {
                match props.get(key) {
                    Some(sub) => validate_schema(sub, value, &format!("{path}.{key}"))?,
                    None if no_additional => {
                        return Err(format!("{path}: unexpected argument '{key}'"));
                    }
                    None => {}
                }
            }
        }
        "array" => {
            let arr = args
                .as_array()
                .ok_or_else(|| format!("{path}: expected array"))?;
            if let Some(items) = schema.get("items") {
                for (i, item) in arr.iter().enumerate() {
                    validate_schema(items, item, &format!("{path}[{i}]"))?;
                }
            }
        }
        "string" => {
            if !args.is_string() {
                return Err(format!("{path}: expected string"));
            }
        }
        "integer" => {
            if !args.is_i64() && !args.is_u64() {
                return Err(format!("{path}: expected integer"));
            }
        }
        "number" => {
            if !args.is_number() {
                return Err(format!("{path}: expected number"));
            }
        }
        "boolean" => {
            if !args.is_boolean() {
                return Err(format!("{path}: expected boolean"));
            }
        }
        "null" => {
            if !args.is_null() {
                return Err(format!("{path}: expected null"));
            }
        }
        other => return Err(format!("{path}: unsupported schema type '{other}'")),
    }
    Ok(())
}

/// The precision client: one pinned manifest, one transport, a digest
/// log, and the retry discipline.
pub struct McpClient<T: Transport> {
    manifest: ToolManifest,
    schemas: BTreeMap<String, Value>,
    transport: T,
    log: Vec<CallRecord>,
    last_args_digest: BTreeMap<String, String>,
}

impl<T: Transport> McpClient<T> {
    #[must_use]
    pub fn new(card: &ServerCard, transport: T) -> Self {
        Self {
            manifest: ToolManifest::pin(card),
            schemas: card
                .tools
                .iter()
                .map(|t| (t.name.clone(), t.input_schema.clone()))
                .collect(),
            transport,
            log: Vec::new(),
            last_args_digest: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn manifest(&self) -> &ToolManifest {
        &self.manifest
    }

    #[must_use]
    pub fn log(&self) -> &[CallRecord] {
        &self.log
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// One invocation. Order of operations is the discipline:
    /// availability → identical-retry check → schema validation →
    /// transport → ceiling enforcement → digest log.
    pub fn call(
        &mut self,
        tool: &str,
        args: Value,
        mode: CallMode,
    ) -> Result<CallOutcome, McpError> {
        self.manifest.check_plan(&[tool])?;
        let args_digest = digest(&args);
        if self.last_args_digest.get(tool) == Some(&args_digest) {
            return Err(McpError::IdenticalRetryRefused {
                tool: tool.to_owned(),
            });
        }
        let schema = self.schemas.get(tool).cloned().unwrap_or(Value::Null);
        validate_schema(&schema, &args, tool).map_err(|detail| McpError::SchemaInvalid {
            tool: tool.to_owned(),
            detail,
        })?;
        self.last_args_digest
            .insert(tool.to_owned(), args_digest.clone());
        if let Some(current) = self.transport.surface_card() {
            self.manifest.verify_surface(&current)?;
        }
        match self
            .transport
            .call(&self.manifest.server_id, tool, &args, &mode)
        {
            Ok(outcome) => {
                let (result_digest, elapsed_ms) = match &outcome {
                    CallOutcome::Completed { value, elapsed_ms } => {
                        (Some(digest(value)), Some(*elapsed_ms))
                    }
                    CallOutcome::Pending { .. } => (None, None),
                };
                if mode == CallMode::Sync {
                    match &outcome {
                        CallOutcome::Completed { elapsed_ms, .. }
                            if *elapsed_ms > SYNC_CEILING.as_millis() as u64 =>
                        {
                            self.log.push(CallRecord {
                                tool: tool.to_owned(),
                                args_digest,
                                result_digest,
                                elapsed_ms: Some(*elapsed_ms),
                                mode,
                                refusal: None,
                            });
                            return Err(McpError::SyncCeilingExceeded {
                                tool: tool.to_owned(),
                                elapsed_ms: *elapsed_ms,
                            });
                        }
                        CallOutcome::Pending { .. } => {
                            self.log.push(CallRecord {
                                tool: tool.to_owned(),
                                args_digest,
                                result_digest: None,
                                elapsed_ms: None,
                                mode,
                                refusal: None,
                            });
                            return Err(McpError::SyncCallPending {
                                tool: tool.to_owned(),
                            });
                        }
                        _ => {}
                    }
                }
                self.log.push(CallRecord {
                    tool: tool.to_owned(),
                    args_digest,
                    result_digest,
                    elapsed_ms,
                    mode,
                    refusal: None,
                });
                Ok(outcome)
            }
            Err(message) => {
                let class = classify_refusal(&message);
                self.log.push(CallRecord {
                    tool: tool.to_owned(),
                    args_digest,
                    result_digest: None,
                    elapsed_ms: None,
                    mode,
                    refusal: Some(class),
                });
                Err(McpError::TransportRefusal {
                    tool: tool.to_owned(),
                    class,
                    message,
                })
            }
        }
    }
}
