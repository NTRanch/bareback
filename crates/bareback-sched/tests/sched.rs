use bareback_core::Stage;
use bareback_sched::*;

#[test]
fn stage_dag_orders_stages_and_fans_out_adaptation() {
    let classes = vec!["code".to_owned(), "sex_act_animations".to_owned()];
    let dag = stage_dag("run-1", &classes);
    // Every stage appears; S3 has one node per class plus a join.
    for stage in Stage::ALL {
        assert!(dag.iter().any(|n| n.stage == stage), "missing {stage}");
    }
    let s3: Vec<&TaskNode> = dag
        .iter()
        .filter(|n| n.stage == Stage::S3Adaptation)
        .collect();
    assert_eq!(s3.len(), 3);
    // Dependencies chain: each stage's first node depends on the prior
    // stage's node.
    let s1 = dag.iter().find(|n| n.stage == Stage::S1Extraction).unwrap();
    let s0 = dag
        .iter()
        .find(|n| n.stage == Stage::S0IntakeCensus)
        .unwrap();
    assert_eq!(s1.depends_on, vec![s0.id.clone()]);
}

#[test]
fn sync_and_async_fan_out_return_the_same_outputs() {
    let tasks: Vec<String> = (0..8).map(|i| format!("task-{i}")).collect();
    let sync_out = run_sync(tasks.clone(), 3, |t| Ok(format!("done:{t}")));
    let async_out = run_async(tasks, 3, |t| Ok(format!("done:{t}"))).finish();
    assert_eq!(sync_out, async_out);
    assert_eq!(sync_out.len(), 8);
    assert!(sync_out.iter().all(|r| r.is_ok()));
}

#[test]
fn async_batch_polls_without_blocking() {
    let mut batch = run_async(vec!["a".to_owned(), "b".to_owned()], 2, |t| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        Ok(t)
    });
    // Polling immediately may return 0; it must never block or panic.
    let _ = batch.poll();
    let out = batch.finish();
    assert_eq!(out.len(), 2);
}

struct RefusingBroker {
    refusals_left: usize,
}

impl BrokerClient for RefusingBroker {
    fn submit(&mut self, _job: &BrokerJob) -> BrokerReply {
        if self.refusals_left > 0 {
            self.refusals_left -= 1;
            BrokerReply::Refused {
                reason: "global-lock".to_owned(),
            }
        } else {
            BrokerReply::Admitted {
                handle: "handle-1".to_owned(),
            }
        }
    }
}

fn job() -> BrokerJob {
    BrokerJob {
        job_id: "bareback-proof-20261220".to_owned(),
        class: "cpu".to_owned(),
        declared_peak_gib: 12,
        command_digest: "sha256:cmd".to_owned(),
    }
}

#[test]
fn broker_refusals_are_waits_inside_a_bounded_round() {
    let mut broker = RefusingBroker { refusals_left: 2 };
    let mut seen = Vec::new();
    let outcome = submit_bounded(&mut broker, &job(), 5, |attempt, reason| {
        seen.push((attempt, reason.to_owned()));
    });
    assert_eq!(
        outcome,
        BrokerOutcome::Admitted {
            handle: "handle-1".to_owned(),
            attempts: 3
        }
    );
    assert_eq!(seen.len(), 2, "every refusal is progress-logged");
}

#[test]
fn exhausted_round_keeps_the_same_job_identity() {
    let mut broker = RefusingBroker { refusals_left: 99 };
    let j = job();
    let outcome = submit_bounded(&mut broker, &j, 4, |_, _| {});
    assert_eq!(
        outcome,
        BrokerOutcome::RoundExhausted {
            attempts: 4,
            last_reason: "global-lock".to_owned()
        }
    );
    // The anchor is the job id itself; nothing in the API mints a new
    // one for a retry, so waiter age cannot lapse by resubmission.
    assert_eq!(j.job_id, "bareback-proof-20261220");
}

#[test]
#[should_panic(expected = "at least 1 GiB")]
fn zero_declared_peak_is_refused() {
    struct AlwaysAdmit;
    impl BrokerClient for AlwaysAdmit {
        fn submit(&mut self, _job: &BrokerJob) -> BrokerReply {
            BrokerReply::Admitted {
                handle: "h".to_owned(),
            }
        }
    }
    let job = BrokerJob {
        job_id: "j".to_owned(),
        class: "cpu".to_owned(),
        declared_peak_gib: 0,
        command_digest: "d".to_owned(),
    };
    let _ = submit_bounded(&mut AlwaysAdmit, &job, 1, |_, _| {});
}
