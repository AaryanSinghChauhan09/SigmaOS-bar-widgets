//! bar-widgets — SigmaOS bar widget catalog and registry.
//!
//! Usage:
//!   bar-widgets list [category]        List widgets (optional category)
//!   bar-widgets show <name>            Show widget spec
//!   bar-widgets add <name> <category> [interval]
//!                                      Register a custom/* widget
//!   bar-widgets remove <name>          Remove a custom widget
//!   bar-widgets check <name> <json>    Check config keys against spec
//!   bar-widgets path                   Show registry path used
//!
//! Registry file: ~/.config/bar-widgets/widgets.json (XDG-aware).

use sigmaos_bar_widgets::widget::{Category, WidgetRegistry, WidgetSpec};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn registry_path() -> PathBuf {
    WidgetRegistry::default_paths()
        .into_iter()
        .find(|p| p.exists())
        .unwrap_or_else(|| {
            std::env::var("XDG_CONFIG_HOME")
                .map(|x| PathBuf::from(x).join("bar-widgets/widgets.json"))
                .or_else(|_| {
                    std::env::var("HOME")
                        .map(|h| PathBuf::from(h).join(".config/bar-widgets/widgets.json"))
                })
                .unwrap_or_else(|_| PathBuf::from("widgets.json"))
        })
}

fn emit(s: &str) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match out.write_all(s.as_bytes()).and_then(|_| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bar-widgets: write failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: bar-widgets list|show|add|remove|check|path [args]");
    std::process::exit(2);
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("bar-widgets: {e}");
    ExitCode::FAILURE
}

fn parse_category(s: &str) -> Option<Category> {
    Category::ALL.iter().copied().find(|c| c.to_string() == s)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let reg_path = registry_path();
    let mut reg = match WidgetRegistry::load(&reg_path) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };

    match cmd.as_str() {
        "path" => emit(&format!("{}\n", reg_path.display())),
        "list" => {
            let cat = args.get(1).and_then(|s| parse_category(s));
            let widgets: Vec<_> = match cat {
                Some(c) => reg.in_category(c),
                None => reg.all(),
            };
            let mut s = String::new();
            for w in widgets {
                s.push_str(&format!(
                    "{}\t{}\tint={}s\t{}\n",
                    w.name,
                    w.category,
                    w.interval,
                    if w.builtin { "builtin" } else { "custom" }
                ));
            }
            emit(&s)
        }
        "show" => {
            let Some(name) = args.get(1) else { usage() };
            match reg.get(name) {
                Some(w) => match serde_json::to_string_pretty(&w) {
                    Ok(j) => emit(&format!("{j}\n")),
                    Err(e) => fail(e),
                },
                None => fail(format!("no widget '{name}'")),
            }
        }
        "add" => {
            let (Some(name), Some(cat_s)) = (args.get(1), args.get(2)) else {
                usage()
            };
            let Some(cat) = parse_category(cat_s) else {
                return fail(format!("unknown category '{cat_s}' (system/time/audio/desktop/hardware/custom/session/network)"));
            };
            let interval = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(5);
            let spec = WidgetSpec {
                name: name.clone(),
                description: String::new(),
                category: cat,
                interval,
                config_keys: Vec::new(),
                builtin: false,
            };
            match reg.register(spec).and_then(|_| reg.save(&reg_path)) {
                Ok(()) => {
                    println!("registered {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "remove" => {
            let Some(name) = args.get(1) else { usage() };
            if !reg.remove(name) {
                return fail(format!("no custom widget '{name}'"));
            }
            match reg.save(&reg_path) {
                Ok(()) => {
                    println!("removed {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "check" => {
            let (Some(name), Some(json)) = (args.get(1), args.get(2)) else {
                usage()
            };
            match reg.get(name) {
                Some(_) => {
                    let parsed: serde_json::Value = match serde_json::from_str(json) {
                        Ok(v) => v,
                        Err(e) => return fail(format!("bad json: {e}")),
                    };
                    let obj = parsed.as_object().cloned().unwrap_or_default();
                    let unknown = reg.unknown_config_keys(name, &obj);
                    if unknown.is_empty() {
                        println!("ok: all config keys known for {name}");
                        ExitCode::SUCCESS
                    } else {
                        println!(
                            "warning: unknown config keys for {name}: {}",
                            unknown.join(", ")
                        );
                        ExitCode::SUCCESS
                    }
                }
                None => fail(format!("no widget '{name}'")),
            }
        }
        _ => usage(),
    }
}
