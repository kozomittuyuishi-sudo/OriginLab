use std::path::PathBuf;
use std::process::ExitCode;

use ades_application::{Application, ReportOutput};

struct Args {
    command: String,
    subcommand: Option<String>,
    db: Option<PathBuf>,
    metadata: Option<PathBuf>,
    query: Option<String>,
    format: String,
    out: Option<PathBuf>,
    verbose: bool,
}

impl Args {
    fn parse() -> Result<Self, String> {
        let mut args = std::env::args().skip(1);
        let command = args.next().ok_or_else(|| "missing command".to_string())?;
        let mut out = Self {
            command,
            subcommand: None,
            db: None,
            metadata: None,
            query: None,
            format: "text".to_string(),
            out: None,
            verbose: false,
        };
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--db" => out.db = Some(PathBuf::from(args.next().ok_or("missing --db value")?)),
                "--metadata" => out.metadata = Some(PathBuf::from(args.next().ok_or("missing --metadata value")?)),
                "--query" => out.query = Some(args.next().ok_or("missing --query value")?),
                "--format" => out.format = args.next().ok_or("missing --format value")?,
                "--out" => out.out = Some(PathBuf::from(args.next().ok_or("missing --out value")?)),
                "--verbose" | "-v" => out.verbose = true,
                "-h" | "--help" => {
                    print_help();
                    std::process::exit(0);
                }
                other => {
                    if (out.command == "audit" || out.command == "rules") && out.subcommand.is_none() {
                        out.subcommand = Some(other.to_string());
                    } else {
                        return Err(format!("unknown argument: {other}"));
                    }
                }
            }
        }
        Ok(out)
    }
}

fn print_help() {
    println!("ADES Mark I M1.0 read-only SQLite vertical slice");
    println!();
    println!("Commands:");
    println!("  inspect --db <PATH> [--metadata <PATH>] [--format text|json] [--out <PATH>]");
    println!("  diagnose --db <PATH> [--metadata <PATH>] [--format text|json] [--out <PATH>]");
    println!("  report --db <PATH> [--metadata <PATH>] [--format text|json] [--out <PATH>]");
    println!("  run --db <PATH> [--metadata <PATH>] [--format text|json] [--out <PATH>]");
    println!("  plan --db <PATH> --query <SQL> [--metadata <PATH>] [--format text|json] [--out <PATH>]");
    println!("  audit verify --metadata <PATH> [--verbose]");
    println!("  rules list --metadata <PATH> [--verbose]");
    println!("  version");
    println!();
    println!("Default metadata path: .ades/metadata.db");
    println!("The source database is opened read-only. ADES never writes to it.");
}

fn metadata_path(args: &Args) -> PathBuf {
    args.metadata.clone().unwrap_or_else(|| PathBuf::from(".ades/metadata.db"))
}

fn write_output(text: &str, out: &Option<PathBuf>) -> Result<(), String> {
    match out {
        Some(path) => std::fs::write(path, text).map_err(|e| e.to_string()),
        None => {
            print!("{text}");
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse()?;
    let verbose = args.verbose;
    if verbose {
        eprintln!("verbose: enabled");
    }

    match args.command.as_str() {
        "version" => {
            println!("ADES Mark I M1.0 0.1.0");
            println!("Rust: {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        "inspect" | "diagnose" | "report" | "run" => {
            let db = args.db.clone().ok_or("missing --db")?;
            let app = Application::open(metadata_path(&args)).map_err(|e| e.to_string())?;
            if args.command == "inspect" {
                let result = app.inspect(&db).map_err(|e| e.to_string())?;
                let text = format!(
                    "inspected {}\ntables: {}\nevidence: {}\nfacts: {}\nsnapshot: {}\ncompleteness: {:?}\n",
                    result.source.display_label,
                    result.table_names.len(),
                    result.evidence_count,
                    result.fact_count,
                    result.snapshot.snapshot_id,
                    result.snapshot.completeness
                );
                let json = serde_json::to_string_pretty(&serde_json::json!({
                    "source_id": result.source.source_id,
                    "display_label": result.source.display_label,
                    "snapshot_id": result.snapshot.snapshot_id,
                    "completeness": format!("{:?}", result.snapshot.completeness),
                    "schema_fingerprint": result.snapshot.schema_fingerprint,
                    "table_count": result.table_names.len(),
                    "evidence_count": result.evidence_count,
                    "fact_count": result.fact_count,
                    "tables": result.table_names,
                }))
                .map_err(|e| e.to_string())?;
                emit(&args, &text, &json)
            } else if args.command == "diagnose" {
                let diagnosis = app.diagnose(&db).map_err(|e| e.to_string())?;
                let text = format!(
                    "diagnosis {}\nfindings: {}\nrecommendations: {}\n",
                    diagnosis.snapshot_id,
                    diagnosis.findings.len(),
                    diagnosis.recommendations.len()
                );
                let json = serde_json::to_string_pretty(&diagnosis).map_err(|e| e.to_string())?;
                emit(&args, &text, &json)
            } else if args.command == "report" {
                let report = app.report(&db).map_err(|e| e.to_string())?;
                emit_report(&args, &report)
            } else {
                let run = app.run(&db).map_err(|e| e.to_string())?;
                emit_report(&args, &run.report)
            }
        }
        "plan" => {
            let db = args.db.clone().ok_or("missing --db")?;
            let query = args.query.clone().ok_or("missing --query")?;
            let app = Application::open(metadata_path(&args)).map_err(|e| e.to_string())?;
            let result = app.plan(&db, &query).map_err(|e| e.to_string())?;
            let text = format!(
                "query plan for:\n{}\n\nsteps:\n",
                result.query
            ) + &result
                .steps
                .iter()
                .map(|s| format!("  id={} parent={} {}\n", s.id, s.parent, s.detail))
                .collect::<String>();
            let json = serde_json::to_string_pretty(&serde_json::json!({
                "query": result.query,
                "steps": result.steps,
                "completeness": format!("{:?}", result.completeness),
                "warnings": result.warnings,
            }))
            .map_err(|e| e.to_string())?;
            emit(&args, &text, &json)
        }
        "audit" => {
            let subcommand = args.subcommand.as_deref().ok_or("missing subcommand: audit verify")?;
            if subcommand != "verify" {
                return Err(format!("unknown audit subcommand: {subcommand}"));
            }
            let metadata = metadata_path(&args);
            let app = Application::open(&metadata).map_err(|e| e.to_string())?;
            let events = app.audit_verify().map_err(|e| e.to_string())?;
            let text = format!("audit verified: {} events\n", events.len());
            let json = serde_json::to_string_pretty(&events).map_err(|e| e.to_string())?;
            emit(&args, &text, &json)
        }
        "rules" => {
            let subcommand = args.subcommand.as_deref().ok_or("missing subcommand: rules list")?;
            if subcommand != "list" {
                return Err(format!("unknown rules subcommand: {subcommand}"));
            }
            let metadata = metadata_path(&args);
            let app = Application::open(&metadata).map_err(|e| e.to_string())?;
            let pack = app
                .active_rule_pack()
                .map_err(|e| e.to_string())?
                .ok_or("no active rule pack")?;
            let text = format!(
                "rule pack {} {}\nrules: {}\n",
                pack.pack_id,
                pack.version,
                pack.rules.len()
            ) + &pack
                .rules
                .iter()
                .map(|r| format!("  - {} {} {:?}\n", r.rule_id, r.version, r.logic))
                .collect::<String>();
            let json = serde_json::to_string_pretty(&pack).map_err(|e| e.to_string())?;
            emit(&args, &text, &json)
        }
        other => Err(format!("unknown command: {other}")),
    }
}

fn emit(args: &Args, text: &str, json: &str) -> Result<(), String> {
    let payload = if args.format == "json" { json } else { text };
    write_output(payload, &args.out)
}

fn emit_report(args: &Args, report: &ReportOutput) -> Result<(), String> {
    let payload = if args.format == "json" {
        report.json.as_str()
    } else {
        report.text.as_str()
    };
    write_output(payload, &args.out)
}
