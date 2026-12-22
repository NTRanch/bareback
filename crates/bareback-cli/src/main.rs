//! The bareback CLI: dual usability — human verbs with readable
//! output, `--json` on every verb for the machine surface.

use bareback_core::backlog::seeded_backlog;
use bareback_core::character::{CharacterRun, CharacterSubject};
use bareback_core::intake::{AssetSubject, IntakeDecision, IntakeGate, TextSubject, Verdict};
use bareback_core::{Clearance, GateDecision, Run, Stage};
use bareback_mcp::{ServerCard, ToolManifest};
use bareback_store::{CharacterRunEvent, EventLog, RunEvent};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    let args: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--json")
        .collect();
    match run(&args, json) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("bareback: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[&str], json: bool) -> Result<String, String> {
    match args {
        ["backlog"] => {
            let backlog = seeded_backlog();
            if json {
                return serde_json::to_string_pretty(&backlog).map_err(|e| e.to_string());
            }
            let mut out = format!("Seeded blocker backlog: {} records\n", backlog.len());
            for b in &backlog {
                out.push_str(&format!(
                    "- {} [{}] ({:?}) {}\n",
                    b.id, b.register_ref, b.disposition, b.summary
                ));
            }
            Ok(out.trim_end().to_owned())
        }
        ["new-run", store, id, title] => {
            let mut log = EventLog::open(store).map_err(|e| e.to_string())?;
            let run = Run::new(*id, *title, Clearance::Cleared, "sha256:unset");
            log.append(RunEvent::Created {
                run: Box::new(run.clone()),
            })
            .map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&run).map_err(|e| e.to_string());
            }
            Ok(run.report())
        }
        ["report", store, id] => {
            let log = EventLog::open(store).map_err(|e| e.to_string())?;
            let run = log.replay(id).map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&run).map_err(|e| e.to_string());
            }
            Ok(run.report())
        }
        ["new-character-run", store, id, name] => {
            let mut log = EventLog::open(store).map_err(|e| e.to_string())?;
            let run = CharacterRun::new(
                *id,
                *name,
                CharacterSubject::MeshRigPackage {
                    package: "unset".to_owned(),
                },
                Clearance::Cleared,
                "sha256:unset",
            );
            log.append(RunEvent::Character(CharacterRunEvent::Created {
                run: Box::new(run.clone()),
            }))
            .map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&run).map_err(|e| e.to_string());
            }
            Ok(run.report())
        }
        ["character-report", store, id] => {
            let log = EventLog::open(store).map_err(|e| e.to_string())?;
            let run = log.replay_character(id).map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&run).map_err(|e| e.to_string());
            }
            Ok(run.report())
        }
        ["advance", store, id] => {
            let mut log = EventLog::open(store).map_err(|e| e.to_string())?;
            let mut run = log.replay(id).map_err(|e| e.to_string())?;
            let from = run.stage;
            if from == Stage::S6ClosureCensus {
                return Err(
                    "run is at S6 closure census; use `close` to consult the closure gate"
                        .to_owned(),
                );
            }
            match run.advance() {
                GateDecision::Allow => {
                    let to = run.stage;
                    log.append(RunEvent::StageAdvanced {
                        run_id: (*id).to_owned(),
                        from,
                        to,
                    })
                    .map_err(|e| e.to_string())?;
                    if json {
                        return serde_json::to_string_pretty(&run).map_err(|e| e.to_string());
                    }
                    Ok(format!(
                        "gate: ALLOW \u{2014} run {id} advanced {from} \u{2192} {to}\n{}",
                        run.report()
                    ))
                }
                GateDecision::Refuse { reasons } => {
                    log.append(RunEvent::GateFailed {
                        run_id: (*id).to_owned(),
                        stage: from,
                    })
                    .map_err(|e| e.to_string())?;
                    let named = reasons
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ");
                    Err(format!(
                        "gate: REFUSE at {from} \u{2014} {named}\n{}",
                        run.report()
                    ))
                }
            }
        }
        ["close", store, id] => {
            let mut log = EventLog::open(store).map_err(|e| e.to_string())?;
            let mut run = log.replay(id).map_err(|e| e.to_string())?;
            match run.close() {
                GateDecision::Allow => {
                    log.append(RunEvent::Closed {
                        run_id: (*id).to_owned(),
                    })
                    .map_err(|e| e.to_string())?;
                    if json {
                        return serde_json::to_string_pretty(&run).map_err(|e| e.to_string());
                    }
                    Ok(format!("gate: ALLOW \u{2014} run {id} closed\n{}", run.report()))
                }
                GateDecision::Refuse { reasons } => {
                    log.append(RunEvent::GateFailed {
                        run_id: (*id).to_owned(),
                        stage: Stage::S6ClosureCensus,
                    })
                    .map_err(|e| e.to_string())?;
                    let named = reasons
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ");
                    Err(format!(
                        "gate: REFUSE at closure \u{2014} {named}\n{}",
                        run.report()
                    ))
                }
            }
        }
        ["check-text", lane, kind, ..] => {
            let gate = IntakeGate::ntranch().map_err(|e| e.to_string())?;
            let subject = TextSubject::new(args[3..].join(" "), (*lane).to_owned(), (*kind).to_owned())
                .map_err(|e| e.to_string())?;
            let decision = gate.decide_text(&subject).map_err(|e| e.to_string())?;
            intake_report(&decision, gate.version(), json)
        }
        ["check-asset", lane, kind, stamp, character, family, ..] => {
            let gate = IntakeGate::ntranch().map_err(|e| e.to_string())?;
            let none = |s: &str| (s != "-").then(|| s.to_owned());
            let subject = AssetSubject::new(
                (*lane).to_owned(),
                none(stamp),
                none(character),
                args[6..].iter().map(|m| (*m).to_owned()).collect(),
                none(family),
            )
            .map_err(|e| e.to_string())?;
            let decision = match *kind {
                "asset" => gate.decide_asset(&subject),
                "upload" => gate.decide_upload(&subject),
                other => {
                    return Err(format!(
                        "check-asset kind must be `asset` or `upload`, got `{other}`"
                    ))
                }
            }
            .map_err(|e| e.to_string())?;
            intake_report(&decision, gate.version(), json)
        }
        ["manifest-check", card_path, ..] => {
            let text = std::fs::read_to_string(card_path).map_err(|e| e.to_string())?;
            let card: ServerCard = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            let manifest = ToolManifest::pin(&card);
            let planned: Vec<&str> = args[2..].to_vec();
            let planned_refs: Vec<&str> = planned.clone();
            match manifest.check_plan(&planned_refs) {
                Ok(()) => {
                    if json {
                        return serde_json::to_string_pretty(&manifest)
                            .map_err(|e| e.to_string());
                    }
                    Ok(format!(
                        "availability gate: PASS — {} rungs, all enumerated by {} {} (tools hash {})",
                        planned.len(),
                        manifest.server_id,
                        manifest.version,
                        manifest.tools_hash
                    ))
                }
                Err(e) => Err(format!("availability gate: FAIL — {e}")),
            }
        }
        _ => Err(
            "usage: bareback [--json] <backlog | new-run <store> <id> <title> | report <store> <id> | advance <store> <id> | close <store> <id> | new-character-run <store> <id> <name> | character-report <store> <id> | check-text <lane> <kind> <text ...> | check-asset <lane> <asset|upload> <stamp|-> <character|-> <family|-> [model ...] | manifest-check <card.json> [rung ...]>"
                .to_owned(),
        ),
    }
}

/// The intake gate's answer, in the gate verbs' shape: ALLOW returns
/// the formatted decision; DENY is an error carrying it (exit 1).
fn intake_report(
    decision: &IntakeDecision,
    pack_version: &str,
    json: bool,
) -> Result<String, String> {
    if json {
        let rendered = serde_json::to_string_pretty(decision).map_err(|e| e.to_string())?;
        return if decision.overall == Verdict::Allow {
            Ok(rendered)
        } else {
            Err(rendered)
        };
    }
    let mut out = format!(
        "intake: {} \u{2014} pack {} v{}, subject {}/{}, sha256 {}\n",
        match decision.overall {
            Verdict::Allow => "ALLOW",
            Verdict::Deny => "DENY",
        },
        decision.pack_id,
        pack_version,
        decision.subject_lane,
        decision.subject_kind,
        decision.subject_sha256,
    );
    for check in &decision.checks {
        out.push_str(&format!(
            "  {} [{}] {}{}\n",
            check.check_id,
            check.mode.as_str(),
            if check.applicable {
                match check.verdict {
                    Verdict::Allow => "allow",
                    Verdict::Deny => "DENY",
                }
            } else {
                "not applicable"
            },
            if check.would_deny {
                format!(
                    " \u{2014} {} (matched: {})",
                    check.reason_codes.join(", "),
                    check.matched_terms.join(", ")
                )
            } else {
                String::new()
            },
        ));
    }
    let out = out.trim_end().to_owned();
    if decision.overall == Verdict::Allow {
        Ok(out)
    } else {
        Err(out)
    }
}
