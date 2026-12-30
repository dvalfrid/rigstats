use std::{
    env,
    path::{Path, PathBuf},
    process::{exit, Command},
};

fn main() {
    let task = env::args().nth(1).unwrap_or_default();
    let result = match task.as_str() {
        "build" => task_build(),
        "test" => task_test(),
        "clippy" => task_clippy(),
        "fmt" => task_fmt(false),
        "fmt-check" => task_fmt(true),
        "setup" => task_setup(),
        "verify" => task_verify(),
        "notices" => task_notices(),
        _ => {
            eprintln!("Unknown task: `{task}`");
            eprintln!("Available tasks:");
            eprintln!("  build      — publish sidecar + build egui release binary");
            eprintln!("  test       — run Rust tests (backend + egui)");
            eprintln!("  clippy     — clippy with -D warnings");
            eprintln!("  fmt        — format Rust and C# code (modifies files)");
            eprintln!("  fmt-check  — check Rust and C# formatting without modifying");
            eprintln!("  setup      — install lefthook git hooks (run once after cloning)");
            eprintln!(
                "  verify     — full pipeline (sidecar + tests + clippy + fmt-check + audit)"
            );
            eprintln!("  notices    — regenerate THIRD-PARTY-NOTICES.txt (needs cargo-about)");
            exit(1);
        }
    };
    if let Err(e) = result {
        eprintln!("\nxtask failed: {e}");
        exit(1);
    }
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has no parent directory")
        .to_path_buf()
}

fn run(cmd: &mut Command) -> Result<(), String> {
    let status = cmd
        .current_dir(project_root())
        .status()
        .map_err(|e| format!("failed to spawn `{cmd:?}`: {e}"))?;
    if !status.success() {
        return Err(format!("`{cmd:?}` exited with {status}"));
    }
    Ok(())
}

fn task_build() -> Result<(), String> {
    let mut publish = Command::new("dotnet");
    publish.args([
        "publish",
        "sensor-sidecar/sensor-sidecar.csproj",
        "-c",
        "Release",
        "-r",
        "win-x64",
        "--self-contained",
        "true",
        "-p:PublishSingleFile=true",
    ]);
    // The release workflow sets the tag's version (1.53.0-rc.3); the app
    // takes it through `update_check::APP_VERSION`, the service as its
    // version here — the csproj's only moves with real releases, so a
    // release candidate's service said 1.52.0 in its log.
    if let Ok(version) = std::env::var("RIGSTATS_VERSION") {
        publish.arg(format!("-p:Version={version}"));
    }
    run(&mut publish)?;
    run(Command::new("cargo").args([
        "build",
        "--release",
        "--manifest-path",
        "src-egui/Cargo.toml",
    ]))?;
    // The installer packs it next to the exes (#649).
    task_notices()
}

fn task_test() -> Result<(), String> {
    run(Command::new("cargo").args(["test", "--manifest-path", "rigstats-backend/Cargo.toml"]))?;
    run(Command::new("cargo").args(["test", "--manifest-path", "src-egui/Cargo.toml"]))?;
    Ok(())
}

fn task_clippy() -> Result<(), String> {
    for manifest in [
        "rigstats-backend/Cargo.toml",
        "src-egui/Cargo.toml",
        "xtask/Cargo.toml",
    ] {
        run(Command::new("cargo").args([
            "clippy",
            "--manifest-path",
            manifest,
            "--",
            "-D",
            "warnings",
        ]))?;
    }
    Ok(())
}

fn task_fmt(check: bool) -> Result<(), String> {
    for manifest in [
        "rigstats-backend/Cargo.toml",
        "src-egui/Cargo.toml",
        "xtask/Cargo.toml",
    ] {
        let mut cmd = Command::new("cargo");
        cmd.args(["fmt", "--manifest-path", manifest]);
        if check {
            cmd.args(["--", "--check"]);
        }
        run(&mut cmd)?;
    }
    // C# layout (#381): indentation, spacing and LF line ends per .editorconfig.
    // Code rules are checked by the build itself (analyzers, warnings as errors).
    for project in [
        "sensor-sidecar/sensor-sidecar.csproj",
        "sensor-sidecar.Tests/sensor-sidecar.Tests.csproj",
    ] {
        let mut cmd = Command::new("dotnet");
        cmd.args(["format", "whitespace", project]);
        if check {
            cmd.arg("--verify-no-changes");
        }
        run(&mut cmd)?;
    }
    Ok(())
}

fn task_setup() -> Result<(), String> {
    if Command::new("lefthook").arg("--version").status().is_err() {
        println!("lefthook not found — installing via winget...");
        if run(Command::new("winget").args([
            "install",
            "--id",
            "evilmartians.lefthook",
            "-e",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ]))
        .is_ok()
        {
            println!("Installed. Open a new terminal and run `cargo xtask setup` again.");
            return Ok(());
        }
        return Err("Could not install lefthook automatically.\n\
             Install manually and re-run:\n\
             \n  winget install evilmartians.lefthook\
             \n  scoop install lefthook"
            .to_owned());
    }
    run(Command::new("lefthook").arg("install"))?;
    println!("Git hooks installed.");
    Ok(())
}

fn task_verify() -> Result<(), String> {
    println!("── pad.xml ─────────────────────────────────────────────────────");
    check_pad_xml()?;

    println!("── Cargo.lock version ──────────────────────────────────────────");
    check_cargo_lock_version()?;

    println!("── sidecar ─────────────────────────────────────────────────────");
    run(Command::new("dotnet").args([
        "publish",
        "sensor-sidecar/sensor-sidecar.csproj",
        "-c",
        "Release",
        "-r",
        "win-x64",
        "--self-contained",
        "true",
        "-p:PublishSingleFile=true",
    ]))?;

    println!("── test: sidecar ───────────────────────────────────────────────");
    run(Command::new("dotnet").args([
        "test",
        "sensor-sidecar.Tests/sensor-sidecar.Tests.csproj",
        "-c",
        "Release",
    ]))?;

    println!("── test: rigstats-backend ──────────────────────────────────────");
    run(Command::new("cargo").args(["test", "--manifest-path", "rigstats-backend/Cargo.toml"]))?;

    println!("── test: src-egui ──────────────────────────────────────────────");
    run(Command::new("cargo").args(["test", "--manifest-path", "src-egui/Cargo.toml"]))?;

    println!("── clippy ──────────────────────────────────────────────────────");
    task_clippy()?;

    println!("── fmt check ───────────────────────────────────────────────────");
    task_fmt(true)?;

    println!("── winget dependencies ─────────────────────────────────────────");
    check_winget_dependencies()?;

    println!("── audit: Rust dependencies ────────────────────────────────────");
    check_rust_advisories()?;

    println!("── third-party notices ─────────────────────────────────────────");
    check_notices()?;

    println!("── all checks passed ───────────────────────────────────────────");
    Ok(())
}

/// The licence texts the installer ships (#649). Generated by every build
/// into `target/`, never committed, so it can't go stale when Dependabot
/// moves a crate.
const NOTICES: &str = "target/THIRD-PARTY-NOTICES.txt";

const CARGO_ABOUT_HINT: &str =
    "cargo install cargo-about --version 0.9.2 --locked --features cli (the version CI pins)";

const NOTICES_HEADER: &str = "\
RIGStats - third-party notices

RIGStats itself is MIT-licensed (LICENSE, https://github.com/dvalfrid/rigstats).
It includes the open-source components below, each with its licence text.
";

/// Header + the sensor service's components (`build/notices/sidecar.txt`,
/// kept by hand) + the Rust crates' licences from cargo-about. Fails on a
/// licence `build/notices/about.toml` doesn't accept.
fn notices_text() -> Result<String, String> {
    let root = project_root();
    // To a file: cargo-about refuses stdout under PowerShell (encoding).
    let rust_file = root.join("target/rust-notices.txt");
    run(Command::new("cargo").args([
        "about",
        "generate",
        "-c",
        "build/notices/about.toml",
        "--manifest-path",
        "src-egui/Cargo.toml",
        "-o",
        "target/rust-notices.txt",
        "build/notices/about.hbs",
    ]))?;
    let rust = std::fs::read_to_string(&rust_file).map_err(|e| e.to_string())?;
    let sidecar = std::fs::read_to_string(root.join("build/notices/sidecar.txt"))
        .map_err(|e| format!("build/notices/sidecar.txt: {e}"))?;
    Ok(format!("{NOTICES_HEADER}\n{sidecar}\n{rust}").replace("\r\n", "\n"))
}

fn cargo_about_installed() -> bool {
    Command::new("cargo")
        .args(["about", "--version"])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn task_notices() -> Result<(), String> {
    if !cargo_about_installed() {
        return Err(format!("cargo-about is not installed: {CARGO_ABOUT_HINT}"));
    }
    std::fs::write(project_root().join(NOTICES), notices_text()?).map_err(|e| e.to_string())?;
    println!("Wrote {NOTICES}.");
    Ok(())
}

/// What can break the notices before a release: a NuGet package that
/// `build/notices/sidecar.txt` doesn't name (Microsoft's own .NET packages
/// are covered by the runtime's entry), or a Rust licence `about.toml`
/// doesn't accept. The second needs cargo-about: required in CI, skipped
/// with a hint locally, like cargo-deny.
fn check_notices() -> Result<(), String> {
    let root = project_root();
    let sidecar = std::fs::read_to_string(root.join("build/notices/sidecar.txt"))
        .map_err(|e| format!("build/notices/sidecar.txt: {e}"))?;
    let out = Command::new("dotnet")
        .args([
            "list",
            "sensor-sidecar/sensor-sidecar.csproj",
            "package",
            "--include-transitive",
        ])
        .current_dir(&root)
        .output()
        .map_err(|e| format!("failed to run dotnet list package: {e}"))?;
    if !out.status.success() {
        return Err("dotnet list package failed".to_string());
    }
    let listing = String::from_utf8_lossy(&out.stdout);
    let missing: Vec<&str> = listing
        .lines()
        .filter_map(|l| l.trim().strip_prefix("> "))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|name| {
            !["Microsoft.", "System.", "runtime."]
                .iter()
                .any(|p| name.starts_with(p))
        })
        .filter(|name| !sidecar.contains(name))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "NuGet packages missing from build/notices/sidecar.txt: {} — add each with its licence text",
            missing.join(", ")
        ));
    }

    if !cargo_about_installed() {
        if env::var_os("CI").is_some() {
            return Err("cargo-about is not installed (required in CI)".to_string());
        }
        println!(
            "cargo-about not installed — Rust licences not checked. Install: {CARGO_ABOUT_HINT}"
        );
        return Ok(());
    }
    task_notices()
}

/// `cargo deny check advisories` against RustSec (#224; config in
/// `deny.toml`). NuGet packages are audited by the restore itself
/// (`NuGetAudit` in the csproj files). Required in CI; skipped with a hint
/// locally when cargo-deny isn't installed, so verify still runs.
fn check_rust_advisories() -> Result<(), String> {
    let installed = Command::new("cargo")
        .args(["deny", "--version"])
        .output()
        .is_ok_and(|o| o.status.success());
    if !installed {
        if env::var_os("CI").is_some() {
            return Err("cargo-deny is not installed (required in CI)".to_string());
        }
        println!("cargo-deny not installed — skipped. Install: cargo install cargo-deny --locked");
        return Ok(());
    }
    run(Command::new("cargo").args(["deny", "check", "advisories"]))
}

/// DLLs that ship with Windows 10+ itself (or are Windows API Sets) and never
/// require a winget package dependency.
const OS_DLL_ALLOWLIST: &[&str] = &[
    "kernel32.dll",
    "user32.dll",
    "gdi32.dll",
    "advapi32.dll",
    "shell32.dll",
    "shlwapi.dll",
    "ole32.dll",
    "oleaut32.dll",
    "comctl32.dll",
    "comdlg32.dll",
    "ws2_32.dll",
    "winmm.dll",
    "ntdll.dll",
    "crypt32.dll",
    "wintrust.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "dwmapi.dll",
    "d3d11.dll",
    "d3d12.dll",
    "dxgi.dll",
    "d2d1.dll",
    "dwrite.dll",
    "windows.storage.dll",
    "combase.dll",
    "rpcrt4.dll",
    "sechost.dll",
    "userenv.dll",
    "iphlpapi.dll",
    "setupapi.dll",
    "version.dll",
    "psapi.dll",
    "powrprof.dll",
    "propsys.dll",
    "uxtheme.dll",
    "msvcrt.dll",
    "imm32.dll",
    "oleacc.dll",
    "uiautomationcore.dll",
    "pdh.dll",
    "opengl32.dll",
];

/// Non-OS DLLs mapped to the winget `PackageIdentifier` that provides them.
/// Extend this when a new native dependency shows up in `check_winget_dependencies`.
const WINGET_DEP_MAP: &[(&str, &str)] = &[
    ("vcruntime140.dll", "Microsoft.VCRedist.2015+.x64"),
    ("vcruntime140_1.dll", "Microsoft.VCRedist.2015+.x64"),
    ("msvcp140.dll", "Microsoft.VCRedist.2015+.x64"),
    ("msvcp140_1.dll", "Microsoft.VCRedist.2015+.x64"),
    ("msvcp140_2.dll", "Microsoft.VCRedist.2015+.x64"),
    ("msvcp140_codecvt_ids.dll", "Microsoft.VCRedist.2015+.x64"),
    ("concrt140.dll", "Microsoft.VCRedist.2015+.x64"),
    ("vcomp140.dll", "Microsoft.VCRedist.2015+.x64"),
    ("vccorlib140.dll", "Microsoft.VCRedist.2015+.x64"),
    ("webview2loader.dll", "Microsoft.EdgeWebView2Runtime"),
];

/// Confirms the winget `Dependencies` we declare for `Codeby.RIGStats` (tracked in
/// `winget/dependencies.txt`) still match what `rigstats.exe` actually imports.
/// Catches both a newly-introduced native dependency winget doesn't know about yet,
/// and a stale dependency we no longer need — either one makes reviewers' lives
/// harder. `wingetcreate update` has no flag to set dependencies, so a mismatch here
/// must be fixed by hand in `winget/dependencies.txt` and in the live winget-pkgs
/// manifest before the next release is submitted.
fn check_winget_dependencies() -> Result<(), String> {
    let root = project_root();

    let exe_path = root.join("target/debug/rigstats.exe");
    run(Command::new("cargo").args([
        "build",
        "--manifest-path",
        "src-egui/Cargo.toml",
        "--bin",
        "rigstats",
    ]))?;

    let bytes = std::fs::read(&exe_path)
        .map_err(|e| format!("failed to read {}: {e}", exe_path.display()))?;
    let pe = goblin::pe::PE::parse(&bytes)
        .map_err(|e| format!("failed to parse {} as PE: {e}", exe_path.display()))?;

    let mut required: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let mut unmapped: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    for import in &pe.imports {
        let dll = import.dll.to_ascii_lowercase();
        if OS_DLL_ALLOWLIST.contains(&dll.as_str())
            || dll.starts_with("api-ms-win-")
            || dll.starts_with("ext-ms-")
        {
            continue;
        }
        match WINGET_DEP_MAP.iter().find(|(name, _)| *name == dll) {
            Some((_, pkg_id)) => {
                required.insert(pkg_id);
            }
            None => {
                unmapped.insert(dll);
            }
        }
    }

    if !unmapped.is_empty() {
        return Err(format!(
            "rigstats.exe imports DLL(s) not recognized by check_winget_dependencies: {}\n\
             Classify each one in xtask/src/main.rs: add it to OS_DLL_ALLOWLIST if it ships \
             with Windows, or to WINGET_DEP_MAP with the winget PackageIdentifier that provides it.",
            unmapped.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }

    let deps_path = root.join("winget/dependencies.txt");
    let declared_raw = std::fs::read_to_string(&deps_path)
        .map_err(|e| format!("failed to read {}: {e}", deps_path.display()))?;
    let declared: std::collections::BTreeSet<&str> = declared_raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();

    let missing: Vec<_> = required.difference(&declared).collect();
    let stale: Vec<_> = declared.difference(&required).collect();

    if !missing.is_empty() || !stale.is_empty() {
        let mut msg = String::from("winget/dependencies.txt is out of sync with rigstats.exe:\n");
        for pkg in &missing {
            msg.push_str(&format!(
                "  + {pkg} is required (imported DLL not covered by any declared dependency) — add it to winget/dependencies.txt and to the winget-pkgs installer manifest\n"
            ));
        }
        for pkg in &stale {
            msg.push_str(&format!(
                "  - {pkg} is declared but no longer needed (no matching DLL import) — remove it from winget/dependencies.txt and from the winget-pkgs installer manifest\n"
            ));
        }
        return Err(msg);
    }

    println!("winget dependencies match rigstats.exe imports: {declared:?}");
    Ok(())
}

/// Confirms `website/pad.xml` is well-formed and its `Program_Version` /
/// `Primary_Download_URL` agree with the app version in `src-egui/Cargo.toml`,
/// and that the three `File_Size_*` fields agree with each other.
/// Guards against the release-please/CHANGELOG sync steps silently drifting.
fn check_pad_xml() -> Result<(), String> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;

    let root = project_root();
    let pad_path = root.join("website/pad.xml");
    let pad_xml = std::fs::read_to_string(&pad_path)
        .map_err(|e| format!("failed to read {}: {e}", pad_path.display()))?;

    let mut reader = Reader::from_str(&pad_xml);
    reader.config_mut().trim_text(true);

    let mut tag_stack: Vec<String> = Vec::new();
    let mut program_version = None;
    let mut download_url = None;
    let mut size_bytes = None;
    let mut size_k = None;
    let mut size_mb = None;

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => {
                tag_stack.push(e.name().as_ref().to_owned());
            }
            Ok(Event::End(_)) => {
                tag_stack.pop();
            }
            Ok(Event::Text(t)) => {
                let text = t.xml10_content().into_owned();
                match tag_stack.last().map(String::as_str) {
                    Some("Program_Version") => program_version = Some(text),
                    Some("Primary_Download_URL") => download_url = Some(text),
                    Some("File_Size_Bytes") => size_bytes = Some(text),
                    Some("File_Size_K") => size_k = Some(text),
                    Some("File_Size_MB") => size_mb = Some(text),
                    _ => {}
                }
            }
            Ok(_) => {}
            Err(e) => {
                return Err(format!(
                    "{} is not well-formed XML: {e}",
                    pad_path.display()
                ));
            }
        }
    }

    let program_version = program_version
        .ok_or_else(|| format!("{} has no Program_Version element", pad_path.display()))?;
    let download_url = download_url
        .ok_or_else(|| format!("{} has no Primary_Download_URL element", pad_path.display()))?;

    // The published sizes come from the release (tools/pad-file-size.ps1);
    // this only catches a committed file with a broken or half-edited size.
    let number = |value: Option<String>, tag: &str| {
        value
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|&n| n > 0)
            .ok_or_else(|| format!("{}: {tag} is not a positive number", pad_path.display()))
    };
    let bytes = number(size_bytes, "File_Size_Bytes")?;
    let k = number(size_k, "File_Size_K")?;
    let mb = number(size_mb, "File_Size_MB")?;
    let rounded = |unit: u64| (bytes + unit / 2) / unit;
    if k != rounded(1024) || mb != rounded(1024 * 1024) {
        return Err(format!(
            "website/pad.xml File_Size_K ({k}) and File_Size_MB ({mb}) should be {} and {} \
             for File_Size_Bytes {bytes}",
            rounded(1024),
            rounded(1024 * 1024)
        ));
    }

    let cargo_toml_path = root.join("src-egui/Cargo.toml");
    let cargo_toml = std::fs::read_to_string(&cargo_toml_path)
        .map_err(|e| format!("failed to read {}: {e}", cargo_toml_path.display()))?;
    let app_version = cargo_toml
        .lines()
        .find(|line| line.trim_start().starts_with("version ="))
        .and_then(|line| line.split('"').nth(1))
        .ok_or_else(|| {
            format!(
                "no `version = \"...\"` line found in {}",
                cargo_toml_path.display()
            )
        })?;

    if program_version != app_version {
        return Err(format!(
            "website/pad.xml Program_Version ({program_version}) does not match \
             src-egui/Cargo.toml version ({app_version})"
        ));
    }

    let expected_url = format!(
        "https://github.com/dvalfrid/rigstats/releases/download/v{app_version}/RIGStats_{app_version}_x64-setup.exe"
    );
    if download_url != expected_url {
        return Err(format!(
            "website/pad.xml Primary_Download_URL ({download_url}) does not match expected ({expected_url})"
        ));
    }

    Ok(())
}

/// The workspace `Cargo.lock` must carry the same `rigstats-egui` version as
/// `src-egui/Cargo.toml`. `release-please` (`release-type: simple`) bumps the
/// manifest but not the lockfile, so a stale value can slip onto `main` and
/// re-dirty every contributor's working tree on the next `cargo` run. The
/// release workflow now syncs it into the release PR; this is the backstop.
fn check_cargo_lock_version() -> Result<(), String> {
    let root = project_root();

    let cargo_toml_path = root.join("src-egui/Cargo.toml");
    let cargo_toml = std::fs::read_to_string(&cargo_toml_path)
        .map_err(|e| format!("failed to read {}: {e}", cargo_toml_path.display()))?;
    let app_version = cargo_toml
        .lines()
        .find(|line| line.trim_start().starts_with("version ="))
        .and_then(|line| line.split('"').nth(1))
        .ok_or_else(|| {
            format!(
                "no `version = \"...\"` line found in {}",
                cargo_toml_path.display()
            )
        })?;

    let lock_path = root.join("Cargo.lock");
    let lock = std::fs::read_to_string(&lock_path)
        .map_err(|e| format!("failed to read {}: {e}", lock_path.display()))?;
    // In every `[[package]]` block Cargo writes `version` on the line right
    // after `name`, so take the first `version` line following our package name.
    let lock_version = lock
        .lines()
        .skip_while(|line| line.trim() != r#"name = "rigstats-egui""#)
        .nth(1)
        .and_then(|line| line.split('"').nth(1))
        .ok_or_else(|| {
            format!(
                "no `rigstats-egui` package entry found in {}",
                lock_path.display()
            )
        })?;

    if lock_version != app_version {
        return Err(format!(
            "Cargo.lock rigstats-egui version ({lock_version}) does not match \
             src-egui/Cargo.toml version ({app_version}) — run `cargo build` and commit Cargo.lock"
        ));
    }

    Ok(())
}
