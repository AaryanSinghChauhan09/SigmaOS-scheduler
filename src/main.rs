#![forbid(unsafe_code)]
//! SigmaOS-scheduler — scheduled-task manager CLI.
//!
//! State: $XDG_DATA_HOME/sigmaos/scheduler.json (or --file PATH)
//!
//!   add <id> "<name>" <frequency> "<command>"   frequency: once|hourly|daily|weekly|monthly
//!   list [--frequency F] [--status S] | get <id>
//!   enable <id> | disable <id> | run <id> | run-due
//!   remove <id> | stats

use sigmaos_scheduler::scheduler_manager::{
    ScheduleFrequency, ScheduleStatus, ScheduledTask, SchedulerManager,
};
use std::path::PathBuf;
use std::process::ExitCode;

fn state_path() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        })
        .join("sigmaos/scheduler.json")
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut path = state_path();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--file" && i + 1 < args.len() {
            path = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    if rest.is_empty() {
        eprintln!("usage: scheduler add|list|get|enable|disable|run|run-due|remove|stats ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mut mgr = match std::fs::read_to_string(&path)
        .ok()
        .and_then(|_| SchedulerManager::load_from(&path).ok())
    {
        Some(m) => m,
        None => SchedulerManager::new(),
    };
    let persist = |m: &SchedulerManager| -> Result<(), String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        m.save_to(&path)
    };
    let code = match rest[0].as_str() {
        "add" => {
            let (Some(id), Some(name), Some(freq)) = (rest.get(1), rest.get(2), rest.get(3)) else {
                return ExitCode::from(2);
            };
            if rest.len() < 5 {
                return ExitCode::from(2);
            }
            // command may contain spaces; join args 4..
            let cmd = rest[4..].join(" ");
            let Some(f) = ScheduleFrequency::parse(freq) else {
                return fail(format!(
                    "bad frequency '{freq}' (once|hourly|daily|weekly|monthly)"
                ));
            };
            let task = ScheduledTask::new(id.clone(), name.clone(), cmd, f);
            mgr.add_task(task);
            match persist(&mgr) {
                Ok(()) => {
                    println!("added {id} ({freq})");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "list" => {
            let freq = rest
                .iter()
                .position(|a| a == "--frequency")
                .and_then(|p| rest.get(p + 1))
                .and_then(|s| ScheduleFrequency::parse(s));
            let status = rest
                .iter()
                .position(|a| a == "--status")
                .and_then(|p| rest.get(p + 1))
                .and_then(|s| ScheduleStatus::parse(s));
            let entries: Vec<_> = mgr.tasks().collect();
            let entries: Vec<_> = entries
                .into_iter()
                .filter(|t| freq.is_none_or(|f| t.frequency == f))
                .filter(|t| status.is_none_or(|s| t.status == s))
                .collect();
            for t in entries {
                let en = if t.is_enabled { "" } else { " [disabled]" };
                println!(
                    "{:<14} {:<7} {:<10} {:<10} next={} {}{}",
                    t.id,
                    t.frequency.as_str(),
                    t.status.as_str(),
                    t.name,
                    t.next_run,
                    t.command,
                    en
                );
            }
            println!("-- {} task(s)", mgr.get_statistics().total_tasks);
            ExitCode::SUCCESS
        }
        "get" => {
            let Some(id) = rest.get(1) else {
                return ExitCode::from(2);
            };
            match mgr.get_task(id) {
                Some(t) => {
                    println!(
                        "id={} name={} freq={} status={} enabled={} next_run={} last_run={:?}",
                        t.id,
                        t.name,
                        t.frequency.as_str(),
                        t.status.as_str(),
                        t.is_enabled,
                        t.next_run,
                        t.last_run
                    );
                    println!("command: {}", t.command);
                    ExitCode::SUCCESS
                }
                None => fail(format!("task '{id}' not found")),
            }
        }
        "enable" | "disable" => {
            let Some(id) = rest.get(1) else {
                return ExitCode::from(2);
            };
            let r = if rest[0] == "enable" {
                mgr.enable_task(id)
            } else {
                mgr.disable_task(id)
            };
            match r {
                Ok(()) => match persist(&mgr) {
                    Ok(()) => {
                        println!("{} {id}", rest[0]);
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                },
                Err(e) => fail(e),
            }
        }
        "run" => {
            let Some(id) = rest.get(1) else {
                return ExitCode::from(2);
            };
            let result = mgr.run_task(id);
            match persist(&mgr) {
                Ok(()) => match result {
                    Ok(()) => {
                        println!("ran {id}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                },
                Err(e) => fail(e),
            }
        }
        "run-due" => {
            let t = now();
            let due: Vec<String> = mgr
                .tasks()
                .filter(|x| x.is_enabled && x.next_run <= t)
                .map(|x| x.id.clone())
                .collect();
            if due.is_empty() {
                println!("no tasks due");
                return ExitCode::SUCCESS;
            }
            let mut rc = ExitCode::SUCCESS;
            for id in due {
                match mgr.run_task(&id) {
                    Ok(()) => println!("ran {id}"),
                    Err(e) => {
                        eprintln!("error: {e}");
                        rc = ExitCode::FAILURE;
                    }
                }
            }
            match persist(&mgr) {
                Ok(()) => rc,
                Err(e) => fail(e),
            }
        }
        "remove" => {
            let Some(id) = rest.get(1) else {
                return ExitCode::from(2);
            };
            match mgr.remove_task(id) {
                Ok(()) => match persist(&mgr) {
                    Ok(()) => {
                        println!("removed {id}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                },
                Err(e) => fail(e),
            }
        }
        "stats" => {
            let st = mgr.get_statistics();
            println!(
                "total={} enabled={} pending={} failed={}",
                st.total_tasks, st.enabled_count, st.pending_count, st.failed_count
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", rest[0]);
            ExitCode::from(2)
        }
    };
    code
}
