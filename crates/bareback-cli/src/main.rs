//! The bareback CLI: dual usability — human verbs with readable
//! output, `--json` on every verb for the machine surface.

use bareback_core::backlog::seeded_backlog;
use bareback_core::character::{CharacterRun, CharacterSubject};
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
            "usage: bareback [--json] <backlog | new-run <store> <id> <title> | report <store> <id> | advance <store> <id> | close <store> <id> | new-character-run <store> <id> <name> | character-report <store> <id> | manifest-check <card.json> [rung ...]>"
                .to_owned(),
        ),
    }
}
