use clap::Parser;
use rtools_cl as cat;
use std::process::ExitCode;


#[derive(Parser)]
#[command(name = "cl", version = cat::VERSION, about = "rtools Cloud, Containers & CI/CD")]
struct Cli {
    /// Tool id, or 'list' to list this category's tools.
    tool: Option<String>,
    /// Engagement id (required by every tool).
    #[arg(long)]
    eng: Option<String>,
    /// Output JSONL file ('-' = stdout, default).
    #[arg(short = 'o', long)]
    out: Option<String>,
    /// Trailing tool-specific args.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    rest: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.tool.as_deref() {
        None | Some("list") => {
            use std::io::Write as _;
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            // A closed reader (`<bin> list | head`) exits quietly: no broken-pipe panic.
            if writeln!(out, "# cl — Cloud, Containers & CI/CD (45 tools, prefix 'cl-')").is_err() {
                return ExitCode::SUCCESS;
            }
            for (id, purpose, classic) in cat::TOOLS {
                if writeln!(out, "{id} — {purpose} (≈ {classic})").is_err() {
                    return ExitCode::SUCCESS;
                }
            }
            ExitCode::SUCCESS
        }
        Some(tool) => {
            let eng = cli.eng.unwrap_or_else(|| {
                eprintln!("cl: --eng <id> is required");
                std::process::exit(2);
            });
            let tool = if tool.starts_with("cl-") { tool.to_string() } else { format!("cl-{tool}") };
            if !cat::TOOLS.iter().any(|(id, _, _)| id == &tool) {
                eprintln!("cl: unknown tool id {tool} (run `cl list` for the roster)");
                return ExitCode::from(2);
            }
            match cat::run(&tool, &eng, &cli.out, &cli.rest) {
                Ok(()) => ExitCode::SUCCESS,
                // Piped stdout closed early (`<bin> <tool> | head`): quiet exit.
                Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("cl: error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}
