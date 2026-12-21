use bareback_agents::*;

struct FakeModel {
    reply: String,
    seen_num_ctx: Option<u32>,
}

impl ModelClient for FakeModel {
    fn complete(&mut self, _prompt: &str, num_ctx: NumCtx) -> Result<String, AgentError> {
        self.seen_num_ctx = Some(num_ctx.value());
        Ok(self.reply.clone())
    }
}

struct PassGate;
impl ExecutionGate for PassGate {
    fn verify(&mut self, _task: &AgentTask, _proposal: &RawProposal) -> Result<(), String> {
        Ok(())
    }
}

struct FailGate;
impl ExecutionGate for FailGate {
    fn verify(&mut self, _task: &AgentTask, _proposal: &RawProposal) -> Result<(), String> {
        Err("output did not survive execution".to_owned())
    }
}

fn task(kind: TaskKind) -> AgentTask {
    AgentTask {
        id: "t-1".to_owned(),
        kind,
        prompt: "read this body".to_owned(),
        artefact_class: None,
    }
}

#[test]
fn num_ctx_is_bound_in_the_type() {
    assert_eq!(NumCtx::bound().value(), 8192);
    assert!(NumCtx::try_new(8192).is_ok());
    assert!(NumCtx::try_new(16384).is_err());
    assert!(NumCtx::try_new(0).is_err(), "no unbound state exists");
}

#[test]
fn local_adapter_refuses_keeper_and_verdict_kinds_by_construction() {
    let mut adapter = LocalAdapter::new(FakeModel {
        reply: "proposal".to_owned(),
        seen_num_ctx: None,
    });
    for kind in [
        TaskKind::KeeperExclusion,
        TaskKind::CensusVerdict,
        TaskKind::LaneJudgement,
    ] {
        match adapter.propose(&task(kind)) {
            Err(AgentError::KindRefused { .. }) => {}
            other => panic!("{kind:?} must be refused, got {other:?}"),
        }
    }
    // Comprehension proposals are its one serving kind.
    assert!(
        adapter
            .propose(&task(TaskKind::ComprehensionProposal))
            .is_ok()
    );
}

#[test]
fn gated_agent_discards_the_models_confidence_label() {
    // The fake model claims "high" (the adapter stamps the label the
    // model would claim); with zero evidence refs the rubric records
    // Low. The label is never signal.
    let adapter = LocalAdapter::new(FakeModel {
        reply: "it increments a counter".to_owned(),
        seen_num_ctx: None,
    });
    let mut gated = GatedAgent::new(adapter, PassGate);
    let accepted = gated
        .submit(&task(TaskKind::ComprehensionProposal))
        .unwrap();
    assert_eq!(accepted.rubric_confidence, RubricConfidence::Low);
}

#[test]
fn gate_rejection_keeps_the_proposal_out_of_the_record() {
    let adapter = LocalAdapter::new(FakeModel {
        reply: "wrong".to_owned(),
        seen_num_ctx: None,
    });
    let mut gated = GatedAgent::new(adapter, FailGate);
    match gated.submit(&task(TaskKind::ComprehensionProposal)) {
        Err(AgentError::GateRejected { .. }) => {}
        other => panic!("expected GateRejected, got {other:?}"),
    }
}

#[test]
fn anthropic_stub_spends_nothing_unauthorised() {
    let mut stub = AnthropicStubAdapter {
        authorisation: bareback_anthropic::ApiAuthorisation::none(),
    };
    match stub.propose(&task(TaskKind::LaneJudgement)) {
        Err(AgentError::Unavailable { detail }) => {
            assert!(detail.contains("0.3.0"), "{detail}");
        }
        other => panic!("expected Unavailable, got {other:?}"),
    }
    assert_eq!(bareback_anthropic::PINNED_SDK_VERSION, "0.3.0");
    assert!(!bareback_anthropic::sdk_client_type_name().is_empty());
}

#[test]
fn lane_adapter_emits_a_brief_and_ingests_a_handoff() {
    let dir = std::env::temp_dir().join(format!("bareback-agents-{}", std::process::id()));
    let lane = LaneAdapter {
        brief_dir: dir.join("briefs"),
        handoff_dir: dir.join("handoffs"),
    };
    let path = lane.emit_brief(&task(TaskKind::LaneJudgement)).unwrap();
    assert!(path.exists());
    assert!(lane.ingest_handoff("t-1").unwrap().is_none());
    std::fs::create_dir_all(lane.handoff_dir.clone()).unwrap();
    std::fs::write(lane.handoff_dir.join("t-1.md"), "landed").unwrap();
    assert_eq!(
        lane.ingest_handoff("t-1").unwrap().as_deref(),
        Some("landed")
    );
}
