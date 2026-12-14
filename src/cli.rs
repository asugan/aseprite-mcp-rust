// Command-line flags for people and install scripts. MCP clients start the server without flags.
use super::*;
use std::{ffi::OsString, fs, process::ExitCode};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const LUA_MARKER: &str = "ASEPRITE_MCP_LUA_API";

fn help() -> String {
    format!(
        "aseprite-mcp-rust {VERSION}
Aseprite pixel art tools over MCP stdio.

Usage:
  aseprite-mcp-rust            Run the MCP server on stdin/stdout (started by an MCP client)
  aseprite-mcp-rust --check    Check Aseprite, Lua scripting and the snapshot directory
  aseprite-mcp-rust --version  Print the version
  aseprite-mcp-rust --help     Print this help

Environment:
  ASEPRITE_PATH             Aseprite executable (default: PATH, then common install locations)
  ASEPRITE_TIMEOUT_SECONDS  Time limit for each Aseprite run (default: 60)
  ASEPRITE_SNAPSHOT_DIR     Snapshot directory (default: ~/.aseprite-mcp/snapshots)

https://github.com/asugan/aseprite-mcp-rust"
    )
}

/// Handles command-line flags. Returns `None` when the MCP server should start.
pub fn run(args: impl IntoIterator<Item = OsString>) -> Option<ExitCode> {
    let args: Vec<OsString> = args.into_iter().collect();
    let flag = match args.as_slice() {
        [] => return None,
        [flag] => flag.to_str().unwrap_or_default(),
        _ => "",
    };
    match flag {
        "-V" | "--version" => println!("aseprite-mcp-rust {VERSION}"),
        "-h" | "--help" => println!("{}", help()),
        "--check" => return Some(check()),
        _ => {
            let shown: Vec<_> = args.iter().map(|a| a.to_string_lossy()).collect();
            eprintln!(
                "aseprite-mcp-rust: unexpected arguments: {}\nRun with --help for usage.",
                shown.join(" ")
            );
            return Some(ExitCode::from(2));
        }
    }
    Some(ExitCode::SUCCESS)
}

fn check() -> ExitCode {
    println!("aseprite-mcp-rust {VERSION}");
    let mut failed = false;
    let mut report = |result: Result<String>, label: &str| match result {
        Ok(detail) => println!("ok    {label}: {detail}"),
        Err(e) => {
            failed = true;
            println!("FAIL  {label}: {e:#}");
        }
    };
    let (exe, source) = core::aseprite();
    // A bare command name in ASEPRITE_PATH is resolved through PATH at launch.
    let missing = exe.components().count() > 1 && !exe.is_file();
    let found = source != "not found" && !missing;
    report(
        if found {
            Ok(format!("{} ({source})", exe.display()))
        } else if missing {
            Err(anyhow::anyhow!(
                "{} from {source} does not exist",
                exe.display()
            ))
        } else {
            Err(anyhow::anyhow!(
                "not on PATH or in a common install location. Set ASEPRITE_PATH to the Aseprite executable"
            ))
        },
        "Aseprite",
    );
    if found {
        let version = core::command(&["--version"]).and_then(|out| {
            let line = out.lines().map(str::trim).find(|l| !l.is_empty());
            line.map(str::to_owned)
                .context("Aseprite printed nothing, so its script output cannot be read")
        });
        let launched = version.is_ok();
        report(version, "Version");
        if launched {
            let script = format!("print(\"{LUA_MARKER} \" .. tostring(app.apiVersion))");
            let lua = core::execute("", &script, true).and_then(|out| {
                let api = out.lines().find_map(|l| l.trim().strip_prefix(LUA_MARKER));
                api.map(|v| format!("API {}", v.trim()))
                    .context("the test script ran but printed nothing; this Aseprite build may lack Lua scripting")
            });
            report(lua, "Lua scripting");
        }
    }
    let snapshots = studio::snapshot_root().and_then(|root| {
        fs::create_dir_all(&root)
            .and_then(|_| tempfile::tempfile_in(&root))
            .with_context(|| format!("{} is not writable", root.display()))?;
        Ok(root.display().to_string())
    });
    report(snapshots, "Snapshots");
    if failed {
        println!(
            "\nSome checks failed. See https://github.com/asugan/aseprite-mcp-rust#troubleshooting"
        );
        ExitCode::FAILURE
    } else {
        println!("\nAll checks passed.");
        ExitCode::SUCCESS
    }
}
