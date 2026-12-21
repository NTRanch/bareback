use bareback_mcp::*;
use serde_json::json;

fn card() -> ServerCard {
    ServerCard {
        server_id: "fathom".to_owned(),
        version: "0.9.12".to_owned(),
        tools: vec![
            ToolDescriptor {
                name: "session_info".to_owned(),
                input_schema: json!({"type": "object", "properties": {}, "additionalProperties": false}),
            },
            ToolDescriptor {
                name: "census_game_tree".to_owned(),
                input_schema: json!({
                    "type": "object",
                    "properties": {"target": {"type": "string"}},
                    "required": ["target"],
                    "additionalProperties": false
                }),
            },
        ],
    }
}

#[derive(Default)]
struct FakeTransport {
    calls: usize,
    elapsed_ms: u64,
    error: Option<String>,
    surface: Option<ServerCard>,
    pending: bool,
}

impl Transport for FakeTransport {
    fn surface_card(&mut self) -> Option<ServerCard> {
        self.surface.clone()
    }

    fn call(
        &mut self,
        _server: &str,
        _tool: &str,
        _args: &serde_json::Value,
        _mode: &CallMode,
    ) -> Result<CallOutcome, String> {
        self.calls += 1;
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        if self.pending {
            return Ok(CallOutcome::Pending {
                handle: "job-1".to_owned(),
            });
        }
        Ok(CallOutcome::Completed {
            value: json!({"ok": true}),
            elapsed_ms: self.elapsed_ms,
        })
    }
}

#[test]
fn manifest_catches_a_swapped_tool_surface() {
    // THE Phase 2 gate test: same server, same version string, but the
    // tool surface underneath was swapped (a schema changed). The pin
    // must catch it.
    let manifest = ToolManifest::pin(&card());
    let mut swapped = card();
    swapped.tools[1].input_schema = json!({
        "type": "object",
        "properties": {"path": {"type": "string"}},
        "required": ["path"],
        "additionalProperties": false
    });
    match manifest.verify_surface(&swapped) {
        Err(McpError::SurfaceChanged { .. }) => {}
        other => panic!("expected SurfaceChanged, got {other:?}"),
    }
    // And a version drift is caught too.
    let mut drifted = card();
    drifted.version = "0.9.13".to_owned();
    assert!(manifest.verify_surface(&drifted).is_err());
    // The untouched card verifies clean.
    assert!(manifest.verify_surface(&card()).is_ok());
}

#[test]
fn mid_run_surface_drift_blocks_through_the_call_path() {
    // Grill cure (2026-12-21): verify_surface used to be reachable
    // only from tests. A transport that re-reports its card lets the
    // client catch a swapped surface before the call is ever made.
    let mut swapped = card();
    swapped.version = "0.9.13".to_owned();
    let transport = FakeTransport {
        surface: Some(swapped),
        ..Default::default()
    };
    let mut client = McpClient::new(&card(), transport);
    match client.call("session_info", json!({}), CallMode::Sync) {
        Err(McpError::SurfaceChanged { .. }) => {}
        other => panic!("expected SurfaceChanged, got {other:?}"),
    }
    assert_eq!(client.transport_mut().calls, 0);
}

#[test]
fn a_pending_sync_call_is_digest_logged() {
    // Grill cure (2026-12-21): the SyncCallPending path used to
    // return without writing the call record every other path writes.
    let transport = FakeTransport {
        pending: true,
        ..Default::default()
    };
    let mut client = McpClient::new(&card(), transport);
    match client.call("session_info", json!({}), CallMode::Sync) {
        Err(McpError::SyncCallPending { .. }) => {}
        other => panic!("expected SyncCallPending, got {other:?}"),
    }
    assert_eq!(client.log().len(), 1);
    assert_eq!(client.log()[0].tool, "session_info");
    assert!(client.log()[0].result_digest.is_none());
}

#[test]
fn availability_gate_names_branch_only_rungs() {
    // Gap-register S-1: these rungs are built on branches but absent
    // from the deployed card. The plan must stop at intake, naming them.
    let manifest = ToolManifest::pin(&card());
    let plan = [
        "session_info",
        "census_cpk",
        "write_unreal_pak",
        "decrypt_pgmmv_enc",
    ];
    match manifest.check_plan(&plan) {
        Err(McpError::RungsUnavailable { missing }) => {
            assert_eq!(
                missing,
                vec![
                    "census_cpk".to_owned(),
                    "write_unreal_pak".to_owned(),
                    "decrypt_pgmmv_enc".to_owned()
                ]
            );
        }
        other => panic!("expected RungsUnavailable, got {other:?}"),
    }
    assert!(
        manifest
            .check_plan(&["session_info", "census_game_tree"])
            .is_ok()
    );
}

#[test]
fn schema_validation_runs_before_the_transport() {
    let mut client = McpClient::new(&card(), FakeTransport::default());
    // The evaluation's T2 failure shape: wrong argument name.
    let err = client
        .call("census_game_tree", json!({"path": "/x"}), CallMode::Sync)
        .unwrap_err();
    assert!(matches!(err, McpError::SchemaInvalid { .. }), "{err:?}");
    assert_eq!(
        client.transport_mut().calls,
        0,
        "invalid args must never be sent"
    );
}

#[test]
fn identical_retry_is_refused_by_the_driver() {
    let transport = FakeTransport {
        error: Some("argument 'target' is required".to_owned()),
        ..Default::default()
    };
    let mut client = McpClient::new(&card(), transport);
    let args = json!({"target": "/x"});
    let _ = client.call("census_game_tree", args.clone(), CallMode::Sync);
    // Byte-identical retry: the T3 failure mode (11 identical re-runs).
    // Even though the first call was schema-valid and refused by the
    // transport, the driver will not send the same bytes twice.
    let err = client
        .call("census_game_tree", args, CallMode::Sync)
        .unwrap_err();
    assert!(
        matches!(err, McpError::IdenticalRetryRefused { .. }),
        "{err:?}"
    );
    assert_eq!(client.transport_mut().calls, 1);
    // A changed input is a different call and goes through.
    let _ = client.call("census_game_tree", json!({"target": "/y"}), CallMode::Sync);
    assert_eq!(client.transport_mut().calls, 2);
    // Refusals are classified and logged.
    assert_eq!(client.log()[0].refusal, Some(RefusalClass::InvalidInput));
    assert_eq!(
        route_refusal(RefusalClass::InvalidInput),
        RefusalRoute::RetryWithChangedInput
    );
}

#[test]
fn sync_ceiling_is_enforced() {
    let transport = FakeTransport {
        elapsed_ms: (SYNC_CEILING.as_millis() as u64) + 1,
        ..Default::default()
    };
    let mut client = McpClient::new(&card(), transport);
    let err = client
        .call("session_info", json!({}), CallMode::Sync)
        .unwrap_err();
    assert!(
        matches!(err, McpError::SyncCeilingExceeded { .. }),
        "{err:?}"
    );
    // The same duration is fine on the brokered route.
    let mut client2 = McpClient::new(&card(), {
        FakeTransport {
            elapsed_ms: 60_000,
            ..Default::default()
        }
    });
    let out = client2
        .call(
            "session_info",
            json!({}),
            CallMode::Brokered {
                job_id: "job-1".to_owned(),
            },
        )
        .unwrap();
    assert!(matches!(out, CallOutcome::Completed { .. }));
}

#[test]
fn refusal_classes_route_by_name() {
    assert_eq!(
        classify_refusal("target is outside every configured target root"),
        RefusalClass::AccessDenied
    );
    assert_eq!(
        classify_refusal("refused_encrypted by name"),
        RefusalClass::RefusedByName
    );
    assert_eq!(
        classify_refusal("skipped_budget: too large"),
        RefusalClass::Budget
    );
    assert_eq!(
        route_refusal(RefusalClass::RefusedByName),
        RefusalRoute::Stop
    );
}
