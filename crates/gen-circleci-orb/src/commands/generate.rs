use anyhow::Result;
use clap::ValueEnum;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::{help_parser, orb_config, orb_generator, output_writer};

// The image and layout recommendations live in `orb_config` because they are
// what an omitted key resolves to, so a saved config and an unconfigured run
// cannot disagree about them. Re-exported here, where the resolvers read them.
pub use crate::orb_config::{
    DEFAULT_BASE_IMAGE, DEFAULT_BUILDER_IMAGE, DEFAULT_INSTALL_METHOD, DEFAULT_ORB_DIR,
    MCP_DEFAULT_BASE_IMAGE,
};

/// circleci-cli version baked into the generated image when the wrapped binary
/// needs the CLI but no version is configured. A version *floor*, not a gate:
/// binaries that use the CLI still get it at this version even if
/// `[orb].circleci_cli_version` is removed, so the install can't be accidentally
/// dropped. Renovate keeps the pinned override current; this is the fallback.
pub const DEFAULT_CIRCLECI_CLI_VERSION: &str = "1.0.49221";

/// Subcommand names whose generated orb artifacts shell out to the `circleci`
/// CLI, so a binary exposing any of them needs the CLI bundled in its image.
/// Extend this list as new subcommands start invoking `circleci`.
const CIRCLECI_CLI_SUBCOMMANDS: &[&str] = &["ensure-orb-registered"];

/// Apt packages the executor image needs to support `build_mcp_server`:
/// `libssl-dev`/`pkg-config` for the cargo compile, `gnupg` for the
/// `gen-orb-mcp save --sign` signed commit-back. Injected automatically when
/// the MCP feature is enabled. (No `openssh-client`: git uses HTTPS via
/// `set_https_remote`.)
pub const MCP_APT_PACKAGES: &[&str] = &["gnupg", "libssl-dev", "pkg-config"];

/// Apt packages the executor image needs for auto-record's commit-back push:
/// `gnupg` to GPG-sign the regenerated-orb commit, and `openssh-client` so the
/// push job's `add_ssh_keys` write key can be loaded and the read-only checkout
/// key trimmed from the agent. Injected when `[record].enabled`.
pub const RECORD_APT_PACKAGES: &[&str] = &["gnupg", "openssh-client"];

/// Commit message for the auto-record regenerate-orb commit.
///
/// It must NOT carry a ci-skip marker. push-orb runs only on PR branches, so
/// this commit has to trigger a validation pipeline on the new HEAD — otherwise
/// the PR's required status checks never report for that SHA and the GitHub
/// merge is left waiting on checks that never run.
const RECORD_COMMIT_MESSAGE: &str = "chore: regenerate orb";

/// Whether the MCP feature is enabled in `[ci].mcp`.
pub(crate) fn mcp_enabled(config: &crate::orb_config::OrbConfig) -> bool {
    config.ci.as_ref().and_then(|c| c.mcp).unwrap_or(false)
}

/// Whether auto-record is enabled in `[record].enabled`.
pub(crate) fn record_enabled(config: &crate::orb_config::OrbConfig) -> bool {
    config.record.as_ref().map(|r| r.enabled).unwrap_or(false)
}

#[derive(Debug, Clone, ValueEnum)]
pub enum InstallMethod {
    Binstall,
    Apt,
    /// Binary is pre-built and present in the Docker build context as `./{binary}`.
    /// Generates a single-stage Dockerfile with `COPY {binary}` — no crates.io download.
    /// Use when the release pipeline builds the binary before `docker build`.
    Local,
}

/// Generate orb source files from a CLI binary's --help output.
#[derive(Debug, clap::Args)]
pub struct Generate {
    /// Name of the binary to introspect (must be on PATH).
    ///
    /// Falls back to `binary` in the `[orb]` section of gen-circleci-orb.toml.
    #[arg(long, help_heading = "Source")]
    pub binary: Option<String>,

    /// Path to gen-circleci-orb.toml config file.
    ///
    /// Defaults to `<output>/gen-circleci-orb.toml` when not specified.
    #[arg(long, help_heading = "Source")]
    pub config: Option<PathBuf>,

    /// Project root directory (orb source is written to `<output>/<orb-dir>/`).
    #[arg(long, default_value = ".", help_heading = "Output")]
    pub output: PathBuf,

    /// Subdirectory within --output where orb source is written.
    ///
    /// Falls back to `orb_dir` in the `[orb]` section of gen-circleci-orb.toml, then "orb".
    #[arg(long, help_heading = "Output")]
    pub orb_dir: Option<String>,

    /// CircleCI orb namespace(s) to publish the orb under (repeatable).
    ///
    /// Falls back to `namespaces` in the `[orb]` section of gen-circleci-orb.toml.
    #[arg(long = "orb-namespace", help_heading = "Output")]
    pub namespaces: Vec<String>,

    /// Home URL for the orb registry display section.
    ///
    /// Falls back to `home_url` in the `[orb]` section of gen-circleci-orb.toml.
    #[arg(long, help_heading = "Output")]
    pub home_url: Option<String>,

    /// Source URL for the orb registry display section.
    ///
    /// Falls back to `source_url` in the `[orb]` section of gen-circleci-orb.toml.
    #[arg(long, help_heading = "Output")]
    pub source_url: Option<String>,

    /// How the binary is installed in the generated Docker image.
    ///
    /// Falls back to `install_method` in the `[orb]` section of gen-circleci-orb.toml, then "binstall".
    #[arg(long, value_enum, help_heading = "Docker image")]
    pub install_method: Option<InstallMethod>,

    /// Base Docker image for the generated executor.
    ///
    /// Falls back to `base_image` in the `[orb]` section of gen-circleci-orb.toml, then "debian:13-slim".
    #[arg(long, help_heading = "Docker image")]
    pub base_image: Option<String>,

    /// Builder-stage image override. Deliberately not a CLI flag: it is a
    /// pinned-digest concern that belongs in gen-circleci-orb.toml, and adding
    /// a flag would put it in this subcommand's generated orb job. `init` sets
    /// it directly, because it generates before it writes the config.
    #[arg(skip)]
    pub builder_image: Option<String>,

    /// circleci-cli version to install in the generated Docker image executor
    /// (overrides `[orb].circleci_cli_version` and the built-in default).
    ///
    /// This controls the *version*, not *whether* the CLI is installed: the
    /// generator adds the cli-installer stage automatically whenever the wrapped
    /// binary exposes a circleci-using subcommand (e.g. `ensure-orb-registered`),
    /// at `DEFAULT_CIRCLECI_CLI_VERSION` when unset. Set this (or the config key)
    /// to pin a version, or to opt a binary in when auto-detection doesn't apply.
    #[arg(long, help_heading = "Docker image")]
    pub circleci_cli_version: Option<String>,

    /// Extra apt package(s) to install in the final Docker image stage (repeatable).
    ///
    /// Combined with the baseline packages (ca-certificates, git) and sorted
    /// alphanumerically. Pass the flag once per package to add more than one.
    #[arg(long = "apt-packages", help_heading = "Docker image")]
    pub apt_packages: Vec<String>,

    /// Extra cargo tool(s) to install into the executor image (repeatable).
    ///
    /// Each is a crate name installed via cargo-binstall in the builder stage,
    /// with its binary copied into the runtime, or "crate:binary" when the
    /// installed binary name differs from the crate name. Binstall install
    /// method only. Pass the flag once per tool to add more than one.
    #[arg(long = "cargo-tool", help_heading = "Docker image")]
    pub cargo_tools: Vec<String>,

    /// Subcommand name(s) whose generated jobs should include a set_https_remote step (repeatable).
    ///
    /// Use for subcommands that push to git, e.g. --git-push-subcommand save.
    #[arg(long = "git-push-subcommand", help_heading = "Behavior")]
    pub git_push_subcommands: Vec<String>,

    /// Show planned output without writing any files.
    #[arg(long, help_heading = "Behavior")]
    pub dry_run: bool,

    /// Suppress auto-record for this run, even when `[record].enabled = true` in gen-circleci-orb.toml.
    ///
    /// Auto-record commits the regenerated orb source back
    /// to the current branch (GPG-signed) and pushes it, so the published orb
    /// always reflects the CLI. Whether to record, and the names of the env vars
    /// holding the signing material, are config-driven (the `[record]` section).
    /// Use this flag for local, test, and dry runs where no signing material is
    /// available.
    #[arg(long, help_heading = "Behavior")]
    pub no_record: bool,

    /// Verify mode: regenerate the orb and compare it to the committed files, writing nothing and never recording.
    ///
    /// Exits non-zero if any file would be
    /// created, updated, or removed — i.e. the committed orb is out of sync with
    /// the CLI. Use this to gate packing/publishing so a drifted or hand-edited
    /// orb is never published.
    #[arg(long, conflicts_with = "dry_run", help_heading = "Behavior")]
    pub check: bool,

    /// Deprecated: allow auto-record to push to `main`.
    ///
    /// CI no longer commits to `main` (the post-merge chain is check-only,
    /// gen-circleci-orb#462); regenerated orb source reaches `main` through a
    /// reviewed PR. Still honoured, with a warning, until it is removed.
    #[arg(long, help_heading = "Behavior")]
    pub allow_main_record: bool,
}

/// Convert any git remote URL to a plain HTTPS URL, stripping the `.git` suffix.
///
/// Handles:
/// - `git@github.com:org/repo.git` → `https://github.com/org/repo`
/// - `https://github.com/org/repo.git` → `https://github.com/org/repo`
/// - `https://github.com/org/repo` → unchanged
pub(crate) fn normalize_git_remote_url(url: &str) -> String {
    let url = if let Some(rest) = url.strip_prefix("git@") {
        // git@host:org/repo.git → https://host/org/repo
        let normalized = rest.replacen(':', "/", 1);
        format!("https://{normalized}")
    } else {
        url.to_string()
    };
    url.strip_suffix(".git").unwrap_or(&url).to_string()
}

/// Attempt to detect the repository source URL from the git remote named `origin`.
/// Returns `None` if git is unavailable or no `origin` remote is configured.
pub(crate) fn detect_source_url() -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let raw = String::from_utf8(output.stdout).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(normalize_git_remote_url(trimmed))
}

/// Guard: refuse to write into a directory that exists but looks like unrelated source code.
///
/// A directory is considered safe if it is absent, empty, or already contains `src/@orb.yml`.
pub(crate) fn check_orb_dir(orb_root: &Path) -> Result<()> {
    if !orb_root.exists() {
        return Ok(());
    }
    if orb_root.join("src/@orb.yml").exists() {
        return Ok(());
    }
    let has_content = std::fs::read_dir(orb_root)?.next().is_some();
    if has_content {
        anyhow::bail!(
            "Directory '{}' already exists but does not appear to contain a CircleCI orb \
             (no src/@orb.yml found). Refusing to write into it to avoid mixing orb source \
             with unrelated code. Use --orb-dir to specify a different subdirectory.",
            orb_root.display()
        );
    }
    Ok(())
}

/// Resolve the binary name: CLI flag takes precedence, then `[orb].binary` in config.
/// Returns an error with a helpful message when neither is provided.
pub(crate) fn resolve_binary(
    cli: Option<&str>,
    config: &crate::orb_config::OrbConfig,
) -> Result<String> {
    // A blank value is missing, from either source — `[orb] binary = ""` must
    // not resolve to an empty binary name.
    orb_config::non_empty(cli.map(str::to_string))
        .or_else(|| orb_config::non_empty(config.orb.as_ref().and_then(|o| o.binary.clone())))
        .ok_or_else(|| {
            anyhow::anyhow!(
                "binary name is required — pass --binary <NAME> or add `binary = \"<name>\"` \
                 to the [orb] section of gen-circleci-orb.toml"
            )
        })
}

/// Cargo profiles searched for a locally built copy of the binary.
const WORKSPACE_PROFILES: &[&str] = &["debug", "release"];

/// A locally built copy of `name` under `root/target/`, newest first, if any.
///
/// Returns `None` when nothing is built — which is the CI case. There is no
/// `target/` directory there: the binary is attached from the workspace onto
/// `PATH`, so the freshly built copy is already what resolution finds.
pub(crate) fn workspace_binary(root: &Path, name: &str) -> Option<PathBuf> {
    WORKSPACE_PROFILES
        .iter()
        .map(|profile| root.join("target").join(profile).join(name))
        .filter(|path| path.is_file())
        .filter_map(|path| Some((std::fs::metadata(&path).ok()?.modified().ok()?, path)))
        // Newest wins: a developer who has just built one profile means that one.
        // On a tie the later profile in `WORKSPACE_PROFILES` is taken, which is
        // arbitrary but deterministic — the two are equally current.
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path)
}

/// The executable to introspect for `binary`.
///
/// `generate` reads the CLI surface out of the binary's `--help`, so running the
/// copy on `PATH` — the last *released* build — answers a question nobody asked:
/// whether the committed orb matches the last release, rather than the branch in
/// hand. It is wrong in both directions, passing on a stale orb and failing on a
/// correct one (#254).
///
/// Every repo that generates its orb from its own binary hits this, not just this
/// one: `gen-orb-mcp` records `binary = "gen-orb-mcp"` and does the same. So the
/// rule keys on a local build existing, not on any particular crate name.
///
/// A value that already names a path is an explicit instruction and is returned
/// verbatim.
pub(crate) fn introspection_target(root: &Path, binary: &str) -> String {
    // This tool targets x86_64-unknown-linux-gnu only, so `/` is the separator.
    if binary.contains('/') {
        return binary.to_string();
    }
    workspace_binary(root, binary)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| binary.to_string())
}

/// Resolve namespaces: CLI flags take precedence, then `[orb].namespaces` in config.
/// Returns an error with a helpful message when neither is provided.
pub(crate) fn resolve_namespaces(
    cli: &[String],
    config: &crate::orb_config::OrbConfig,
) -> Result<Vec<String>> {
    if !cli.is_empty() {
        return Ok(cli.to_vec());
    }
    config
        .orb
        .as_ref()
        .and_then(|o| o.namespaces.clone())
        .filter(|ns| !ns.is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "at least one namespace is required — pass --orb-namespace <NS> or add \
                 `namespaces = [\"<ns>\"]` to the [orb] section of gen-circleci-orb.toml"
            )
        })
}

/// Build the help-parser settings the config controls.
pub(crate) fn parse_options(
    config: &crate::orb_config::OrbConfig,
) -> crate::help_parser::ParseOptions {
    // `[subcommand.<name>.short_param]` is keyed by the short flag; a key that
    // is not a single character cannot match any flag, so it is dropped here
    // rather than silently shadowing a derived name.
    let short_param_names = config
        .subcommand
        .as_ref()
        .map(|subs| {
            subs.iter()
                .filter_map(|(name, sc)| {
                    let names: HashMap<char, String> = sc
                        .short_param
                        .as_ref()?
                        .iter()
                        .filter_map(|(flag, param)| {
                            let mut chars = flag.chars();
                            let c = chars.next()?;
                            chars.next().is_none().then(|| (c, param.clone()))
                        })
                        .collect();
                    (!names.is_empty()).then(|| (name.clone(), names))
                })
                .collect()
        })
        .unwrap_or_default();

    crate::help_parser::ParseOptions {
        allow_unparsed_help: config
            .orb
            .as_ref()
            .and_then(|o| o.allow_unparsed_help)
            .unwrap_or(false),
        short_param_names,
    }
}

/// Resolve orb_dir: CLI value takes precedence, then `[orb].orb_dir` in config,
/// which carries [`DEFAULT_ORB_DIR`] when the key is absent.
pub(crate) fn resolve_orb_dir(cli: Option<&str>, config: &crate::orb_config::OrbConfig) -> String {
    cli.filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| orb_config::non_empty(config.orb.as_ref().map(|o| o.orb_dir.clone())))
        .unwrap_or_else(|| DEFAULT_ORB_DIR.to_string())
}

/// CLI flag takes precedence; falls back to `[orb] git_push_subcommands` in the config.
pub(crate) fn resolve_git_push_subcommands(
    cli: &[String],
    config: &crate::orb_config::OrbConfig,
) -> Vec<String> {
    if !cli.is_empty() {
        return cli.to_vec();
    }
    config
        .orb
        .as_ref()
        .and_then(|o| o.git_push_subcommands.clone())
        .unwrap_or_default()
}

/// CLI flag takes precedence; falls back to `[orb].install_method` in config,
/// which carries [`DEFAULT_INSTALL_METHOD`] when the key is absent.
///
/// An unrecognised value is reported rather than silently accepted: it is a
/// stated choice the generator cannot honour, and quietly building a `binstall`
/// image for a config that asked for `local` is a long way from the typo that
/// caused it.
pub(crate) fn resolve_install_method(
    cli: Option<&InstallMethod>,
    config: &crate::orb_config::OrbConfig,
) -> InstallMethod {
    if let Some(m) = cli {
        return m.clone();
    }
    let configured = config
        .orb
        .as_ref()
        .map(|o| o.install_method.trim())
        .filter(|s| !s.is_empty());
    match configured {
        None => InstallMethod::Binstall,
        Some(name) => install_method_from_str(name).unwrap_or_else(|| {
            tracing::warn!(
                "[orb] install_method = \"{name}\" is not one of binstall, apt, local — \
                 using {DEFAULT_INSTALL_METHOD}"
            );
            InstallMethod::Binstall
        }),
    }
}

/// Parse a recorded `install_method` name. `None` for anything unrecognised —
/// the caller decides whether that is a warning or an error.
pub(crate) fn install_method_from_str(name: &str) -> Option<InstallMethod> {
    match name.trim() {
        "apt" => Some(InstallMethod::Apt),
        "binstall" => Some(InstallMethod::Binstall),
        "local" => Some(InstallMethod::Local),
        _ => None,
    }
}

/// CLI flag takes precedence, then `[orb].base_image`, which carries
/// [`DEFAULT_BASE_IMAGE`] when the key is absent.
///
/// MCP needs a Rust runtime (cargo) for the `--format binary` compile, so a
/// value that is still the plain default is corrected to
/// [`MCP_DEFAULT_BASE_IMAGE`] when MCP is on. That correction is what keeps the
/// materialised default safe: the key is now always present, so "unset, pick
/// per MCP" can no longer fire, and a config recorded before MCP was turned on
/// would otherwise build an executor with no cargo — a `build_mcp_server` that
/// fails in CI rather than at generation.
///
/// The correction applies to the *config-derived* value only. A `--base-image`
/// on the command line is an explicit instruction for this run and is honoured
/// even when it names the plain default: a consumer supplying cargo themselves
/// through `[orb] apt_packages` must be able to say so, and silently
/// substituting a different image would make the flag a lie.
pub(crate) fn resolve_base_image(
    cli: Option<&str>,
    config: &crate::orb_config::OrbConfig,
) -> String {
    if let Some(explicit) = cli.filter(|s| !s.is_empty()) {
        return explicit.to_string();
    }
    let recorded = orb_config::non_empty(config.orb.as_ref().map(|o| o.base_image.clone()))
        .unwrap_or_else(|| DEFAULT_BASE_IMAGE.to_string());
    if mcp_enabled(config) && recorded == DEFAULT_BASE_IMAGE {
        return MCP_DEFAULT_BASE_IMAGE.to_string();
    }
    recorded
}

/// The Rust `builder` stage image: the caller's override, then
/// `[orb].builder_image`, which carries [`DEFAULT_BUILDER_IMAGE`] when the key
/// is absent.
///
/// There is no `--builder-image` flag on `generate` — this is a pinned-digest
/// concern kept in gen-circleci-orb.toml, not something overridden per run. The
/// override exists for `init`, which generates *before* it writes the config
/// and would otherwise emit a Dockerfile contradicting the value it is about to
/// record.
pub(crate) fn resolve_builder_image(
    override_value: Option<&str>,
    config: &crate::orb_config::OrbConfig,
) -> String {
    override_value
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| orb_config::non_empty(config.orb.as_ref().map(|o| o.builder_image.clone())))
        .unwrap_or_else(|| DEFAULT_BUILDER_IMAGE.to_string())
}

/// The crate to `cargo install` when `[orb].package` names one other than the
/// binary's own. `None` means the crate is named after the binary, which is
/// also what a `package` equal to the binary collapses to, so a redundant
/// setting leaves the Dockerfile unchanged.
///
/// The name lands in a shell `RUN` line and an index URL, so it is held to
/// crates.io's character set. Only the `binstall` method has a builder stage
/// that installs a crate, so any other method rejects a distinct package
/// rather than ignoring it.
pub(crate) fn validate_package(
    config: &crate::orb_config::OrbConfig,
    binary: &str,
    method: &InstallMethod,
) -> Result<Option<String>> {
    let Some(package) = orb_config::non_empty(config.orb.as_ref().and_then(|o| o.package.clone()))
    else {
        return Ok(None);
    };
    let valid = package
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && package.starts_with(|c: char| c.is_ascii_alphanumeric());
    if !valid {
        anyhow::bail!(
            "invalid [orb] package {package:?}: a crate name starts with a letter or digit and \
             contains only letters, digits, `-` and `_`"
        );
    }
    if package == binary {
        return Ok(None);
    }
    if !matches!(method, InstallMethod::Binstall) {
        anyhow::bail!(
            "[orb] package is only supported with the `binstall` install method (got {method:?})"
        );
    }
    Ok(Some(package))
}

/// True when the wrapped binary exposes any subcommand that shells out to the
/// `circleci` CLI (searched recursively through the whole command tree, so it
/// works for nested subcommands too). Intrinsic — driven by the binary's own
/// `--help`, not by config — so a regen or an edit can never drop it.
pub(crate) fn binary_uses_circleci_cli(cli_def: &help_parser::types::CliDefinition) -> bool {
    fn any_match(subs: &[help_parser::types::SubCommand]) -> bool {
        subs.iter().any(|s| {
            CIRCLECI_CLI_SUBCOMMANDS.contains(&s.name.as_str()) || any_match(&s.subcommands)
        })
    }
    any_match(&cli_def.subcommands)
}

/// Resolve the circleci-cli version to install — and hence *whether* to install
/// it (`Some` = install at this version; `None` = do not install):
///   1. explicit `--circleci-cli-version`, else `[orb].circleci_cli_version`
///      (either is an opt-in *and* a version override);
///   2. otherwise, if the binary intrinsically needs the CLI, the baked-in
///      `DEFAULT_CIRCLECI_CLI_VERSION`;
///   3. otherwise `None`.
///
/// Presence is therefore never gated *solely* on a deletable config value: a
/// binary that needs `circleci` still gets it (at the default) even when the
/// version key is removed — the exact fragility that once let a hand-added
/// `--circleci-cli-version` flag vanish on regen and break orb registration.
pub(crate) fn resolve_circleci_cli_version(
    cli: Option<&str>,
    config: &crate::orb_config::OrbConfig,
    cli_def: &help_parser::types::CliDefinition,
) -> Option<String> {
    let configured = cli
        .map(str::to_string)
        .or_else(|| {
            config
                .orb
                .as_ref()
                .and_then(|o| o.circleci_cli_version.clone())
        })
        .filter(|s| !s.is_empty());
    if configured.is_some() {
        return configured;
    }
    if binary_uses_circleci_cli(cli_def) {
        return Some(DEFAULT_CIRCLECI_CLI_VERSION.to_string());
    }
    None
}

/// CLI flags take precedence over `[orb].apt_packages`. When the MCP feature is
/// enabled, the build dependencies it requires (`MCP_APT_PACKAGES`) are unioned
/// in regardless, since `build_mcp_server` cannot run without them.
pub(crate) fn resolve_apt_packages(
    cli: &[String],
    config: &crate::orb_config::OrbConfig,
) -> Vec<String> {
    let mut pkgs = if !cli.is_empty() {
        cli.to_vec()
    } else {
        config
            .orb
            .as_ref()
            .and_then(|o| o.apt_packages.clone())
            .unwrap_or_default()
    };
    if mcp_enabled(config) {
        for pkg in MCP_APT_PACKAGES {
            if !pkgs.iter().any(|p| p == pkg) {
                pkgs.push((*pkg).to_string());
            }
        }
    }
    // Auto-record's push job signs (gnupg) and pushes over SSH with a write key
    // (openssh-client for add_ssh_keys + the read-only-key trim), so the executor
    // image must carry these whenever recording is enabled.
    if record_enabled(config) {
        for pkg in RECORD_APT_PACKAGES {
            if !pkgs.iter().any(|p| p == pkg) {
                pkgs.push((*pkg).to_string());
            }
        }
    }
    pkgs
}

/// Resolve the crates.io propagation window from `[orb]`.
///
/// There is no CLI flag: this is a property of the project's release, not of a
/// single run. The config always carries a value — `[orb]` defaults supply one
/// when the file omits the key — so this only has to keep that value sane:
/// floored at 1, each wait capped at [`MAX_CRATE_WAIT_INTERVAL_SECONDS`], and
/// the total capped at [`MAX_CRATE_WAIT_WINDOW_SECONDS`], since a window long
/// enough to outlast the CI job timeout is a hang rather than a window (#236).
/// The waits double from `crate_wait_seconds` up to `crate_wait_max_seconds`
/// (#526).
pub(crate) fn resolve_crate_wait(
    config: &crate::orb_config::OrbConfig,
) -> orb_generator::render::CrateWait {
    use crate::orb_config::{MAX_CRATE_WAIT_INTERVAL_SECONDS, MAX_CRATE_WAIT_WINDOW_SECONDS};
    use orb_generator::render::CrateWait;
    let section = config.orb.clone().unwrap_or_default();

    let seconds = section
        .crate_wait_seconds
        .clamp(1, MAX_CRATE_WAIT_INTERVAL_SECONDS);
    let max_seconds = section
        .crate_wait_max_seconds
        .clamp(seconds, MAX_CRATE_WAIT_INTERVAL_SECONDS);
    if section.crate_wait_seconds > MAX_CRATE_WAIT_INTERVAL_SECONDS
        || section.crate_wait_max_seconds > MAX_CRATE_WAIT_INTERVAL_SECONDS
    {
        tracing::warn!(
            "[orb] crate_wait_seconds / crate_wait_max_seconds exceed the \
             {MAX_CRATE_WAIT_INTERVAL_SECONDS}s maximum for one wait; capped"
        );
    }

    // Keep the whole window under the ceiling: take the most attempts that fit.
    // Each wait is at least a second, so this loop is bounded by the ceiling.
    let wanted = section.crate_wait_attempts.max(1);
    let ceiling = u64::from(MAX_CRATE_WAIT_WINDOW_SECONDS);
    let (mut attempts, mut wait, mut window) = (1, u64::from(seconds), 0);
    while attempts < wanted && window + wait <= ceiling {
        window += wait;
        wait = (wait * 2).min(u64::from(max_seconds));
        attempts += 1;
    }
    if attempts < wanted {
        tracing::warn!(
            "[orb] crate_wait_attempts = {wanted} would wait longer than the \
             {MAX_CRATE_WAIT_WINDOW_SECONDS}s limit (a window that long is a hang); \
             using {attempts}. Raise crate_wait_max_seconds for fewer, slower tries, \
             or lower crate_wait_attempts"
        );
    }
    CrateWait {
        attempts,
        seconds,
        max_seconds,
    }
}

/// CLI flags take precedence over `[orb].cargo_tools`. Unlike apt packages,
/// cargo tools carry no MCP/record baseline — the list is exactly what the
/// consumer asked for.
pub(crate) fn resolve_cargo_tools(
    cli: &[String],
    config: &crate::orb_config::OrbConfig,
) -> Vec<String> {
    if !cli.is_empty() {
        cli.to_vec()
    } else {
        config
            .orb
            .as_ref()
            .and_then(|o| o.cargo_tools.clone())
            .unwrap_or_default()
    }
}

/// `[orb].rustup_components` — config only, no CLI flag: it is an advanced
/// image knob, set once alongside `base_image`.
pub(crate) fn resolve_rustup_components(config: &crate::orb_config::OrbConfig) -> Vec<String> {
    config
        .orb
        .as_ref()
        .and_then(|o| o.rustup_components.clone())
        .unwrap_or_default()
}

/// The apt method installs everything from one package stage with no runtime
/// stage to add components in, so reject the combination loudly rather than
/// silently dropping them from the executor.
pub(crate) fn ensure_rustup_components_supported(
    method: &InstallMethod,
    components: &[String],
) -> Result<()> {
    if !components.is_empty() && matches!(method, InstallMethod::Apt) {
        anyhow::bail!(
            "rustup_components is not supported with the `apt` install method \
             (it needs the binstall or local runtime stage)"
        );
    }
    Ok(())
}

/// The generator's default runtime image (`debian:13-slim`) carries no
/// `rustup`, so `RUN rustup component add` could only fail at container-build
/// time. Catch that known case at generate time instead. (The MCP default is a
/// `rust:` image and does have rustup.) A custom `base_image` is trusted: it
/// may well provide rustup.
pub(crate) fn ensure_rustup_base_image(base_image: &str, components: &[String]) -> Result<()> {
    if !components.is_empty() && base_image == DEFAULT_BASE_IMAGE {
        anyhow::bail!(
            "rustup_components needs a runtime base_image that provides rustup, but base_image \
             is the generator default {base_image:?}, which has none; set `[orb] base_image` \
             to a Rust image (e.g. a `rust:` tag)"
        );
    }
    Ok(())
}

/// Validates component names (they are spliced into a Dockerfile `RUN` line)
/// and returns them sorted and de-duplicated. Rustup component names are
/// lowercase alphanumerics with `-`, optionally ending in a `-<target-triple>`
/// suffix; the check here is a conservative superset that must start
/// alphanumeric.
pub(crate) fn validate_rustup_components(entries: &[String]) -> Result<Vec<String>> {
    let mut errors = Vec::new();
    for entry in entries {
        // Must start alphanumeric so an entry can never read as a rustup option
        // (`-h`, `--toolchain=nightly`) once spliced into the command line.
        let ok = entry.starts_with(|c: char| c.is_ascii_alphanumeric())
            && entry
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if !ok {
            errors.push(format!(
                "rustup_components entry {entry:?} must be a non-empty rustup component name \
                 (letters, digits, '-', '_' and '.' only)"
            ));
        }
    }
    if !errors.is_empty() {
        anyhow::bail!("invalid rustup_components:\n{}", errors.join("\n"));
    }
    let mut out = entries.to_vec();
    out.sort();
    out.dedup();
    Ok(out)
}

/// cargo_tools relies on the Binstall Dockerfile's Rust builder stage (which has
/// cargo) to fetch and stage the extra tool binaries. The apt/local methods have
/// no such stage, so reject the combination loudly rather than silently dropping
/// the tools from the executor.
pub(crate) fn ensure_cargo_tools_supported(
    method: &InstallMethod,
    cargo_tools: &[String],
) -> Result<()> {
    if !cargo_tools.is_empty() && !matches!(method, InstallMethod::Binstall) {
        anyhow::bail!(
            "cargo_tools is only supported with the `binstall` install method (got {method:?})"
        );
    }
    Ok(())
}

/// Parses and validates every `cargo_tools` entry into
/// `(crate, binary, version)` triples. Binary names must be unique, including
/// the orb's own binary and the reserved `circleci` CLI name
/// (`render_runtime_stage` always writes there when the CLI-installer stage
/// is enabled). Crate names must be unique too — one crate produces one
/// binary regardless of alias or version pin. Checks every entry before
/// returning, so multiple bad entries are reported together rather than one
/// at a time.
pub(crate) fn validate_cargo_tool_entries(
    cargo_tools: &[String],
    own_binary: &str,
) -> Result<Vec<(String, String, Option<String>)>> {
    let cli_binary = orb_generator::render::CIRCLECI_CLI_BINARY;
    let mut seen_binaries: HashSet<&str> = HashSet::new();
    seen_binaries.insert(own_binary);
    seen_binaries.insert(cli_binary);
    let mut seen_crates: HashSet<&str> = HashSet::new();
    let mut parsed = Vec::with_capacity(cargo_tools.len());
    let mut errors = Vec::new();

    for entry in cargo_tools {
        let (krate, binary, version) = match orb_generator::render::split_cargo_tool_entry(entry) {
            Ok(triple) => triple,
            Err(e) => {
                errors.push(e.to_string());
                continue;
            }
        };
        if !seen_binaries.insert(binary) {
            errors.push(format!(
                "cargo_tools entry {entry:?} installs binary {binary:?}, which collides with \
                 another cargo_tools entry, the orb's own binary name {own_binary:?}, or the \
                 reserved name {cli_binary:?}"
            ));
            continue;
        }
        if !seen_crates.insert(krate) {
            errors.push(format!(
                "cargo_tools entry {entry:?} lists crate {krate:?} more than once"
            ));
            continue;
        }
        parsed.push((
            krate.to_string(),
            binary.to_string(),
            version.map(str::to_string),
        ));
    }

    if !errors.is_empty() {
        anyhow::bail!("invalid cargo_tools:\n{}", errors.join("\n"));
    }
    Ok(parsed)
}

fn describe_job_group_step(step: &orb_config::JobGroupStep) -> String {
    if let Some(b) = &step.builtin {
        format!("builtin {b:?}")
    } else if let Some(c) = &step.command {
        format!("command {c:?}")
    } else if let Some(o) = &step.orb {
        format!("orb {o:?}")
    } else if let Some(r) = &step.run {
        format!("run {r:?}")
    } else {
        "step".to_string()
    }
}

/// A rich-mode job_group's `set_https_remote` step strips the SSH-backed,
/// authenticated git remote CircleCI's checkout injects in favour of a
/// literal, unauthenticated HTTPS remote — needed only later, for a push
/// subcommand's own push. Any step needing that authenticated remote
/// (builtin `checkout`, or any step marked `requires_git_auth = true`) must
/// run strictly before it; any step invoking a push subcommand (named in
/// `git_push_subcommands`) must run strictly after it, so the HTTPS remote
/// it just configured is what the push uses. `render_rich_job_group` emits
/// `job_group.step` verbatim in declared order with no reordering, so this
/// ordering is entirely on the config author to get right — twice
/// (jerus-org/gen-orb-mcp#266, #288) it was gotten wrong and broke silently
/// on private-repo consumers. Only rich-mode groups (`step: Some(_)`) are
/// checked; simple-mode groups already get `set_https_remote` auto-placed
/// correctly by `render_job_group`. Checks every job_group before returning,
/// so multiple violations are reported together. The boundary is located by
/// exact match on `command == "set_https_remote"` — it's a tool-generated
/// command, not something authorable via `run`/`orb`, so this can't be
/// bypassed by construction; a bare typo of the name would still go
/// undetected, same as any other hardcoded command-name check in this
/// codebase (e.g. the `"checkout"` builtin match below).
/// Validates every `[subcommand.<name>.param.<param>] default = "..."`
/// override against its target parameter's declared type, so a value that
/// cannot be coerced (a non-numeric default for an integer param, anything
/// but `"true"`/`"false"` for a boolean one) fails generation with a clear
/// message instead of silently reaching `coerce_override_default`'s
/// fallback and emitting invalid orb YAML (#355).
///
/// An override naming a param not found on its subcommand is not an error
/// here — some consumers keep an override for a param since removed from
/// the CLI, and `render_job` already treats an unmatched name as a no-op;
/// this check only judges overrides that will actually be applied.
///
/// `effective_names` (from `orb_generator::render::compute_effective_names`)
/// resolves `sub_name` the same way a colliding leaf's own rendered files
/// are named — a bare name unique in the tree keeps it, one used at more
/// than one path is qualified everywhere. Looking a bare, now-qualified-away
/// name up via `find_subcommand`'s old depth-first bare-name search would
/// ambiguously match whichever occurrence is found first, exactly the #358
/// class of bug this repeats for config values instead of file paths
/// (gen-circleci-orb#418).
pub(crate) fn validate_param_overrides(
    cli_def: &help_parser::types::CliDefinition,
    config: &orb_config::OrbConfig,
    effective_names: &HashMap<String, String>,
) -> Result<()> {
    let Some(subcommands) = config.subcommand.as_ref() else {
        return Ok(());
    };
    let mut errors = Vec::new();
    for (sub_name, sc_config) in subcommands {
        let Some(overrides) = sc_config.param.as_ref() else {
            continue;
        };
        let Some(sub) =
            find_subcommand_by_effective_name(&cli_def.subcommands, "", sub_name, effective_names)
        else {
            continue;
        };
        for (param_name, override_) in overrides {
            let Some(default) = &override_.default else {
                continue;
            };
            let Some(param) = sub.parameters.iter().find(|p| &p.long_name == param_name) else {
                continue;
            };
            if let Err(reason) = check_override_value(default, &param.param_type) {
                errors.push(format!(
                    "[subcommand.{sub_name}.param.{param_name}] default = {default:?}: {reason}"
                ));
            }
        }
    }
    if !errors.is_empty() {
        anyhow::bail!("invalid param overrides:\n{}", errors.join("\n"));
    }
    Ok(())
}

/// Depth-first search for a LEAF subcommand by its effective (collision-
/// qualified) name — configs key overrides by that same name, matching
/// `is_job_suppressed`/`resolve_run_step_name`'s lookup pattern (#416) and
/// the name `render_subcommand` actually renders that leaf's files under.
/// A non-leaf group never appears in `effective_names` (it's never
/// qualified, only leaves are), so it's matched by its own bare name — it
/// carries no params in practice, but this keeps the search total rather
/// than silently skipping a group entirely.
///
/// A leaf ABSENT from `effective_names` was excluded by
/// `compute_effective_names`'s own traversal (an interactive/CLI-only
/// subtree, via `is_interactive`) — it's never rendered, so it must never
/// match `target`, not fall back to its bare name. Falling back would let an
/// interactive leaf silently steal a bare-name match from the real, rendered
/// leaf a collision qualified elsewhere (gen-circleci-orb#418 review).
fn find_subcommand_by_effective_name<'a>(
    subs: &'a [help_parser::types::SubCommand],
    prefix: &str,
    target: &str,
    effective_names: &HashMap<String, String>,
) -> Option<&'a help_parser::types::SubCommand> {
    for sub in subs {
        let path = if prefix.is_empty() {
            sub.name.clone()
        } else {
            format!("{prefix}.{}", sub.name)
        };
        if sub.is_leaf {
            if effective_names.get(&path).map(String::as_str) == Some(target) {
                return Some(sub);
            }
        } else if sub.name == target {
            return Some(sub);
        }
        if let Some(found) =
            find_subcommand_by_effective_name(&sub.subcommands, &path, target, effective_names)
        {
            return Some(found);
        }
    }
    None
}

// gen-circleci-orb#358: the reject-based validator that used to live here
// (validate_subcommand_name_uniqueness) is replaced by
// orb_generator::render::compute_effective_names, called from `generate()`
// below — an ambiguous name is now qualified by its full path, never
// rejected. See that function's doc comment for the rationale.

/// Detects two of a subcommand's own parameters resolving to the same
/// orb-facing key (see `resolve_param_orb_name` in `orb_generator::render`).
///
/// ## Why this can happen
///
/// Not two CLI options sharing one name — clap would reject that outright.
/// `--name` and `--generate-name` are both valid, individually distinct
/// flags; the collision is an artifact of gen-circleci-orb's own
/// restricted-param rename, which can transform `--name`'s orb key into a
/// string `--generate-name`'s own normalized name already is. Neither clap
/// nor the CLI author ever sees this.
///
/// ## Fix
///
/// Give the colliding param an explicit key:
///
/// ```toml
/// [subcommand.<name>.param.<flag>]
/// orb_name = "..."
/// ```
///
/// Prefer overriding the RESTRICTED param (usually `name`) rather than the
/// unrelated flag — it's the one whose rename created the collision, so
/// that's the one change actually needed. See `docs/configuration-guide.md`'s
/// "Rename a parameter's orb-facing key" and the `fixture-cli-param-collision`
/// fixture for a worked example (gen-circleci-orb#412).
pub(crate) fn validate_param_key_collisions(
    cli_def: &help_parser::types::CliDefinition,
    config: &orb_config::OrbConfig,
    effective_names: &std::collections::HashMap<String, String>,
) -> Result<()> {
    let mut errors = Vec::new();
    walk_subcommands(&cli_def.subcommands, "", &mut |sub, path| {
        // The config section a leaf's overrides live under: its qualified
        // effective name when it collides with another leaf, else its bare
        // name (#425) — also what the suggested `[subcommand.<name>...]` fix
        // must name, or the advice would point at the wrong section.
        let section = effective_names
            .get(path)
            .map(String::as_str)
            .unwrap_or(&sub.name);
        // Keys a workspace_sourced param's own resolved key synthesizes
        // (render::build_workspace_sourced_params) -- unlike
        // SYNTHESIZED_JOB_PARAMS this set is dynamic (it names the *target*
        // param, e.g. "version_env_var"), so it's computed per subcommand
        // rather than checked against a fixed list.
        let mut workspace_sourced_keys: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for p in &sub.parameters {
            let workspace_sourced = config
                .subcommand
                .as_ref()
                .and_then(|sc| sc.get(section))
                .and_then(|sc_config| sc_config.param.as_ref())
                .and_then(|params| params.get(&p.long_name))
                .and_then(|o| o.workspace_sourced)
                .unwrap_or(false);
            if workspace_sourced {
                if matches!(p.param_type, help_parser::types::ParamType::Boolean) {
                    errors.push(format!(
                        "subcommand '{section}': parameter '--{}' is workspace_sourced but is a \
                         boolean flag — the runtime-resolution fallback only applies to \
                         value-taking params (a boolean's script codegen has no value slot to \
                         fall back into); remove workspace_sourced from this param",
                        p.long_name
                    ));
                }
                let resolved_key = orb_generator::render::resolve_param_orb_name(
                    &sub.name,
                    section,
                    &p.long_name,
                    Some(config),
                );
                workspace_sourced_keys.insert(format!("{resolved_key}_env_var"));
                workspace_sourced_keys.insert(format!("{resolved_key}_source_file"));
            }
        }

        let mut seen: std::collections::HashMap<String, &str> = std::collections::HashMap::new();
        for p in &sub.parameters {
            let key = orb_generator::render::resolve_param_orb_name(
                &sub.name,
                section,
                &p.long_name,
                Some(config),
            );
            if let Some(prev) = seen.insert(key.clone(), p.long_name.as_str()) {
                errors.push(format!(
                    "subcommand '{section}': parameters '--{prev}' and '--{}' both resolve to orb parameter \
                     '{key}' — set [subcommand.{section}.param.<flag>] orb_name = \"...\" to disambiguate one of them",
                    p.long_name
                ));
            }
            if orb_generator::render::SYNTHESIZED_JOB_PARAMS.contains(&key.as_str()) {
                errors.push(format!(
                    "subcommand '{section}': parameter '--{}' resolves to orb parameter '{key}', which \
                     the generator itself reserves for a synthesized job parameter — set \
                     [subcommand.{section}.param.<flag>] orb_name = \"...\" to give it a different key",
                    p.long_name
                ));
            }
            if workspace_sourced_keys.contains(&key) {
                errors.push(format!(
                    "subcommand '{section}': parameter '--{}' resolves to orb parameter '{key}', which \
                     a workspace_sourced param on this subcommand reserves for its own runtime-resolution \
                     parameters — set [subcommand.{section}.param.<flag>] orb_name = \"...\" to give it a \
                     different key",
                    p.long_name
                ));
            }
        }
    });
    if !errors.is_empty() {
        anyhow::bail!("param key collision(s):\n{}", errors.join("\n"));
    }
    Ok(())
}

/// Checks that each short-only option was named from the
/// `[subcommand.<name>.short_param]` section its leaf's effective name selects
/// — the same section every other setting for that leaf lives in
/// (gen-circleci-orb#435).
///
/// The parser cannot know that: it runs before the whole tree is known, so it
/// offers a leaf both its bare and its path-qualified section
/// (`help_parser::clap::short_param_names_for`). Here the tree is known, so a
/// name that came from any other section is an error rather than a setting
/// silently leaking from one leaf onto another that shares its bare name.
pub(crate) fn validate_short_param_sections(
    cli_def: &help_parser::types::CliDefinition,
    config: &orb_config::OrbConfig,
    effective_names: &std::collections::HashMap<String, String>,
) -> Result<()> {
    use help_parser::types::ParamKind;

    let section_name = |key: &str, c: char| -> Option<&str> {
        config
            .subcommand
            .as_ref()?
            .get(key)?
            .short_param
            .as_ref()?
            .iter()
            .find(|(flag, _)| flag.chars().eq([c]))
            .map(|(_, name)| name.as_str())
    };
    let mut errors = Vec::new();
    walk_subcommands(&cli_def.subcommands, "", &mut |sub, path| {
        if !sub.is_leaf {
            return;
        }
        let effective = effective_names
            .get(path)
            .map(String::as_str)
            .unwrap_or(&sub.name);
        let path_key = path.replace('.', "_");
        let leaf = path.replace('.', " ");
        for p in sub
            .parameters
            .iter()
            .filter(|p| p.kind == ParamKind::ShortOnly)
        {
            let Some(c) = p.short else { continue };
            match section_name(effective, c) {
                Some(name) if name != p.long_name => errors.push(format!(
                    "`{leaf}`: -{c} was named '{}' from another section, but \
                     [subcommand.{effective}.short_param] says '{name}' — a leaf's own section wins",
                    p.long_name
                )),
                Some(_) => {}
                None => {
                    for other in [sub.name.as_str(), path_key.as_str()] {
                        if other != effective && section_name(other, c) == Some(&p.long_name) {
                            errors.push(format!(
                                "`{leaf}`: [subcommand.{other}.short_param] has an entry for -{c} \
                                 ('{}'), but it does not apply to this leaf, whose section is \
                                 [subcommand.{effective}.short_param] — move the entry there",
                                p.long_name
                            ));
                        }
                    }
                }
            }
        }
    });
    if !errors.is_empty() {
        anyhow::bail!("short_param section mismatch(es):\n{}", errors.join("\n"));
    }
    Ok(())
}

/// Depth-first visit of every subcommand in the tree (leaf or not) — mirrors
/// `find_subcommand`'s own traversal so a param-key collision is caught
/// wherever a subcommand's parameters live.
fn walk_subcommands<'a>(
    subs: &'a [help_parser::types::SubCommand],
    prefix: &str,
    visit: &mut impl FnMut(&'a help_parser::types::SubCommand, &str),
) {
    for sub in subs {
        let path = if prefix.is_empty() {
            sub.name.clone()
        } else {
            format!("{prefix}.{}", sub.name)
        };
        visit(sub, &path);
        walk_subcommands(&sub.subcommands, &path, visit);
    }
}

/// `Err` names why `raw` can't be coerced to `param_type` — mirrors the
/// coercions `coerce_override_default` (orb_generator::render) actually
/// performs, so this rejects exactly the inputs that function would
/// otherwise silently fall back on.
fn check_override_value(
    raw: &str,
    param_type: &help_parser::types::ParamType,
) -> std::result::Result<(), String> {
    use help_parser::types::ParamType;
    match param_type {
        ParamType::Integer => raw
            .parse::<i64>()
            .map(|_| ())
            .map_err(|_| "not a valid integer".to_string()),
        ParamType::Boolean => {
            if raw == "true" || raw == "false" {
                Ok(())
            } else {
                Err("must be exactly \"true\" or \"false\" for a boolean parameter".to_string())
            }
        }
        ParamType::Enum(values) => {
            if values.iter().any(|v| v == raw) {
                Ok(())
            } else {
                Err(format!(
                    "not one of this parameter's declared enum values: {}",
                    values.join(", ")
                ))
            }
        }
        _ => Ok(()),
    }
}

/// Every check on a rich-mode job_group's steps that needs only the config:
/// step order around `set_https_remote` (see [`job_group_step_order_errors`])
/// and each step's `when`. All problems are reported together.
pub(crate) fn validate_job_group_steps(
    job_groups: &[orb_config::JobGroup],
    git_push_subcommands: &[String],
) -> Result<()> {
    let errors: Vec<String> = job_groups
        .iter()
        .flat_map(|group| {
            let mut errors = job_group_step_order_errors(group, git_push_subcommands);
            errors.extend(job_group_step_when_errors(group));
            errors.extend(job_group_builtin_step_errors(group));
            errors
        })
        .collect();

    if !errors.is_empty() {
        anyhow::bail!("invalid job_group step(s):\n{}", errors.join("\n"));
    }
    Ok(())
}

/// The values CircleCI accepts for a step's `when`.
const STEP_WHEN_VALUES: [&str; 3] = ["always", "on_success", "on_fail"];

/// A rich-mode step's `when` (#503): CircleCI accepts it on a `run` step but
/// not on the invocation of an orb command (it rejects `Unexpected
/// argument(s): when`), so it is valid only on a custom `run` step, and only
/// with one of CircleCI's three values. Checked here so the mistake fails
/// `generate` instead of `orb-tools/pack`.
fn job_group_step_when_errors(group: &orb_config::JobGroup) -> Vec<String> {
    let mut errors = Vec::new();
    for step in group.step.as_deref().unwrap_or_default() {
        let Some(when) = &step.when else {
            continue;
        };
        let context = format!(
            "job group {:?}, {}: `when = {when:?}`",
            group.name,
            describe_job_group_step(step)
        );
        // The renderer emits a built-in before a `run` step, so on a step that
        // sets both, `when` would be dropped.
        if step.builtin.is_some() || step.run.is_none() {
            errors.push(format!(
                "{context} is only valid on a custom `run` step; CircleCI does not accept \
                 `when` on a command or orb invocation"
            ));
        }
        if !STEP_WHEN_VALUES.contains(&when.as_str()) {
            errors.push(format!(
                "{context} is not one of {}",
                STEP_WHEN_VALUES.join(", ")
            ));
        }
    }
    errors
}

/// Built-in steps that take arguments in `with` (#527): the keys each requires
/// and the further keys it accepts. Every other built-in takes no arguments.
const BUILTIN_STEP_ARGS: [(&str, &[&str], &[&str]); 2] = [
    ("store_artifacts", &["path"], &["destination"]),
    ("store_test_results", &["path"], &[]),
];

/// Built-ins CircleCI requires arguments for that a job group's `with` cannot
/// express yet: `paths` and `keys` are lists, and `with` values are strings.
/// Used bare, or with a `with` table that is dropped, they render a step
/// CircleCI rejects, so they are an error rather than a silent miscompile.
const UNSUPPORTED_ARG_BUILTINS: [&str; 3] = ["persist_to_workspace", "save_cache", "restore_cache"];

/// A rich-mode step's `with` on a built-in step, and its `condition` (#527).
///
/// `store_artifacts` needs a `path` and `store_test_results` a `path`; without
/// one CircleCI rejects the step, which `generate` used to write out bare, with
/// `with` dropped. Any other built-in takes no arguments, so `with` on it is an
/// error, as is a key the built-in does not accept. `condition` must name a job
/// parameter the group declares (or one `attach_workspace` injects), and is not
/// accepted on `attach_workspace`, which is already gated on its own parameter.
fn job_group_builtin_step_errors(group: &orb_config::JobGroup) -> Vec<String> {
    let steps = group.step.as_deref().unwrap_or_default();
    let mut declared: Vec<&str> = group
        .parameter
        .iter()
        .flatten()
        .map(|p| p.name.as_str())
        .collect();
    if steps
        .iter()
        .any(|s| s.builtin.as_deref() == Some("attach_workspace"))
    {
        declared.extend(["attach_workspace", "workspace_root"]);
    }

    let mut errors = Vec::new();
    for step in steps {
        let context = format!(
            "job group {:?}, {}",
            group.name,
            describe_job_group_step(step)
        );
        if let Some(builtin) = step.builtin.as_deref() {
            if UNSUPPORTED_ARG_BUILTINS.contains(&builtin) {
                errors.push(format!(
                    "{context}: `{builtin}` needs list arguments that a job group `with` cannot \
                     express yet; use a custom `run` step or an orb command instead"
                ));
                continue;
            }
            let with_keys: Vec<&str> = step
                .with
                .iter()
                .flat_map(|w| w.keys().map(String::as_str))
                .collect();
            match BUILTIN_STEP_ARGS.iter().find(|(name, ..)| *name == builtin) {
                Some((_, required, optional)) => {
                    let missing: Vec<&&str> = required
                        .iter()
                        .filter(|k| !with_keys.contains(*k))
                        .collect();
                    if !missing.is_empty() {
                        errors.push(format!(
                            "{context}: `with` must set {}",
                            quote_list(missing.into_iter().copied())
                        ));
                    }
                    let unknown: Vec<&str> = with_keys
                        .iter()
                        .copied()
                        .filter(|k| !required.contains(k) && !optional.contains(k))
                        .collect();
                    if !unknown.is_empty() {
                        errors.push(format!(
                            "{context}: `with` key(s) {} not accepted (accepted: {})",
                            quote_list(unknown),
                            quote_list(required.iter().chain(optional.iter()).copied())
                        ));
                    }
                }
                None if !with_keys.is_empty() => errors.push(format!(
                    "{context}: `with` is not accepted on this built-in step; only {} take arguments",
                    quote_list(BUILTIN_STEP_ARGS.iter().map(|(name, ..)| *name))
                )),
                None => {}
            }
        }
        if let Some(param) = step.condition.as_deref() {
            if step.builtin.as_deref() == Some("attach_workspace") {
                errors.push(format!(
                    "{context}: `condition` is not accepted on `attach_workspace`, which \
                     already runs only when its `attach_workspace` parameter is set"
                ));
            } else if !declared.contains(&param) {
                let known = if declared.is_empty() {
                    "the job group declares no parameters; add a `[[job_group.parameter]]` entry"
                        .to_string()
                } else {
                    format!("declared: {}", quote_list(declared.iter().copied()))
                };
                errors.push(format!(
                    "{context}: `condition = {param:?}` is not a parameter declared by the job \
                     group ({known})"
                ));
            }
        }
    }
    errors
}

/// `` `a`, `b` `` for an error message.
fn quote_list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    items
        .into_iter()
        .map(|i| format!("`{i}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One rich-mode job_group's share of [`validate_job_group_steps`]'s
/// checks. Split out so the multiplicity check, the boundary lookup, and the
/// per-step check each read as one small piece rather than one deeply nested
/// function.
fn job_group_step_order_errors(
    group: &orb_config::JobGroup,
    git_push_subcommands: &[String],
) -> Vec<String> {
    let Some(steps) = group.step.as_deref() else {
        return Vec::new();
    };

    let boundary_indices: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| s.command.as_deref() == Some("set_https_remote"))
        .map(|(i, _)| i)
        .collect();

    let Some(&boundary) = boundary_indices.first() else {
        return Vec::new();
    };

    let mut errors = Vec::new();
    if boundary_indices.len() > 1 {
        let positions: Vec<usize> = boundary_indices.iter().map(|i| i + 1).collect();
        errors.push(format!(
            "job_group {:?} has {} 'set_https_remote' steps (at positions {:?}); expected \
             at most one so step order can be validated unambiguously",
            group.name,
            boundary_indices.len(),
            positions
        ));
        // Still check ordering against the first occurrence below, rather
        // than swallowing every other violation behind this one — fixing
        // the duplicate alone shouldn't look sufficient on the next run.
    }

    errors.extend(steps.iter().enumerate().filter_map(|(i, step)| {
        step_order_violation(group, step, i, boundary, git_push_subcommands)
    }));
    errors
}

/// Checks one step's position against the `set_https_remote` boundary,
/// returning an error message if it violates either ordering rule.
fn step_order_violation(
    group: &orb_config::JobGroup,
    step: &orb_config::JobGroupStep,
    i: usize,
    boundary: usize,
    git_push_subcommands: &[String],
) -> Option<String> {
    let pos = i + 1;
    let boundary_pos = boundary + 1;
    if i < boundary {
        let command = step.command.as_deref()?;
        if !git_push_subcommands.iter().any(|c| c == command) {
            return None;
        }
        Some(format!(
            "job_group {:?} step {} ({}) invokes push subcommand {:?} (listed in \
             git_push_subcommands) before its 'set_https_remote' step (position {}); move it \
             after set_https_remote or the push will use the wrong remote",
            group.name,
            pos,
            describe_job_group_step(step),
            command,
            boundary_pos
        ))
    } else if i > boundary {
        let requires_git_auth =
            step.requires_git_auth == Some(true) || step.builtin.as_deref() == Some("checkout");
        if !requires_git_auth {
            return None;
        }
        Some(format!(
            "job_group {:?} step {} ({}) requires an authenticated git remote (builtin \
             checkout, or requires_git_auth = true) but runs after its 'set_https_remote' step \
             (position {}); move this step before set_https_remote",
            group.name,
            pos,
            describe_job_group_step(step),
            boundary_pos
        ))
    } else {
        None
    }
}

pub(crate) fn resolve_config_path(explicit: Option<&PathBuf>, output: &Path) -> PathBuf {
    explicit
        .cloned()
        .unwrap_or_else(|| output.join("gen-circleci-orb.toml"))
}

impl Generate {
    pub fn run(&self) -> Result<()> {
        let config_path = resolve_config_path(self.config.as_ref(), &self.output);
        let (orb_config, key_report) = orb_config::load_config_strict(&config_path)?;
        key_report.print_warnings();

        if orb_config.effective_post_merge_check().is_some() {
            println!("{}", post_merge_check_trigger_reminder());
        }
        if orb_config.post_merge_regen.is_some() {
            eprintln!("warning: {}", post_merge_regen_deprecation());
        }
        if self.allow_main_record {
            eprintln!("warning: {}", ALLOW_MAIN_RECORD_DEPRECATION);
        }

        // Resolve fields that may come from config when not provided on CLI.
        let binary = resolve_binary(self.binary.as_deref(), &orb_config)?;
        let namespaces = resolve_namespaces(&self.namespaces, &orb_config)?;
        let orb_dir = resolve_orb_dir(self.orb_dir.as_deref(), &orb_config);

        let orb_root = self.output.join(&orb_dir);
        check_orb_dir(&orb_root)?;

        // Which executable this reads decides what the whole run is about, so say
        // it — the disagreement in #254 was invisible because the log named the
        // binary and not the copy of it. The orb still carries the bare name:
        // `parse_top_level` takes it from the file stem.
        let introspect = introspection_target(&self.output, &binary);
        if introspect != binary {
            tracing::info!("Using locally built `{introspect}` rather than `{binary}` on PATH");
        }
        tracing::info!("Parsing {introspect} --help");
        let cli_def = help_parser::parse_binary(&introspect, &parse_options(&orb_config))?;

        tracing::info!("Discovered {} subcommand(s)", cli_def.subcommands.len());

        // Surface which subcommands are reserved as interactive/CLI-only (fully
        // excluded from the orb) so non-init flows are informed too.
        let reserved: Vec<&str> = cli_def
            .subcommands
            .iter()
            .filter(|s| orb_generator::render::is_interactive(Some(&orb_config), &s.name))
            .map(|s| s.name.as_str())
            .collect();
        if !reserved.is_empty() {
            tracing::info!(
                "Reserved interactive-only (excluded from orb): {}",
                reserved.join(", ")
            );
        }

        let config_url = orb_config.orb.as_ref();
        let detected_url = self.source_url.is_none().then(detect_source_url).flatten();
        let source_url = self
            .source_url
            .clone()
            .or_else(|| config_url.and_then(|o| o.source_url.clone()))
            .or_else(|| detected_url.clone());
        let home_url = self
            .home_url
            .clone()
            .or_else(|| config_url.and_then(|o| o.home_url.clone()))
            .or_else(|| detected_url.clone());

        // gen-circleci-orb#358: an ambiguous bare name is qualified by its
        // full path (e.g. `ci_release`), never rejected — see
        // compute_effective_names' doc comment. Log which ones, since a
        // consumer with an existing `[subcommand.release]` override or a
        // job_group step referencing the old bare command name needs a
        // clear signal to update it; that reference doesn't auto-migrate.
        let effective_names =
            orb_generator::render::compute_effective_names(&cli_def, Some(&orb_config));
        let qualified: Vec<String> = effective_names
            .iter()
            .filter(|(path, name)| path.as_str() != name.as_str())
            .map(|(path, name)| format!("{path} -> {name}"))
            .collect();
        if !qualified.is_empty() {
            let mut qualified = qualified;
            qualified.sort();
            tracing::info!(
                "Qualified ambiguous subcommand name(s): {}",
                qualified.join(", ")
            );
        }

        let install_method = resolve_install_method(self.install_method.as_ref(), &orb_config);
        let cargo_tools = resolve_cargo_tools(&self.cargo_tools, &orb_config);
        ensure_cargo_tools_supported(&install_method, &cargo_tools)?;
        let cargo_tools = validate_cargo_tool_entries(&cargo_tools, &cli_def.binary_name)?;
        let package = validate_package(&orb_config, &cli_def.binary_name, &install_method)?;
        if let Some(package) = &package {
            let binary = &cli_def.binary_name;
            tracing::info!("Installing binary `{binary}` from package `{package}`");
        }
        let orb_name = orb_config
            .orb
            .as_ref()
            .map(|o| o.distinct_name(&cli_def.binary_name))
            .transpose()?
            .flatten();
        let rustup_components = resolve_rustup_components(&orb_config);
        ensure_rustup_components_supported(&install_method, &rustup_components)?;
        ensure_rustup_base_image(
            &resolve_base_image(self.base_image.as_deref(), &orb_config),
            &rustup_components,
        )?;
        let rustup_components = validate_rustup_components(&rustup_components)?;

        let git_push_subcommands =
            resolve_git_push_subcommands(&self.git_push_subcommands, &orb_config);
        validate_job_group_steps(
            orb_config.job_group.as_deref().unwrap_or_default(),
            &git_push_subcommands,
        )?;
        validate_param_overrides(&cli_def, &orb_config, &effective_names)?;
        validate_param_key_collisions(&cli_def, &orb_config, &effective_names)?;
        validate_short_param_sections(&cli_def, &orb_config, &effective_names)?;
        let job_group_collisions = orb_generator::render::job_group_key_collisions(
            &cli_def,
            Some(&orb_config),
            &effective_names,
        );
        if !job_group_collisions.is_empty() {
            anyhow::bail!(
                "job group key collision(s):\n{}",
                job_group_collisions.join("\n")
            );
        }
        let job_group_type_errors = orb_generator::render::rich_job_group_type_errors(
            &cli_def,
            Some(&orb_config),
            &effective_names,
        );
        let job_group_option_errors = orb_generator::render::rich_job_group_option_errors(
            &cli_def,
            Some(&orb_config),
            &effective_names,
        );
        if !job_group_type_errors.is_empty() || !job_group_option_errors.is_empty() {
            let mut sections = Vec::new();
            if !job_group_type_errors.is_empty() {
                sections.push(format!(
                    "job group parameter type error(s):\n{}",
                    job_group_type_errors.join("\n")
                ));
            }
            if !job_group_option_errors.is_empty() {
                sections.push(format!(
                    "job group option error(s):\n{}",
                    job_group_option_errors.join("\n")
                ));
            }
            anyhow::bail!("{}", sections.join("\n\n"));
        }

        let opts = orb_generator::GenerateOpts {
            namespaces,
            install_method,
            base_image: resolve_base_image(self.base_image.as_deref(), &orb_config),
            builder_image: resolve_builder_image(self.builder_image.as_deref(), &orb_config),
            package,
            home_url,
            source_url,
            binary_name: cli_def.binary_name.clone(),
            orb_name,
            git_push_subcommands,
            circleci_cli_version: resolve_circleci_cli_version(
                self.circleci_cli_version.as_deref(),
                &orb_config,
                &cli_def,
            ),
            apt_packages: resolve_apt_packages(&self.apt_packages, &orb_config),
            cargo_tools,
            rustup_components,
            crate_wait: resolve_crate_wait(&orb_config),
            orb_version_pin: help_parser::binary_orb_version_pin(&introspect),
        };

        let files = orb_generator::generate(&cli_def, &opts, Some(&orb_config));

        tracing::info!("Generated {} file(s)", files.len());

        let custom_files = orb_config
            .orb
            .as_ref()
            .and_then(|o| o.custom_files.clone())
            .unwrap_or_default();
        // --check and --dry-run both write nothing, but for different reasons
        // (see WriteMode): --check wants a verdict with no narration, --dry-run
        // wants the narration.
        //
        // A forked-PR build that would otherwise record only *checks*: CI
        // cannot push to a fork, so regenerating there would leave the
        // regenerated source in the workspace for pack and review to validate
        // while the PR commits something else (#537).
        let would_record = !self.no_record
            && !self.dry_run
            && orb_config.record.as_ref().is_some_and(|r| r.enabled);
        let fork_check = !self.check && would_record && is_fork_build(&|k| std::env::var(k).ok());
        let mode = if self.check || fork_check {
            output_writer::WriteMode::Verify
        } else if self.dry_run {
            output_writer::WriteMode::Preview
        } else {
            output_writer::WriteMode::Commit
        };
        let report = output_writer::write_tree(&orb_root, &files, &custom_files, mode)?;

        println!(
            "Done: {} created, {} updated, {} unchanged, {} removed",
            report.created, report.updated, report.unchanged, report.removed
        );

        // --check is verify-only: nothing was written, never record, and fail if
        // the committed orb is out of sync with the generator. Used to gate
        // packing/publishing so a drifted or hand-edited orb is never published.
        if self.check {
            return verify_no_drift(&report);
        }
        if fork_check {
            verify_fork_build_in_sync(&report)?;
            println!(
                "Forked pull request build: the committed orb matches the generator. \
                 Nothing recorded (CI cannot push to a fork)."
            );
            return Ok(());
        }

        // Auto-record is config-driven: only when `[record].enabled = true` and
        // not suppressed by --no-record / --dry-run. The branch policy is
        // centralized here so the orb "just works" — we only record on a regular
        // PR branch, never on `main` (unless --allow-main-record) or a
        // forked-PR build (see should_record_on_branch_allowing_main).
        // `--check` already returned above, so `mode` can only be `Preview` or
        // `Commit` here — reading it instead of `self.dry_run` keeps this
        // decision derived from the same value that decided whether anything
        // was written.
        if !self.no_record && mode == output_writer::WriteMode::Commit {
            if let Some(record) = orb_config.record.as_ref().filter(|r| r.enabled) {
                if should_record_on_branch_allowing_main(
                    |k| std::env::var(k).ok(),
                    self.allow_main_record,
                ) {
                    record_orb(&orb_root, record)?;
                } else {
                    println!(
                        "Skipping auto-record: not on a recordable PR branch \
                         (main, forked PR, or no CIRCLE_BRANCH)."
                    );
                }
            }
        }
        Ok(())
    }
}

/// In `--check` mode any file the generator would create, update, or remove
/// means the committed orb is out of sync with the CLI. Returns an error
/// describing the drift so CI can fail before packing/publishing.
fn verify_no_drift(report: &output_writer::WriteReport) -> Result<()> {
    let drift = report.created + report.updated + report.removed;
    if drift > 0 {
        anyhow::bail!(
            "orb is out of sync with the generator: {} to create, {} to update, \
             {} to remove. Run `gen-circleci-orb generate` and commit the result.",
            report.created,
            report.updated,
            report.removed,
        );
    }
    Ok(())
}

/// On a forked-PR build the committed orb must already match the generator:
/// CI cannot record the regenerated source onto the fork's branch, so unlike a
/// regular PR build it cannot fix drift, and must not pass as though it had.
fn verify_fork_build_in_sync(report: &output_writer::WriteReport) -> Result<()> {
    let drift = report.created + report.updated + report.removed;
    if drift > 0 {
        anyhow::bail!(
            "this build is of a forked pull request, where CI cannot record the regenerated \
             orb, and the committed orb is out of sync with the generator: {} to create, {} to \
             update, {} to remove. Run `gen-circleci-orb generate` and commit the result to the \
             pull request branch.",
            report.created,
            report.updated,
            report.removed,
        );
    }
    Ok(())
}

/// Whether the current CI branch is one we should record (commit + push) to.
/// We only record on a regular PR branch:
/// - never on `main`, unless `allow_main` is true — a push there would
///   normally need branch-protection bypass we deliberately do not use (the
///   write token has only `contents:write`). `allow_main` is a narrow,
///   explicit relaxation: only the relocated post-merge-regen chain
///   (gen-circleci-orb#328) ever passes `true`, after it has switched onto
///   `main` itself via `--target-branch`; ordinary `generate --record`
///   (validation, or a developer's local run) always passes `false` and is
///   unaffected;
/// - never on a forked-PR build — no write access to the fork, and CircleCI
///   withholds context secrets from fork builds anyway;
/// - never when `CIRCLE_BRANCH` is unset — i.e. local runs, which must not push.
///
/// The injectable getter keeps this unit-testable.
fn should_record_on_branch_allowing_main(
    get: impl Fn(&str) -> Option<String>,
    allow_main: bool,
) -> bool {
    let branch = get("CIRCLE_BRANCH").unwrap_or_default();
    if branch.is_empty() {
        return false;
    }
    if branch == "main" && !allow_main {
        return false;
    }
    !is_fork_build(&get)
}

/// Whether this CI build comes from a forked pull request: `CIRCLE_PR_REPONAME`
/// is set only on those. Such a build has no write access to the fork and no
/// secrets (CircleCI withholds them by default), so it cannot record.
fn is_fork_build(get: &impl Fn(&str) -> Option<String>) -> bool {
    get("CIRCLE_PR_REPONAME").is_some_and(|s| !s.is_empty())
}

/// Bot identity + GPG material for recording (committing) the regenerated orb.
#[derive(Debug)]
struct RecordEnv {
    gpg_key_b64: String,
    gpg_trust: String,
    user_name: String,
    user_email: String,
    sign_key: String,
}

/// Read the signing material from the environment variables **named** by the
/// `[record]` config, via `get`. The names are the consumer's choice — this
/// function never hardcodes a `BOT_*` convention. Returns an error naming the
/// first missing variable (a real CI misconfiguration when recording is
/// enabled). The injectable getter keeps this unit-testable.
fn read_record_env(
    record: &crate::orb_config::RecordConfig,
    get: impl Fn(&str) -> Option<String>,
) -> Result<RecordEnv> {
    let req = |name: &str| {
        get(name).ok_or_else(|| {
            anyhow::anyhow!(
                "env var `{name}` (named in [record]) is not set, but [record].enabled = true"
            )
        })
    };
    Ok(RecordEnv {
        gpg_key_b64: req(&record.gpg_key_env)?,
        gpg_trust: req(&record.gpg_trust_env)?,
        user_name: req(&record.user_name_env)?,
        user_email: req(&record.user_email_env)?,
        sign_key: req(&record.signing_key_env)?,
    })
}

/// Reminder printed when `[post_merge_check]` (or the deprecated
/// `[post_merge_regen]`) is configured: the CircleCI "PR merged" trigger it
/// depends on is a project setting, not something this tool can commit for the
/// consumer — see
/// docs/post-merge-regeneration.md#prerequisite-you-must-configure-the-circleci-trigger-yourself.
pub(crate) fn post_merge_check_trigger_reminder() -> String {
    "A post-merge check is configured — it checks each qualifying merged PR, \
     but only fires if CircleCI's \"PR merged\" trigger is configured for this project. \
     That trigger is a CircleCI project setting, not something this tool can commit for \
     you. If you have not set it up yet, see:\n  \
     - https://circleci.com/docs/guides/orchestrate/github-trigger-event-options/ \
     (Project Settings -> \"GitHub trigger +\" -> the \"PR merged\" event)\n  \
     - https://circleci.com/docs/guides/orchestrate/pipelines/ \
     (the Config File Path field, if your workflow lives outside config.yml)"
        .to_string()
}

/// Reminder printed by `init` and `update` (not `generate`, which runs in CI on
/// every PR push) when auto-record is on: `regenerate-orb` records the
/// regenerated orb as a bot commit on every non-`main` PR branch, Renovate's
/// included. Renovate treats any other author's commit as a manual edit and
/// stops updating the PR (gen-circleci-orb#328) unless that author is listed in
/// `gitIgnoredAuthors`. Recording does not depend on `[post_merge_check]`, so
/// neither does this. The bot's email is only known to the CI environment
/// (`[record].user_email_env`), so this can remind but not verify.
pub(crate) fn renovate_ignored_authors_reminder(
    config: &crate::orb_config::OrbConfig,
) -> Option<String> {
    let record = config.record.as_ref().filter(|r| r.enabled)?;
    let env = record.user_email_env.as_str();
    Some(format!(
        "Auto-record is on: the regenerated orb is committed onto every PR branch, \
         including Renovate's. If you use Renovate, it treats a commit by any other author as \
         a manual edit and stops updating the PR, so add the bot's commit email (the value of \
         ${env}) to `gitIgnoredAuthors` in your Renovate config, e.g.\n  \
         {{ \"gitIgnoredAuthors\": [\"<bot email>\"] }}\n\
         See https://docs.renovatebot.com/configuration-options/#gitignoredauthors"
    ))
}

/// Warning printed when the deprecated `[post_merge_regen]` section is used.
pub(crate) fn post_merge_regen_deprecation() -> String {
    "[post_merge_regen] is deprecated: rename it to [post_merge_check]. It now \
     emits the check-only post-merge chain (build, generate --check, pack, review; \
     no record or push to main). See docs/post-merge-regeneration.md and \
     gen-circleci-orb#462."
        .to_string()
}

/// Warning printed when the deprecated `--allow-main-record` flag is passed.
pub(crate) const ALLOW_MAIN_RECORD_DEPRECATION: &str =
    "--allow-main-record is deprecated and will be removed: CI no longer commits \
     to main (the post-merge chain is check-only; gen-circleci-orb#462). Regenerated \
     orb source reaches main through a reviewed PR.";

/// Build the educational message shown when the ambient push is rejected.
///
/// The ambient client (`pcu::Client::new_local()`) pushes with whatever auth
/// `checkout` left in the environment. In a standard CircleCI + GitHub checkout
/// that is the **read-only** deploy key, so the push is rejected ("the key you
/// are authenticating with has been marked as read only"). This is expected, not
/// a tool bug — surface it clearly and point at the recommended setup (a single
/// user-supplied end-of-workflow push job that commits + pushes the regenerated
/// orb with real write authority). `err` is appended for diagnosis.
pub(crate) fn ambient_push_failure_message(err: &impl std::fmt::Display) -> String {
    format!(
        "Could not push the regenerated orb using the ambient CI credentials.\n\
         \n\
         This is expected in a standard CircleCI + GitHub checkout: `checkout` \
         provisions a READ-ONLY deploy key, and auto-record pushes with whatever \
         authorization the environment already holds (it carries no token of its \
         own). A read-only key cannot push.\n\
         \n\
         Recommended setup: do not rely on this ambient push. Configure a single \
         end-of-workflow push job (with real write authority) that commits and \
         pushes the regenerated orb — the producing job persists the changed \
         files and the push happens once, after validation succeeds.\n\
         \n\
         Underlying error: {err}"
    )
}

/// Normalize `orb_root` into a pathspec libgit2's `add_all` will match.
///
/// `Generate::output` defaults to `"."`, so `orb_root` is built as `./orb`. A
/// leading `.` (`Component::CurDir`) makes the libgit2 pathspec match **no**
/// repo entries (entry paths are stored repo-root-relative as `orb/...`, never
/// `./orb/...`), so `stage_paths` would silently stage nothing — the orb source
/// is never recorded even though regeneration changed files on disk (the
/// gen-orb-mcp #207 regression: `0 created, 11 updated` yet "nothing to
/// record"). Dropping the `.` components yields `orb`, which matches.
pub(crate) fn normalize_orb_pathspec(orb_root: &std::path::Path) -> std::path::PathBuf {
    use std::path::Component;
    let normalized: std::path::PathBuf = orb_root
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect();
    if normalized.as_os_str().is_empty() {
        std::path::PathBuf::from(".")
    } else {
        normalized
    }
}

/// Commit the regenerated orb source under `orb_root` back to the current (PR)
/// branch (GPG-signed) and push, so the change is reviewable in the PR. No-op if
/// nothing changed. The commit identity and signing key are passed to pcu
/// explicitly (via SignConfig), so this does not depend on git-config visibility
/// in CI.
fn record_orb(orb_root: &std::path::Path, record: &crate::orb_config::RecordConfig) -> Result<()> {
    let env = read_record_env(record, |k| std::env::var(k).ok())?;
    pcu::import_gpg_key(&env.gpg_key_b64, &env.gpg_trust)
        .map_err(|e| anyhow::anyhow!("GPG import failed: {e}"))?;

    // Ambient client: carries no GitHub credentials of its own. Local git ops
    // (stage, signed commit) work without auth; the push uses whatever
    // authorization `checkout` left in the environment (see record's docs).
    let client = pcu::Client::new_local()
        .map_err(|e| anyhow::anyhow!("Failed to create pcu client: {e}"))?;

    // Stage a repo-relative pathspec (no leading `./`) so libgit2 actually
    // matches the regenerated files — see normalize_orb_pathspec.
    let stage_path = normalize_orb_pathspec(orb_root);
    use pcu::GitOps;
    client
        .stage_paths(&[stage_path.as_path()])
        .map_err(|e| anyhow::anyhow!("Failed to stage orb source: {e}"))?;

    // Skip an empty commit when the regenerated orb is identical to HEAD.
    let repo = git2::Repository::discover(".")
        .map_err(|e| anyhow::anyhow!("Not inside a git repository: {e}"))?;
    let mut index = repo.index()?;
    let new_tree = repo.find_tree(index.write_tree()?)?;
    let head_tree = repo
        .head()
        .ok()
        .and_then(|h| h.peel_to_commit().ok())
        .map(|c| c.tree())
        .transpose()?;
    let diff = repo.diff_tree_to_tree(head_tree.as_ref(), Some(&new_tree), None)?;
    if diff.deltas().count() == 0 {
        println!("Orb source unchanged — nothing to record.");
        return Ok(());
    }

    let message = RECORD_COMMIT_MESSAGE;
    let sign_config = pcu::SignConfig::new(pcu::Sign::Gpg)
        .with_identity(&env.user_name, &env.user_email)
        .with_signing_key(&env.sign_key);
    client
        .commit_staged(sign_config, message, "", None)
        .map_err(|e| anyhow::anyhow!("Failed to sign and commit regenerated orb: {e}"))?;
    println!("Recorded regenerated orb: {message}");
    client
        .push_commit("", None, false, &env.user_name)
        .map_err(|e| anyhow::anyhow!("{}", ambient_push_failure_message(&e)))?;
    println!("Pushed regenerated orb to remote.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::fs;
    use tempfile::TempDir;

    /// `--check` and `--dry-run` used to be safe to pass together — both just
    /// meant "write nothing" — but WriteMode gives them different narration,
    /// so an invocation carrying both is now ambiguous rather than redundant.
    #[test]
    fn check_and_dry_run_are_mutually_exclusive() {
        let cmd = clap::Command::new("generate");
        let cmd = <Generate as clap::Args>::augment_args(cmd);
        let err = cmd
            .try_get_matches_from(["generate", "--check", "--dry-run"])
            .expect_err("--check and --dry-run together must be rejected");
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    #[test]
    fn regenerate_commit_does_not_skip_ci() {
        // push-orb runs only on PR branches; the regen commit must trigger a
        // validation pipeline on the new HEAD so the PR's required status checks
        // report for that SHA. A ci-skip marker leaves them unreported and blocks
        // the GitHub merge.
        let msg = RECORD_COMMIT_MESSAGE.to_lowercase();
        assert!(
            !msg.contains("skip ci") && !msg.contains("ci skip"),
            "regenerate-orb commit must not carry a ci-skip marker: {RECORD_COMMIT_MESSAGE}"
        );
    }

    #[test]
    fn verify_no_drift_passes_when_everything_unchanged() {
        let report = output_writer::WriteReport {
            created: 0,
            updated: 0,
            unchanged: 33,
            removed: 0,
        };
        let result = verify_no_drift(&report);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn verify_no_drift_fails_when_files_would_be_updated() {
        let report = output_writer::WriteReport {
            created: 0,
            updated: 11,
            unchanged: 22,
            removed: 0,
        };
        let err = verify_no_drift(&report).unwrap_err().to_string();
        assert!(
            err.contains("11 to update"),
            "message should name the drift: {err}"
        );
    }

    #[test]
    fn verify_no_drift_fails_on_created_or_removed() {
        assert!(verify_no_drift(&output_writer::WriteReport {
            created: 1,
            ..Default::default()
        })
        .is_err());
        assert!(verify_no_drift(&output_writer::WriteReport {
            removed: 1,
            ..Default::default()
        })
        .is_err());
    }

    #[test]
    fn fork_build_is_marked_by_a_non_empty_pr_reponame() {
        let fork = |k: &str| (k == "CIRCLE_PR_REPONAME").then(|| "contributor-fork".to_string());
        assert!(is_fork_build(&fork));
        assert!(!is_fork_build(&|_: &str| None));
        // Set but empty is not a fork build.
        let empty = |k: &str| (k == "CIRCLE_PR_REPONAME").then(String::new);
        assert!(!is_fork_build(&empty));
    }

    #[test]
    fn fork_build_in_sync_passes_and_drift_fails_with_the_instruction() {
        let in_sync = output_writer::WriteReport {
            unchanged: 33,
            ..Default::default()
        };
        assert!(verify_fork_build_in_sync(&in_sync).is_ok());

        let drifted = output_writer::WriteReport {
            created: 1,
            updated: 2,
            removed: 3,
            unchanged: 27,
        };
        let err = verify_fork_build_in_sync(&drifted).unwrap_err().to_string();
        assert!(
            err.contains("forked pull request")
                && err.contains("1 to create, 2 to update, 3 to remove")
                && err.contains("Run `gen-circleci-orb generate` and commit the result"),
            "{err}"
        );
    }

    /// Build a git repo with `orb/src/foo.yml` committed, then return the repo.
    fn repo_with_committed_orb(dir: &TempDir) -> git2::Repository {
        let repo = git2::Repository::init(dir.path()).unwrap();
        fs::create_dir_all(dir.path().join("orb/src")).unwrap();
        fs::write(dir.path().join("orb/src/foo.yml"), "old\n").unwrap();
        let mut index = repo.index().unwrap();
        index
            .add_all(["orb"].iter(), git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree_oid = index.write_tree().unwrap();
        {
            let tree = repo.find_tree(tree_oid).unwrap();
            let sig = git2::Signature::now("t", "t@t").unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "init", &tree, &[])
                .unwrap();
        }
        repo
    }

    /// Mirror `record_orb`'s stage→write_tree→diff change-detection for a given
    /// `orb_root` path form. Returns the delta count.
    fn detect_deltas_after_staging(repo: &git2::Repository, orb_root: &std::path::Path) -> usize {
        let mut index = repo.index().unwrap();
        index
            .add_all([orb_root].iter(), git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let new_tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let head_tree = repo
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .tree()
            .unwrap();
        let diff = repo
            .diff_tree_to_tree(Some(&head_tree), Some(&new_tree), None)
            .unwrap();
        diff.deltas().count()
    }

    /// A modification under `orb/` must be detected by `record_orb`'s
    /// stage+diff logic. With `--output "."` the resolved orb_root is `./orb`;
    /// `normalize_orb_pathspec` must turn it into a pathspec libgit2 `add_all`
    /// matches so auto-record does not falsely report "Orb source unchanged —
    /// nothing to record" (the gen-orb-mcp #207 regression: `0 created,
    /// 11 updated` yet "nothing to record").
    #[test]
    fn record_detects_orb_modification_with_dot_slash_output() {
        let dir = TempDir::new().unwrap();
        let repo = repo_with_committed_orb(&dir);
        // Regeneration changes a tracked orb file on disk.
        fs::write(dir.path().join("orb/src/foo.yml"), "new\n").unwrap();

        // orb_root as built by `Generate`: output (default ".") joined with "orb".
        let orb_root = std::path::PathBuf::from(".").join("orb");
        assert_eq!(orb_root, std::path::Path::new("./orb"));

        // The raw `./orb` pathspec stages nothing (proves the root cause)...
        assert_eq!(
            detect_deltas_after_staging(&repo, &orb_root),
            0,
            "expected the unnormalized ./orb pathspec to stage nothing"
        );
        // ...while the normalized pathspec stages the change and is detected.
        let deltas = detect_deltas_after_staging(&repo, &normalize_orb_pathspec(&orb_root));
        assert!(
            deltas > 0,
            "modification under orb/ not detected after normalizing orb_root — \
             auto-record would falsely skip"
        );
    }

    #[test]
    fn normalize_orb_pathspec_strips_cur_dir_components() {
        use std::path::{Path, PathBuf};
        assert_eq!(
            normalize_orb_pathspec(Path::new("./orb")),
            PathBuf::from("orb")
        );
        assert_eq!(
            normalize_orb_pathspec(Path::new("orb")),
            PathBuf::from("orb")
        );
        assert_eq!(
            normalize_orb_pathspec(Path::new("./a/./b")),
            PathBuf::from("a/b")
        );
        // A bare "." must not normalize to empty (which add_all would reject).
        assert_eq!(normalize_orb_pathspec(Path::new(".")), PathBuf::from("."));
    }

    // ── read_record_env ─────────────────────────────────────────────────────

    /// A [record] config whose env-var names are deliberately *not* the BOT_*
    /// convention, proving the names are read from config and not hardcoded.
    fn custom_record_config() -> crate::orb_config::RecordConfig {
        crate::orb_config::RecordConfig {
            enabled: true,
            gpg_key_env: "MY_GPG_KEY".to_string(),
            gpg_trust_env: "MY_GPG_TRUST".to_string(),
            user_name_env: "MY_NAME".to_string(),
            user_email_env: "MY_EMAIL".to_string(),
            signing_key_env: "MY_SIGN_KEY".to_string(),
            push_ssh_fingerprint: String::new(),
            contexts: vec!["my-signing-context".to_string()],
        }
    }

    fn full_custom_env(k: &str) -> Option<String> {
        match k {
            "MY_GPG_KEY" => Some("key".to_string()),
            "MY_GPG_TRUST" => Some("trust".to_string()),
            "MY_NAME" => Some("Bot Name".to_string()),
            "MY_EMAIL" => Some("bot@example.com".to_string()),
            "MY_SIGN_KEY" => Some("DEADBEEF".to_string()),
            _ => None,
        }
    }

    #[test]
    fn read_record_env_reads_vars_named_in_config() {
        let env =
            read_record_env(&custom_record_config(), full_custom_env).expect("all vars present");
        assert_eq!(env.user_name, "Bot Name");
        assert_eq!(env.user_email, "bot@example.com");
        assert_eq!(env.sign_key, "DEADBEEF");
        assert_eq!(env.gpg_key_b64, "key");
        assert_eq!(env.gpg_trust, "trust");
    }

    // ── ambient_push_failure_message ────────────────────────────────────────

    /// The push-failure guidance must name the read-only-key cause and point at
    /// the recommended end-of-workflow push job, and append the underlying error
    /// for diagnosis — so a CI operator understands it's expected, not a bug.
    #[test]
    fn ambient_push_failure_message_explains_and_includes_error() {
        let msg = ambient_push_failure_message(&"marked as read only");
        assert!(msg.contains("read-only") || msg.to_lowercase().contains("read only"));
        assert!(
            msg.to_lowercase().contains("end-of-workflow push job"),
            "should point at the recommended setup"
        );
        assert!(
            msg.contains("marked as read only"),
            "should append the underlying error for diagnosis"
        );
    }

    // ── renovate_ignored_authors_reminder ───────────────────────────────────

    fn config_with_record(enabled: bool) -> crate::orb_config::OrbConfig {
        use crate::orb_config::{OrbConfig, RecordConfig};
        OrbConfig {
            record: Some(RecordConfig {
                enabled,
                user_email_env: "BOT_USER_EMAIL".to_string(),
                ..RecordConfig::default()
            }),
            ..OrbConfig::default()
        }
    }

    /// With auto-record on, the regeneration is committed onto every PR branch,
    /// Renovate's included, which freezes it unless the bot is in
    /// `gitIgnoredAuthors`. That holds with or without a `[post_merge_check]`,
    /// and the tool can't see the email, so it must say so.
    #[test]
    fn renovate_reminder_names_gitignoredauthors_and_the_email_variable() {
        let msg = renovate_ignored_authors_reminder(&config_with_record(true))
            .expect("reminder expected");
        assert!(msg.contains("gitIgnoredAuthors"), "{msg}");
        assert!(msg.contains("BOT_USER_EMAIL"), "{msg}");
        assert!(msg.contains("docs.renovatebot.com"), "{msg}");
    }

    #[test]
    fn renovate_reminder_is_silent_when_nothing_is_recorded() {
        assert!(renovate_ignored_authors_reminder(&config_with_record(false)).is_none());
        assert!(
            renovate_ignored_authors_reminder(&crate::orb_config::OrbConfig::default()).is_none()
        );
    }

    // ── post_merge_check_trigger_reminder ───────────────────────────────────

    /// A consumer who configures `[post_merge_check]` must be told, in the
    /// tool's own output (not only a doc they may never open), that CircleCI's
    /// "PR merged" trigger is a project setting they must configure
    /// themselves — with both real doc links, so it's actionable immediately.
    #[test]
    fn post_merge_check_trigger_reminder_names_prerequisite_and_links_docs() {
        let msg = post_merge_check_trigger_reminder();
        assert!(
            msg.to_lowercase().contains("pr merged"),
            "must name the CircleCI trigger event: {msg}"
        );
        assert!(
            msg.contains("circleci.com/docs/guides/orchestrate/github-trigger-event-options/"),
            "must link the trigger-configuration doc: {msg}"
        );
        assert!(
            msg.contains("circleci.com/docs/guides/orchestrate/pipelines/"),
            "must link the Config File Path doc: {msg}"
        );
    }

    // ── should_record_on_branch_allowing_main ───────────────────────────────

    #[test]
    fn record_on_regular_pr_branch() {
        let env = |k: &str| match k {
            "CIRCLE_BRANCH" => Some("feat/x".to_string()),
            _ => None,
        };
        assert!(should_record_on_branch_allowing_main(env, false));
    }

    #[test]
    fn no_record_on_main() {
        let env = |k: &str| match k {
            "CIRCLE_BRANCH" => Some("main".to_string()),
            _ => None,
        };
        assert!(!should_record_on_branch_allowing_main(env, false));
    }

    #[test]
    fn no_record_on_forked_pr() {
        let env = |k: &str| match k {
            "CIRCLE_BRANCH" => Some("pull/42".to_string()),
            "CIRCLE_PR_REPONAME" => Some("contributor-fork".to_string()),
            _ => None,
        };
        assert!(!should_record_on_branch_allowing_main(env, false));
    }

    #[test]
    fn no_record_when_branch_unset_locally() {
        assert!(!should_record_on_branch_allowing_main(|_| None, false));
    }

    #[test]
    fn record_on_main_when_allow_main_record_true() {
        // gen-circleci-orb#328: the relocated post-merge-regen chain runs on
        // main after switching branches — a narrow, explicit opt-in.
        let env = |k: &str| match k {
            "CIRCLE_BRANCH" => Some("main".to_string()),
            _ => None,
        };
        assert!(should_record_on_branch_allowing_main(env, true));
    }

    #[test]
    fn no_record_on_forked_pr_even_with_allow_main_record_true() {
        // allow_main_record only relaxes the main exclusion — forked-PR and
        // empty-branch exclusions stay unconditional.
        let env = |k: &str| match k {
            "CIRCLE_BRANCH" => Some("pull/42".to_string()),
            "CIRCLE_PR_REPONAME" => Some("contributor-fork".to_string()),
            _ => None,
        };
        assert!(!should_record_on_branch_allowing_main(env, true));
    }

    #[test]
    fn no_record_when_branch_unset_even_with_allow_main_record_true() {
        assert!(!should_record_on_branch_allowing_main(|_| None, true));
    }

    #[test]
    fn read_record_env_errors_on_missing_var() {
        let missing_name = |k: &str| {
            if k == "MY_NAME" {
                None
            } else {
                full_custom_env(k)
            }
        };
        let err = read_record_env(&custom_record_config(), missing_name)
            .unwrap_err()
            .to_string();
        assert!(err.contains("MY_NAME"), "unexpected: {err}");
    }

    // ── normalize_git_remote_url ────────────────────────────────────────────

    #[test]
    fn normalize_ssh_remote_to_https() {
        assert_eq!(
            normalize_git_remote_url("git@github.com:jerus-org/gen-circleci-orb.git"),
            "https://github.com/jerus-org/gen-circleci-orb"
        );
    }

    #[test]
    fn normalize_https_with_git_suffix() {
        assert_eq!(
            normalize_git_remote_url("https://github.com/jerus-org/gen-circleci-orb.git"),
            "https://github.com/jerus-org/gen-circleci-orb"
        );
    }

    #[test]
    fn normalize_https_without_git_suffix_unchanged() {
        assert_eq!(
            normalize_git_remote_url("https://github.com/jerus-org/gen-circleci-orb"),
            "https://github.com/jerus-org/gen-circleci-orb"
        );
    }

    #[test]
    fn normalize_ssh_non_github_host() {
        assert_eq!(
            normalize_git_remote_url("git@gitlab.com:myorg/myrepo.git"),
            "https://gitlab.com/myorg/myrepo"
        );
    }

    #[test]
    fn check_orb_dir_absent_is_ok() {
        let tmp = TempDir::new().unwrap();
        let orb_root = tmp.path().join("orb");
        let result = check_orb_dir(&orb_root);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn check_orb_dir_with_orb_yml_is_ok() {
        let tmp = TempDir::new().unwrap();
        let orb_root = tmp.path().join("orb");
        fs::create_dir_all(orb_root.join("src")).unwrap();
        fs::write(orb_root.join("src/@orb.yml"), "version: 2.1").unwrap();
        let result = check_orb_dir(&orb_root);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn check_orb_dir_empty_is_ok() {
        let tmp = TempDir::new().unwrap();
        let orb_root = tmp.path().join("orb");
        fs::create_dir_all(&orb_root).unwrap();
        let result = check_orb_dir(&orb_root);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn check_orb_dir_with_unrelated_content_errors() {
        let tmp = TempDir::new().unwrap();
        let orb_root = tmp.path().join("src");
        fs::create_dir_all(&orb_root).unwrap();
        fs::write(orb_root.join("main.rs"), "fn main() {}").unwrap();
        let result = check_orb_dir(&orb_root);
        assert!(
            result.is_err(),
            "should error when unrelated content present"
        );
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("does not appear to contain a CircleCI orb"),
            "unexpected error message: {msg}"
        );
    }

    // ── Phase 5: config path resolution ────────────────────────────────────

    #[test]
    fn config_path_defaults_to_output_dir() {
        let tmp = TempDir::new().unwrap();
        let output = tmp.path();
        let resolved = resolve_config_path(None, output);
        assert_eq!(resolved, output.join("gen-circleci-orb.toml"));
    }

    #[test]
    fn config_path_uses_explicit_when_provided() {
        let tmp = TempDir::new().unwrap();
        let output = tmp.path();
        let explicit = PathBuf::from("/custom/path/config.toml");
        let resolved = resolve_config_path(Some(&explicit), output);
        assert_eq!(resolved, explicit);
    }

    // ── resolve_orb_opts: config fallbacks for required fields ─────────────

    #[test]
    fn resolve_binary_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let config = OrbConfig::default();
        let binary = resolve_binary(Some("mytool"), &config).unwrap();
        assert_eq!(binary, "mytool");
    }

    /// `[orb] binary = ""` is a key the user has not filled in, not a binary
    /// named "". It must fail the same way an absent key does.
    #[test]
    fn resolve_binary_rejects_empty_values() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let blank_config = OrbConfig {
            orb: Some(OrbSection {
                binary: Some(String::new()),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert!(
            resolve_binary(None, &blank_config).is_err(),
            "an empty configured binary must not resolve"
        );
        assert!(
            resolve_binary(Some(""), &OrbConfig::default()).is_err(),
            "an empty --binary must not resolve"
        );
        // A blank flag still falls back to a real configured value.
        let config = OrbConfig {
            orb: Some(OrbSection {
                binary: Some("mytool".to_string()),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(resolve_binary(Some(""), &config).unwrap(), "mytool");
    }

    #[test]
    fn resolve_binary_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                binary: Some("config-tool".to_string()),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let binary = resolve_binary(None, &config).unwrap();
        assert_eq!(binary, "config-tool");
    }

    #[test]
    fn resolve_binary_errors_when_neither_provided() {
        use crate::orb_config::OrbConfig;
        let result = resolve_binary(None, &OrbConfig::default());
        assert!(
            result.is_err(),
            "must error when no binary in CLI or config"
        );
        assert!(result.unwrap_err().to_string().contains("binary"));
    }

    // ── #254: which binary gets introspected ───────────────────────────────

    fn built(root: &std::path::Path, profile: &str, name: &str) -> std::path::PathBuf {
        let dir = root.join("target").join(profile);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        path
    }

    #[test]
    fn a_locally_built_binary_is_found() {
        let root = tempfile::tempdir().unwrap();
        let path = built(root.path(), "debug", "mytool");
        assert_eq!(workspace_binary(root.path(), "mytool"), Some(path));
    }

    /// Nothing built is the CI case: there is no `target/` there, and the
    /// freshly built binary is already first on PATH.
    #[test]
    fn no_build_means_no_workspace_binary() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(workspace_binary(root.path(), "mytool"), None);
    }

    /// With both profiles present the newer wins — a developer who just ran
    /// `cargo build --release` means that one.
    #[test]
    fn the_newer_profile_wins() {
        let root = tempfile::tempdir().unwrap();
        built(root.path(), "debug", "mytool");
        std::thread::sleep(std::time::Duration::from_millis(20));
        let release = built(root.path(), "release", "mytool");
        assert_eq!(workspace_binary(root.path(), "mytool"), Some(release));
    }

    #[test]
    fn a_bare_name_resolves_to_the_local_build() {
        let root = tempfile::tempdir().unwrap();
        let path = built(root.path(), "debug", "mytool");
        assert_eq!(
            introspection_target(root.path(), "mytool"),
            path.display().to_string()
        );
    }

    #[test]
    fn a_bare_name_falls_back_to_path_when_nothing_is_built() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(introspection_target(root.path(), "mytool"), "mytool");
    }

    /// A value that already names a path is an explicit instruction and is never
    /// reinterpreted under `target/`.
    ///
    /// The fixture is deliberately awkward: a *relative* path that also exists
    /// beneath a profile directory. An explicit path pointing somewhere the
    /// workspace does not have would pass whether or not the guard exists —
    /// `workspace_binary` would look for it under `target/<profile>/` and find
    /// nothing — so only this shape can tell the two apart.
    #[test]
    fn an_explicit_path_is_never_reinterpreted_under_target() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("target/debug/bin");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("mytool"), "#!/bin/sh\n").unwrap();

        assert_eq!(
            introspection_target(root.path(), "bin/mytool"),
            "bin/mytool",
            "an explicit relative path must not resolve to target/debug/bin/mytool"
        );
    }

    #[test]
    fn resolve_namespaces_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let ns = resolve_namespaces(&["my-org".to_string()], &OrbConfig::default()).unwrap();
        assert_eq!(ns, vec!["my-org".to_string()]);
    }

    #[test]
    fn resolve_namespaces_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                namespaces: Some(vec!["cfg-org".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let ns = resolve_namespaces(&[], &config).unwrap();
        assert_eq!(ns, vec!["cfg-org".to_string()]);
    }

    #[test]
    fn resolve_namespaces_errors_when_neither_provided() {
        use crate::orb_config::OrbConfig;
        let result = resolve_namespaces(&[], &OrbConfig::default());
        assert!(
            result.is_err(),
            "must error when no namespaces in CLI or config"
        );
        assert!(result.unwrap_err().to_string().contains("namespace"));
    }

    #[test]
    fn resolve_orb_dir_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let dir = resolve_orb_dir(Some("custom-orb"), &OrbConfig::default());
        assert_eq!(dir, "custom-orb");
    }

    #[test]
    fn resolve_orb_dir_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                orb_dir: "src/orb".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let dir = resolve_orb_dir(None, &config);
        assert_eq!(dir, "src/orb");
    }

    #[test]
    fn resolve_orb_dir_defaults_to_orb_when_nothing_provided() {
        use crate::orb_config::OrbConfig;
        let dir = resolve_orb_dir(None, &OrbConfig::default());
        assert_eq!(dir, "orb");
    }

    // ── resolve_install_method ─────────────────────────────────────────────

    #[test]
    fn resolve_install_method_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let result = resolve_install_method(Some(&InstallMethod::Apt), &OrbConfig::default());
        assert!(matches!(result, InstallMethod::Apt));
    }

    #[test]
    fn resolve_install_method_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                install_method: "apt".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_install_method(None, &config);
        assert!(
            matches!(result, InstallMethod::Apt),
            "expected Apt from config, got {result:?}"
        );
    }

    #[test]
    fn resolve_install_method_cli_overrides_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                install_method: "apt".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_install_method(Some(&InstallMethod::Binstall), &config);
        assert!(matches!(result, InstallMethod::Binstall));
    }

    #[test]
    fn resolve_install_method_local_from_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                install_method: "local".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_install_method(None, &config);
        assert!(matches!(result, InstallMethod::Local));
    }

    #[test]
    fn resolve_install_method_defaults_to_binstall() {
        use crate::orb_config::OrbConfig;
        let result = resolve_install_method(None, &OrbConfig::default());
        assert!(matches!(result, InstallMethod::Binstall));
    }

    // ── resolve_builder_image ──────────────────────────────────────────────

    #[test]
    fn resolve_builder_image_defaults_to_rust_trixie() {
        use crate::orb_config::OrbConfig;
        assert_eq!(
            resolve_builder_image(None, &OrbConfig::default()),
            DEFAULT_BUILDER_IMAGE
        );
    }

    #[test]
    fn resolve_builder_image_uses_config_pinned_digest() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let pinned = "rust:1-slim-trixie@sha256:abc123";
        let config = OrbConfig {
            orb: Some(OrbSection {
                builder_image: pinned.to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(resolve_builder_image(None, &config), pinned);
    }

    // ── resolve_base_image ─────────────────────────────────────────────────

    #[test]
    fn resolve_base_image_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let result = resolve_base_image(Some("ubuntu:22.04"), &OrbConfig::default());
        assert_eq!(result, "ubuntu:22.04");
    }

    #[test]
    fn resolve_base_image_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                base_image: "ubuntu:22.04".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_base_image(None, &config);
        assert_eq!(result, "ubuntu:22.04");
    }

    #[test]
    fn resolve_base_image_cli_overrides_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                base_image: "ubuntu:22.04".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_base_image(Some("alpine:3.19"), &config);
        assert_eq!(result, "alpine:3.19");
    }

    #[test]
    fn resolve_base_image_defaults_to_debian() {
        use crate::orb_config::OrbConfig;
        let result = resolve_base_image(None, &OrbConfig::default());
        assert_eq!(result, DEFAULT_BASE_IMAGE);
    }

    // ── resolve_circleci_cli_version ───────────────────────────────────────

    fn sub(
        name: &str,
        children: Vec<help_parser::types::SubCommand>,
    ) -> help_parser::types::SubCommand {
        help_parser::types::SubCommand {
            name: name.to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: children.is_empty(),
            parameters: vec![],
            subcommands: children,
        }
    }

    fn cli_with(subs: Vec<help_parser::types::SubCommand>) -> help_parser::types::CliDefinition {
        help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: subs,
        }
    }

    #[test]
    fn circleci_cli_intrinsic_when_binary_has_ensure_orb_registered() {
        use crate::orb_config::OrbConfig;
        let cli = cli_with(vec![
            sub("generate", vec![]),
            sub("ensure-orb-registered", vec![]),
        ]);
        assert_eq!(
            resolve_circleci_cli_version(None, &OrbConfig::default(), &cli),
            Some(DEFAULT_CIRCLECI_CLI_VERSION.to_string()),
        );
    }

    #[test]
    fn circleci_cli_survives_config_version_deletion() {
        // The regression guard: a binary that needs the CLI still gets it (at the
        // default) even with no configured version — presence is never gated on a
        // deletable config value.
        use crate::orb_config::OrbConfig;
        let cli = cli_with(vec![sub("ensure-orb-registered", vec![])]);
        assert_eq!(
            resolve_circleci_cli_version(None, &OrbConfig::default(), &cli),
            Some(DEFAULT_CIRCLECI_CLI_VERSION.to_string()),
        );
    }

    #[test]
    fn circleci_cli_config_version_overrides_default() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let cli = cli_with(vec![sub("ensure-orb-registered", vec![])]);
        let config = OrbConfig {
            orb: Some(OrbSection {
                circleci_cli_version: Some("0.1.40000".to_string()),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(
            resolve_circleci_cli_version(None, &config, &cli),
            Some("0.1.40000".to_string()),
        );
    }

    #[test]
    fn circleci_cli_flag_overrides_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let cli = cli_with(vec![sub("ensure-orb-registered", vec![])]);
        let config = OrbConfig {
            orb: Some(OrbSection {
                circleci_cli_version: Some("0.1.30000".to_string()),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(
            resolve_circleci_cli_version(Some("0.1.40000"), &config, &cli),
            Some("0.1.40000".to_string()),
        );
    }

    #[test]
    fn circleci_cli_opt_in_via_config_without_subcommand() {
        // A consumer whose own binary calls circleci can opt in by setting a version,
        // even without a known circleci-using subcommand.
        use crate::orb_config::{OrbConfig, OrbSection};
        let cli = cli_with(vec![sub("build", vec![])]);
        let config = OrbConfig {
            orb: Some(OrbSection {
                circleci_cli_version: Some("0.1.40000".to_string()),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(
            resolve_circleci_cli_version(None, &config, &cli),
            Some("0.1.40000".to_string()),
        );
    }

    #[test]
    fn circleci_cli_absent_when_no_need_and_no_config() {
        use crate::orb_config::OrbConfig;
        let cli = cli_with(vec![sub("build", vec![]), sub("generate", vec![])]);
        assert_eq!(
            resolve_circleci_cli_version(None, &OrbConfig::default(), &cli),
            None,
        );
    }

    #[test]
    fn binary_uses_circleci_cli_detects_nested_subcommand() {
        // Extensible + recursive: a circleci-using subcommand nested under a parent
        // is still detected.
        let cli = cli_with(vec![sub("orb", vec![sub("ensure-orb-registered", vec![])])]);
        assert!(binary_uses_circleci_cli(&cli));
        let none = cli_with(vec![sub("orb", vec![sub("info", vec![])])]);
        assert!(!binary_uses_circleci_cli(&none));
    }

    // ── resolve_apt_packages ───────────────────────────────────────────────

    #[test]
    fn resolve_apt_packages_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let cli = vec!["libssl-dev".to_string(), "pkg-config".to_string()];
        let result = resolve_apt_packages(&cli, &OrbConfig::default());
        assert_eq!(result, vec!["libssl-dev", "pkg-config"]);
    }

    #[test]
    fn resolve_apt_packages_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                apt_packages: Some(vec!["libssl-dev".to_string(), "pkg-config".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_apt_packages(&[], &config);
        assert_eq!(result, vec!["libssl-dev", "pkg-config"]);
    }

    #[test]
    fn resolve_apt_packages_cli_overrides_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                apt_packages: Some(vec!["libssl-dev".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_apt_packages(&["cmake".to_string()], &config);
        assert_eq!(result, vec!["cmake"]);
    }

    #[test]
    fn resolve_apt_packages_defaults_to_empty() {
        use crate::orb_config::OrbConfig;
        let result = resolve_apt_packages(&[], &OrbConfig::default());
        assert!(result.is_empty());
    }

    // ── resolve_cargo_tools ────────────────────────────────────────────────

    #[test]
    fn resolve_cargo_tools_uses_cli_when_provided() {
        use crate::orb_config::OrbConfig;
        let cli = vec!["cargo-audit".to_string(), "cargo-deny".to_string()];
        let result = resolve_cargo_tools(&cli, &OrbConfig::default());
        assert_eq!(result, vec!["cargo-audit", "cargo-deny"]);
    }

    #[test]
    fn resolve_cargo_tools_falls_back_to_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                cargo_tools: Some(vec!["cargo-audit".to_string(), "cargo-deny".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_cargo_tools(&[], &config);
        assert_eq!(result, vec!["cargo-audit", "cargo-deny"]);
    }

    #[test]
    fn resolve_cargo_tools_cli_overrides_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                cargo_tools: Some(vec!["cargo-audit".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_cargo_tools(&["cargo-deny".to_string()], &config);
        assert_eq!(result, vec!["cargo-deny"]);
    }

    #[test]
    fn resolve_cargo_tools_defaults_to_empty() {
        use crate::orb_config::OrbConfig;
        assert!(resolve_cargo_tools(&[], &OrbConfig::default()).is_empty());
    }

    // ── validate_package ───────────────────────────────────────────────────

    fn config_with_package(package: Option<&str>) -> crate::orb_config::OrbConfig {
        use crate::orb_config::OrbSection;
        crate::orb_config::OrbConfig {
            orb: Some(OrbSection {
                package: package.map(str::to_string),
                ..OrbSection::default()
            }),
            ..crate::orb_config::OrbConfig::default()
        }
    }

    #[test]
    fn validate_package_unset_or_empty_is_none() {
        for p in [None, Some("")] {
            let got = validate_package(&config_with_package(p), "b", &InstallMethod::Binstall);
            assert_eq!(got.unwrap(), None, "package {p:?}");
        }
    }

    #[test]
    fn validate_package_returns_a_distinct_package() {
        let got = validate_package(
            &config_with_package(Some("p")),
            "b",
            &InstallMethod::Binstall,
        );
        assert_eq!(got.unwrap(), Some("p".to_string()));
    }

    #[test]
    fn validate_package_equal_to_binary_collapses_to_none() {
        let got = validate_package(&config_with_package(Some("b")), "b", &InstallMethod::Apt);
        assert_eq!(got.unwrap(), None);
    }

    #[test]
    fn validate_package_rejects_an_invalid_crate_name() {
        for bad in ["a b", "p;rm -rf /", "-p", "p/q", "$(x)"] {
            let got = validate_package(
                &config_with_package(Some(bad)),
                "b",
                &InstallMethod::Binstall,
            );
            assert!(got.is_err(), "{bad:?} must be rejected");
        }
    }

    #[test]
    fn validate_package_rejected_for_non_binstall_methods() {
        for method in [InstallMethod::Apt, InstallMethod::Local] {
            let err = validate_package(&config_with_package(Some("p")), "b", &method)
                .unwrap_err()
                .to_string();
            assert!(err.contains("binstall"), "{err}");
        }
    }

    // ── resolve_crate_wait ─────────────────────────────────────────────────

    #[test]
    fn resolve_crate_wait_defaults_when_unset() {
        use crate::orb_config::OrbConfig;
        use crate::orb_generator::render::CrateWait;
        assert_eq!(
            resolve_crate_wait(&OrbConfig::default()),
            CrateWait::default()
        );
    }

    #[test]
    fn resolve_crate_wait_uses_config_values() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_attempts: 10,
                crate_wait_seconds: 30,
                crate_wait_max_seconds: 120,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&config);
        assert_eq!(wait.attempts, 10);
        assert_eq!(wait.seconds, 30);
        assert_eq!(wait.max_seconds, 120);
    }

    /// Zero attempts is not a gate at all, and zero seconds is a busy-loop.
    /// Both are floored at one rather than silently replaced by the default:
    /// the value is now written in the consumer's config, so it is a stated
    /// choice rather than an absent one.
    #[test]
    fn resolve_crate_wait_floors_zero_at_one() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_attempts: 0,
                crate_wait_seconds: 0,
                crate_wait_max_seconds: 0,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&config);
        assert_eq!(wait.attempts, 1);
        assert_eq!(wait.seconds, 1);
        assert_eq!(wait.max_seconds, 1, "the cap is never below the first wait");
    }

    /// The cap on the waits can never sit below the first wait, or the
    /// doubling would shrink.
    #[test]
    fn resolve_crate_wait_raises_a_cap_below_the_first_wait() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_seconds: 60,
                crate_wait_max_seconds: 10,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&config);
        assert_eq!((wait.seconds, wait.max_seconds), (60, 60));
    }

    /// One wait prints nothing, and CircleCI ends a step silent for ten
    /// minutes, so a single wait is capped well inside that.
    #[test]
    fn resolve_crate_wait_caps_one_wait() {
        use crate::orb_config::{OrbConfig, OrbSection, MAX_CRATE_WAIT_INTERVAL_SECONDS};
        let config = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_seconds: 100_000,
                crate_wait_max_seconds: 100_000,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&config);
        assert_eq!(wait.seconds, MAX_CRATE_WAIT_INTERVAL_SECONDS);
        assert_eq!(wait.max_seconds, MAX_CRATE_WAIT_INTERVAL_SECONDS);
    }

    /// A window long enough to outlast the CircleCI job timeout is not a
    /// window, it is a hang. Keep the most attempts that fit under the ceiling
    /// and say so.
    #[test]
    fn resolve_crate_wait_clamps_the_total_window() {
        use crate::orb_config::{
            crate_wait_window_seconds, OrbConfig, OrbSection, MAX_CRATE_WAIT_WINDOW_SECONDS,
        };
        let config = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_attempts: 100_000,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&config);
        let window = |attempts| crate_wait_window_seconds(attempts, wait.seconds, wait.max_seconds);
        let ceiling = u64::from(MAX_CRATE_WAIT_WINDOW_SECONDS);
        assert!(window(wait.attempts) <= ceiling, "{wait:?}");
        assert!(
            window(wait.attempts + 1) > ceiling,
            "must keep the most attempts that fit: {wait:?}"
        );
    }

    /// An explicit `crate_wait_attempts = 40` was the default of earlier
    /// releases, so every saved config carries it. At the new doubling it is
    /// over the ceiling, and is trimmed to exactly the new default window
    /// rather than left to hang.
    #[test]
    fn resolve_crate_wait_trims_the_old_default_of_forty_attempts() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_attempts: 40,
                crate_wait_seconds: 15,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(
            resolve_crate_wait(&config),
            orb_generator::render::CrateWait::default()
        );
    }

    /// The two settings resolve independently. Configuring one and leaving the
    /// other unset must give: the configured value for the one, the default for
    /// the other — and in particular must not drag the configured one back to
    /// its default. Checked both ways round.
    #[test]
    fn resolve_crate_wait_settings_are_independent() {
        use crate::orb_config::{OrbConfig, OrbSection};
        use crate::orb_generator::render::CrateWait;
        let default = CrateWait::default();

        // seconds configured, attempts left unset
        let seconds_only = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_seconds: 10,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&seconds_only);
        assert_eq!(wait.seconds, 10, "the configured value must survive");
        assert_eq!(
            wait.attempts, default.attempts,
            "the unset setting must take its default"
        );

        // attempts configured, seconds left unset
        let attempts_only = OrbConfig {
            orb: Some(OrbSection {
                crate_wait_attempts: 10,
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let wait = resolve_crate_wait(&attempts_only);
        assert_eq!(wait.attempts, 10, "the configured value must survive");
        assert_eq!(
            wait.seconds, default.seconds,
            "the unset setting must take its default"
        );
    }

    // ── ensure_cargo_tools_supported ───────────────────────────────────────

    #[test]
    fn cargo_tools_allowed_with_binstall() {
        let tools = vec!["cargo-audit".to_string()];
        let result = ensure_cargo_tools_supported(&InstallMethod::Binstall, &tools);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn cargo_tools_rejected_with_apt_or_local() {
        let tools = vec!["cargo-audit".to_string()];
        let err = ensure_cargo_tools_supported(&InstallMethod::Apt, &tools).unwrap_err();
        assert!(err.to_string().contains("binstall"), "got: {err}");
        assert!(ensure_cargo_tools_supported(&InstallMethod::Local, &tools).is_err());
    }

    #[test]
    fn no_cargo_tools_is_fine_with_any_method() {
        let result = ensure_cargo_tools_supported(&InstallMethod::Apt, &[]);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
        let result = ensure_cargo_tools_supported(&InstallMethod::Local, &[]);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    // ── validate_cargo_tool_entries ─────────────────────────────────────────

    // ── rustup_components ───────────────────────────────────────────────────

    #[test]
    fn resolve_rustup_components_reads_config_and_defaults_to_empty() {
        use crate::orb_config::{OrbConfig, OrbSection};
        assert!(resolve_rustup_components(&OrbConfig::default()).is_empty());
        let config = OrbConfig {
            orb: Some(OrbSection {
                rustup_components: Some(vec!["llvm-tools-preview".to_string()]),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(
            resolve_rustup_components(&config),
            vec!["llvm-tools-preview"]
        );
    }

    #[test]
    fn rustup_components_are_rejected_with_the_apt_method_only() {
        let c = vec!["rust-src".to_string()];
        assert!(ensure_rustup_components_supported(&InstallMethod::Apt, &c).is_err());
        assert!(ensure_rustup_components_supported(&InstallMethod::Binstall, &c).is_ok());
        assert!(ensure_rustup_components_supported(&InstallMethod::Local, &c).is_ok());
        assert!(ensure_rustup_components_supported(&InstallMethod::Apt, &[]).is_ok());
    }

    #[test]
    fn rustup_components_are_rejected_on_a_default_base_image_without_rustup() {
        let c = vec!["llvm-tools-preview".to_string()];
        let err = ensure_rustup_base_image(DEFAULT_BASE_IMAGE, &c)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("base_image"),
            "error should name base_image: {err}"
        );
        assert!(ensure_rustup_base_image(MCP_DEFAULT_BASE_IMAGE, &c).is_ok());
        assert!(ensure_rustup_base_image("rust:1-slim-trixie", &c).is_ok());
        assert!(ensure_rustup_base_image(DEFAULT_BASE_IMAGE, &[]).is_ok());
    }

    #[test]
    fn validate_rustup_components_sorts_and_dedups() {
        let got = validate_rustup_components(&[
            "rust-src".to_string(),
            "llvm-tools-preview".to_string(),
            "rust-src".to_string(),
        ])
        .unwrap();
        assert_eq!(got, vec!["llvm-tools-preview", "rust-src"]);
    }

    #[test]
    fn validate_rustup_components_rejects_shell_metacharacters_and_empties() {
        for bad in [
            "",
            "rust src",
            "a;rm -rf /",
            "x$(y)",
            "a&&b",
            "-h",
            "--toolchain=nightly",
            ".hidden",
            "_x",
        ] {
            assert!(
                validate_rustup_components(&[bad.to_string()]).is_err(),
                "{bad:?} should be rejected"
            );
        }
    }

    #[test]
    fn validate_cargo_tool_entries_accepts_plain_and_split_forms() {
        let tools = vec!["cargo-audit".to_string(), "rsign2:rsign".to_string()];
        let parsed = validate_cargo_tool_entries(&tools, "mytool").unwrap();
        assert_eq!(
            parsed,
            vec![
                ("cargo-audit".to_string(), "cargo-audit".to_string(), None),
                ("rsign2".to_string(), "rsign".to_string(), None),
            ]
        );
    }

    #[test]
    fn validate_cargo_tool_entries_accepts_version_pins() {
        let tools = vec![
            "cargo-audit@0.21.0".to_string(),
            "rsign2:rsign@2.1.0".to_string(),
        ];
        let parsed = validate_cargo_tool_entries(&tools, "mytool").unwrap();
        assert_eq!(
            parsed,
            vec![
                (
                    "cargo-audit".to_string(),
                    "cargo-audit".to_string(),
                    Some("0.21.0".to_string())
                ),
                (
                    "rsign2".to_string(),
                    "rsign".to_string(),
                    Some("2.1.0".to_string())
                ),
            ]
        );
    }

    #[test]
    fn validate_cargo_tool_entries_rejects_same_crate_different_versions() {
        // Pinning two different versions of the same crate under different
        // aliases is still one crate producing one binary — a version
        // difference doesn't change that.
        let tools = vec![
            "rsign2:rsign@1.0.0".to_string(),
            "rsign2:foo@2.0.0".to_string(),
        ];
        let err = validate_cargo_tool_entries(&tools, "mytool").unwrap_err();
        assert!(err.to_string().contains("rsign2"), "got: {err}");
    }

    #[test]
    fn validate_cargo_tool_entries_rejects_malformed_entries() {
        for bad in ["a:b:c", ":rsign", "rsign2:", ""] {
            let err = validate_cargo_tool_entries(&[bad.to_string()], "mytool");
            assert!(err.is_err(), "expected error for entry {bad:?}");
        }
    }

    #[test]
    fn validate_cargo_tool_entries_reports_every_bad_entry_not_just_the_first() {
        let tools = vec!["a:b:c".to_string(), "rsign2:".to_string()];
        let err = validate_cargo_tool_entries(&tools, "mytool").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("a:b:c"), "got: {msg}");
        assert!(msg.contains("rsign2:"), "got: {msg}");
    }

    #[test]
    fn validate_cargo_tool_entries_rejects_binary_collision_between_entries() {
        let tools = vec!["foo:tool".to_string(), "bar:tool".to_string()];
        let err = validate_cargo_tool_entries(&tools, "mytool").unwrap_err();
        // "tool" alone is a substring of both "cargo_tools" (the boilerplate
        // text) and "mytool" (own_binary) — assert on the second entry itself
        // so this only passes when *that* collision is what's reported.
        assert!(err.to_string().contains("bar:tool"), "got: {err}");
    }

    #[test]
    fn validate_cargo_tool_entries_rejects_binary_collision_with_own_binary() {
        let tools = vec!["evilcrate:mytool".to_string()];
        let err = validate_cargo_tool_entries(&tools, "mytool").unwrap_err();
        assert!(err.to_string().contains("mytool"), "got: {err}");
    }

    #[test]
    fn validate_cargo_tool_entries_rejects_binary_named_circleci() {
        // render_runtime_stage unconditionally appends the CLI_COPY line when
        // circleci_cli_version is set, overwriting anything already copied to
        // /usr/local/bin/circleci — so this name is always reserved, not just
        // when this particular run wraps the CLI.
        let tools = vec!["evilcrate:circleci".to_string()];
        let err = validate_cargo_tool_entries(&tools, "mytool").unwrap_err();
        assert!(err.to_string().contains("circleci"), "got: {err}");
    }

    #[test]
    fn validate_cargo_tool_entries_rejects_same_crate_under_different_binary_aliases() {
        // Distinct binary names don't collide, but the crate rsign2 only ever
        // produces one binary (rsign) — the "foo" alias would COPY a path
        // cargo binstall never wrote.
        let tools = vec!["rsign2:rsign".to_string(), "rsign2:foo".to_string()];
        let err = validate_cargo_tool_entries(&tools, "mytool").unwrap_err();
        assert!(err.to_string().contains("rsign2"), "got: {err}");
    }

    // ── validate_param_overrides ─────────────────────────────────────────────

    use help_parser::types::ParamType;
    use indexmap::IndexMap;

    fn param(
        long_name: &str,
        param_type: help_parser::types::ParamType,
    ) -> help_parser::types::Parameter {
        help_parser::types::Parameter {
            long_name: long_name.to_string(),
            param_type,
            description: format!("{long_name} param."),
            ..Default::default()
        }
    }

    fn cli_with_params(
        sub_name: &str,
        params: Vec<help_parser::types::Parameter>,
    ) -> help_parser::types::CliDefinition {
        help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![help_parser::types::SubCommand {
                name: sub_name.to_string(),
                description: String::new(),
                short_about: String::new(),
                is_leaf: true,
                parameters: params,
                subcommands: vec![],
            }],
        }
    }

    fn config_with_override(
        sub_name: &str,
        param_name: &str,
        default: &str,
    ) -> crate::orb_config::OrbConfig {
        use crate::orb_config::{OrbConfig, ParamOverride, SubcommandConfig};
        let mut overrides = IndexMap::new();
        overrides.insert(
            param_name.to_string(),
            ParamOverride {
                default: Some(default.to_string()),
                orb_name: None,
                workspace_sourced: None,
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            sub_name.to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..SubcommandConfig::default()
            },
        );
        OrbConfig {
            subcommand: Some(subcommands),
            ..OrbConfig::default()
        }
    }

    #[test]
    fn validate_param_overrides_accepts_a_valid_integer_default() {
        let cli = cli_with_params("release", vec![param("retries", ParamType::Integer)]);
        let config = config_with_override("release", "retries", "3");
        let result = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_param_overrides_accepts_a_valid_boolean_default() {
        let cli = cli_with_params("wire_ci", vec![param("check", ParamType::Boolean)]);
        let config = config_with_override("wire_ci", "check", "true");
        let result = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_param_overrides_rejects_an_unparseable_integer_default() {
        let cli = cli_with_params("release", vec![param("retries", ParamType::Integer)]);
        let config = config_with_override("release", "retries", "3.5");
        let err = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("release"), "got: {msg}");
        assert!(msg.contains("retries"), "got: {msg}");
        assert!(msg.contains("3.5"), "got: {msg}");
    }

    #[test]
    fn validate_param_overrides_rejects_a_non_true_false_boolean_default() {
        let cli = cli_with_params("wire_ci", vec![param("check", ParamType::Boolean)]);
        let config = config_with_override("wire_ci", "check", "True");
        let err = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("wire_ci"), "got: {msg}");
        assert!(msg.contains("check"), "got: {msg}");
    }

    #[test]
    fn validate_param_overrides_ignores_a_string_param_default() {
        // No declared type to violate — any string is a valid string default.
        let cli = cli_with_params("generate", vec![param("orb_path", ParamType::String)]);
        let config = config_with_override("generate", "orb_path", "custom/@orb.yml");
        let result = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_param_overrides_accepts_a_declared_enum_value() {
        let cli = cli_with_params(
            "release",
            vec![param(
                "log_level",
                ParamType::Enum(vec!["default".to_string(), "verbose".to_string()]),
            )],
        );
        let config = config_with_override("release", "log_level", "verbose");
        let result = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_param_overrides_rejects_a_value_outside_the_declared_enum() {
        let cli = cli_with_params(
            "release",
            vec![param(
                "log_level",
                ParamType::Enum(vec!["default".to_string(), "verbose".to_string()]),
            )],
        );
        let config = config_with_override("release", "log_level", "bogus");
        let err = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("log_level"), "got: {msg}");
        assert!(msg.contains("bogus"), "got: {msg}");
    }

    #[test]
    fn validate_param_overrides_ignores_an_override_for_an_unknown_param() {
        // Not this validation's job to catch a stale override left behind
        // after a CLI param was removed — render_job already treats an
        // unmatched override name as a no-op, unchanged by this check.
        let cli = cli_with_params("release", vec![param("retries", ParamType::Integer)]);
        let config = config_with_override("release", "does_not_exist", "3.5");
        let result = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    /// gen-circleci-orb#418: `a.release` and `b.release` collide on the bare
    /// leaf name `release`, so `compute_effective_names` qualifies BOTH to
    /// `a_release`/`b_release` — neither keeps the bare name. A
    /// `[subcommand.release.param.retries]` override therefore names nothing
    /// real and must be a no-op (same as an override for a since-removed
    /// param), never ambiguously applied to whichever occurrence a bare-name
    /// search happens to find first.
    #[test]
    fn validate_param_overrides_treats_a_qualified_away_bare_name_as_a_no_op() {
        let leaf = |retries_type: ParamType| help_parser::types::SubCommand {
            name: "release".to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: true,
            parameters: vec![param("retries", retries_type)],
            subcommands: vec![],
        };
        let group = |name: &str, retries_type: ParamType| help_parser::types::SubCommand {
            name: name.to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: false,
            parameters: vec![],
            subcommands: vec![leaf(retries_type)],
        };
        let cli = help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![
                group("a", ParamType::Integer),
                group("b", ParamType::String),
            ],
        };
        let config = config_with_override("release", "retries", "abc");
        let effective_names = orb_generator::render::compute_effective_names(&cli, None);
        let result = validate_param_overrides(&cli, &config, &effective_names);
        assert!(
            result.is_ok(),
            "bare 'release' no longer names either occurrence once both are \
             qualified, so the override must no-op, not spuriously validate \
             against a.release's Integer 'retries': {result:?}"
        );
    }

    /// Code review on gen-circleci-orb#418's PR: `compute_effective_names`
    /// skips a WHOLE interactive group's subtree (`collect_leaf_paths`
    /// `continue`s before recursing), so a leaf nested under an interactive
    /// group never gets an `effective_names` entry at all — even though it
    /// shares a bare name with a real, rendered leaf elsewhere.
    /// `find_subcommand_by_effective_name` must skip that leaf too (no entry
    /// in the map = never matches), not fall back to matching it by its bare
    /// name just because a depth-first search reaches it before the real
    /// leaf sitting later in the tree.
    #[test]
    fn validate_param_overrides_skips_a_leaf_under_an_interactive_group() {
        use crate::orb_config::{OrbConfig, ParamOverride, SubcommandConfig};

        let excluded_nested = help_parser::types::SubCommand {
            name: "release".to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: true,
            parameters: vec![param("retries", ParamType::Integer)],
            subcommands: vec![],
        };
        let real_root = help_parser::types::SubCommand {
            name: "release".to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: true,
            parameters: vec![param("retries", ParamType::String)],
            subcommands: vec![],
        };
        let cli = help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![
                // The interactive group comes FIRST, so a depth-first search
                // reaches its excluded nested "release" before the real root
                // one — required to actually exercise the fallback bug
                // rather than incidentally matching the real leaf first.
                help_parser::types::SubCommand {
                    name: "ci".to_string(),
                    description: String::new(),
                    short_about: String::new(),
                    is_leaf: false,
                    parameters: vec![],
                    subcommands: vec![excluded_nested],
                },
                real_root,
            ],
        };

        let mut overrides = IndexMap::new();
        overrides.insert(
            "retries".to_string(),
            ParamOverride {
                default: Some("abc".to_string()),
                orb_name: None,
                workspace_sourced: None,
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            "ci".to_string(),
            SubcommandConfig {
                interactive: Some(true),
                ..SubcommandConfig::default()
            },
        );
        subcommands.insert(
            "release".to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..SubcommandConfig::default()
            },
        );
        let config = OrbConfig {
            subcommand: Some(subcommands),
            ..OrbConfig::default()
        };

        let effective_names = orb_generator::render::compute_effective_names(&cli, Some(&config));
        let result = validate_param_overrides(&cli, &config, &effective_names);
        assert!(
            result.is_ok(),
            "'abc' is a valid String default for the real root release's \
             'retries' — the override must resolve there, not spuriously \
             fail against the excluded ci.release's Integer 'retries': \
             {result:?}"
        );
    }

    #[test]
    fn validate_param_overrides_finds_a_param_on_a_nested_subcommand() {
        let nested = help_parser::types::SubCommand {
            name: "release".to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: true,
            parameters: vec![param("retries", ParamType::Integer)],
            subcommands: vec![],
        };
        let cli = help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![help_parser::types::SubCommand {
                name: "ci".to_string(),
                description: String::new(),
                short_about: String::new(),
                is_leaf: false,
                parameters: vec![],
                subcommands: vec![nested],
            }],
        };
        let config = config_with_override("release", "retries", "not-a-number");
        let err = validate_param_overrides(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        assert!(err.to_string().contains("retries"), "got: {err}");
    }

    // ── validate_param_key_collisions ───────────────────────────────────────

    #[test]
    fn validate_param_key_collisions_rejects_a_renamed_param_colliding_with_a_real_one() {
        // Restricted `--name` on `generate` auto-renames to `generate_name`,
        // which collides with an unrelated, genuinely-named `--generate-name`
        // flag (long_name already normalized to `generate_name`) on the same
        // subcommand.
        let cli = cli_with_params(
            "generate",
            vec![
                param("name", ParamType::String),
                param("generate_name", ParamType::Boolean),
            ],
        );
        let config = crate::orb_config::OrbConfig::default();
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("generate_name"), "got: {msg}");
        assert!(msg.contains("orb_name"), "got: {msg}");
    }

    #[test]
    fn validate_param_key_collisions_accepts_an_orb_name_override_that_disambiguates() {
        let cli = cli_with_params(
            "generate",
            vec![
                param("name", ParamType::String),
                param("generate_name", ParamType::Boolean),
            ],
        );
        use crate::orb_config::{OrbConfig, ParamOverride, SubcommandConfig};
        let mut overrides = IndexMap::new();
        overrides.insert(
            "generate_name".to_string(),
            ParamOverride {
                default: None,
                orb_name: Some("generate_name_alt".to_string()),
                workspace_sourced: None,
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            "generate".to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..Default::default()
            },
        );
        let config = OrbConfig {
            subcommand: Some(subcommands),
            ..Default::default()
        };
        let result = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_param_key_collisions_rejects_a_no_op_orb_name_override() {
        // Review follow-up on #421: an `orb_name` override that resolves to
        // the SAME string the collision already produces (i.e. doesn't
        // actually rename anything) must still be rejected -- the check
        // isn't fooled by a no-op "rename to itself" that leaves the
        // collision unresolved.
        let cli = cli_with_params(
            "generate",
            vec![
                param("name", ParamType::String),
                param("generate_name", ParamType::Boolean),
            ],
        );
        use crate::orb_config::{OrbConfig, ParamOverride, SubcommandConfig};
        let mut overrides = IndexMap::new();
        overrides.insert(
            "name".to_string(),
            ParamOverride {
                default: None,
                // Same string the automatic restricted-name rename already
                // produces -- a genuinely no-op override.
                orb_name: Some("generate_name".to_string()),
                workspace_sourced: None,
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            "generate".to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..Default::default()
            },
        );
        let config = OrbConfig {
            subcommand: Some(subcommands),
            ..Default::default()
        };
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        assert!(err.to_string().contains("generate_name"), "got: {err}");
    }

    #[test]
    fn validate_param_key_collisions_accepts_non_colliding_params() {
        let cli = cli_with_params(
            "generate",
            vec![
                param("name", ParamType::String),
                param("output", ParamType::String),
            ],
        );
        let config = crate::orb_config::OrbConfig::default();
        let result = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_param_key_collisions_rejects_a_param_resolving_to_a_synthesized_job_key() {
        // `render_job` inserts attach_workspace/workspace_root (and, for an
        // orb-producing subcommand, persist_orb_workspace/ssh_fingerprint/
        // check_ci_wiring/target_branch) AFTER build_orb_parameters,
        // unconditionally overwriting any CLI-derived entry at that key
        // (gen-circleci-orb#412 code review finding) -- a param whose
        // resolved orb name lands on one of these must be rejected the same
        // way a sibling-param collision is, since the consumer has no way to
        // know to avoid a name they didn't choose.
        let cli = cli_with_params(
            "release",
            vec![param("attach_workspace", ParamType::String)],
        );
        let config = crate::orb_config::OrbConfig::default();
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("attach_workspace"), "got: {msg}");
    }

    #[test]
    fn validate_param_key_collisions_rejects_an_orb_name_override_landing_on_a_synthesized_key() {
        use crate::orb_config::{OrbConfig, ParamOverride, SubcommandConfig};
        let cli = cli_with_params("release", vec![param("output", ParamType::String)]);
        let mut overrides = IndexMap::new();
        overrides.insert(
            "output".to_string(),
            ParamOverride {
                default: None,
                orb_name: Some("target_branch".to_string()),
                workspace_sourced: None,
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            "release".to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..Default::default()
            },
        );
        let config = OrbConfig {
            subcommand: Some(subcommands),
            ..Default::default()
        };
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("target_branch"), "got: {msg}");
    }

    fn config_with_workspace_sourced(
        sub_name: &str,
        param_name: &str,
    ) -> crate::orb_config::OrbConfig {
        use crate::orb_config::{OrbConfig, ParamOverride, SubcommandConfig};
        let mut overrides = IndexMap::new();
        overrides.insert(
            param_name.to_string(),
            ParamOverride {
                default: None,
                orb_name: None,
                workspace_sourced: Some(true),
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            sub_name.to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..SubcommandConfig::default()
            },
        );
        OrbConfig {
            subcommand: Some(subcommands),
            ..OrbConfig::default()
        }
    }

    #[test]
    fn validate_param_key_collisions_rejects_a_param_colliding_with_a_workspace_sourced_env_var_key(
    ) {
        // "version" is flagged workspace_sourced, which synthesizes a
        // "version_env_var" job parameter (render::build_workspace_sourced_params)
        // -- an unrelated CLI flag that happens to resolve to that exact name
        // would be silently shadowed the same way SYNTHESIZED_JOB_PARAMS
        // already guards against.
        let cli = cli_with_params(
            "release-prep",
            vec![
                param("version", ParamType::String),
                param("version_env_var", ParamType::String),
            ],
        );
        let config = config_with_workspace_sourced("release-prep", "version");
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("version_env_var"), "got: {msg}");
    }

    #[test]
    fn validate_param_key_collisions_rejects_a_param_colliding_with_a_workspace_sourced_source_file_key(
    ) {
        let cli = cli_with_params(
            "release-prep",
            vec![
                param("version", ParamType::String),
                param("version_source_file", ParamType::String),
            ],
        );
        let config = config_with_workspace_sourced("release-prep", "version");
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("version_source_file"), "got: {msg}");
    }

    #[test]
    fn validate_param_key_collisions_rejects_workspace_sourced_on_a_boolean_param() {
        // A boolean's script codegen is a value-less switch
        // (`[[ ... ]] && set -- "$@" --flag`) -- there's no value slot for a
        // resolved-fallback to land in, so workspace_sourced on a boolean is
        // rejected outright rather than silently generating `--flag "true"`.
        let cli = cli_with_params(
            "release-prep",
            vec![param("deny_warnings", ParamType::Boolean)],
        );
        let config = config_with_workspace_sourced("release-prep", "deny_warnings");
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("deny_warnings"), "got: {msg}");
        assert!(msg.contains("boolean"), "got: {msg}");
    }

    #[test]
    fn validate_param_key_collisions_accepts_a_workspace_sourced_param_with_no_other_collisions() {
        let cli = cli_with_params("release-prep", vec![param("version", ParamType::String)]);
        let config = config_with_workspace_sourced("release-prep", "version");
        let result = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "got: {result:?}");
    }

    /// gen-circleci-orb#425: root `release` and nested `a release` share a bare
    /// name, so `compute_effective_names` keeps the root as `release` and
    /// qualifies the nested one to `a_release`. Each carries a `--name` whose
    /// automatic rename (`release_name`) collides with a real `--release-name`.
    fn colliding_release_cli() -> help_parser::types::CliDefinition {
        let leaf = || help_parser::types::SubCommand {
            name: "release".to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: true,
            parameters: vec![
                param("name", ParamType::String),
                param("release_name", ParamType::Boolean),
            ],
            subcommands: vec![],
        };
        help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![
                leaf(),
                help_parser::types::SubCommand {
                    name: "a".to_string(),
                    description: String::new(),
                    short_about: String::new(),
                    is_leaf: false,
                    parameters: vec![],
                    subcommands: vec![leaf()],
                },
            ],
        }
    }

    fn config_with_orb_name(
        section: &str,
        param_name: &str,
        orb_name: &str,
    ) -> crate::orb_config::OrbConfig {
        use crate::orb_config::{ParamOverride, SubcommandConfig};
        let mut overrides = IndexMap::new();
        overrides.insert(
            param_name.to_string(),
            ParamOverride {
                default: None,
                orb_name: Some(orb_name.to_string()),
                workspace_sourced: None,
            },
        );
        let mut subcommands = IndexMap::new();
        subcommands.insert(
            section.to_string(),
            SubcommandConfig {
                param: Some(overrides),
                ..Default::default()
            },
        );
        crate::orb_config::OrbConfig {
            subcommand: Some(subcommands),
            ..Default::default()
        }
    }

    #[test]
    fn validate_param_key_collisions_override_keyed_by_the_qualified_name_resolves_only_that_leaf()
    {
        let cli = colliding_release_cli();
        let config = config_with_orb_name("a_release", "name", "release_name_alt");
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(
            err.matches("both resolve").count(),
            1,
            "the `a_release` override must resolve only the nested leaf; the \
             root `release` still collides: {err}"
        );
        assert!(err.contains("subcommand 'release'"), "got: {err}");
        assert!(!err.contains("a_release"), "got: {err}");
    }

    #[test]
    fn validate_param_key_collisions_override_keyed_by_the_bare_name_does_not_leak_to_the_nested_leaf(
    ) {
        let cli = colliding_release_cli();
        let config = config_with_orb_name("release", "name", "release_name_alt");
        let err = validate_param_key_collisions(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(err.matches("both resolve").count(), 1, "got: {err}");
        assert!(
            err.contains("subcommand 'a_release'")
                && err.contains("[subcommand.a_release.param.<flag>]"),
            "the nested leaf still collides and the suggested fix must name \
             its qualified section: {err}"
        );
    }

    // ── validate_short_param_sections (#435) ────────────────────────────────

    fn short_only(long_name: &str, c: char) -> help_parser::types::Parameter {
        help_parser::types::Parameter {
            long_name: long_name.to_string(),
            short: Some(c),
            kind: help_parser::types::ParamKind::ShortOnly,
            description: "How many times".to_string(),
            ..Default::default()
        }
    }

    fn short_param_config(sections: &[(&str, &str)]) -> crate::orb_config::OrbConfig {
        use crate::orb_config::SubcommandConfig;
        let mut subcommands = IndexMap::new();
        for (section, name) in sections {
            let mut short_param = IndexMap::new();
            short_param.insert("n".to_string(), (*name).to_string());
            subcommands.insert(
                (*section).to_string(),
                SubcommandConfig {
                    short_param: Some(short_param),
                    ..Default::default()
                },
            );
        }
        crate::orb_config::OrbConfig {
            subcommand: Some(subcommands),
            ..Default::default()
        }
    }

    /// Root `release` (effective `release`) and nested `ci release` (effective
    /// `ci_release`), each with a short-only `-n` already named `repeat_count`.
    fn colliding_short_only_cli() -> help_parser::types::CliDefinition {
        let leaf = || help_parser::types::SubCommand {
            name: "release".to_string(),
            description: String::new(),
            short_about: String::new(),
            is_leaf: true,
            parameters: vec![short_only("repeat_count", 'n')],
            subcommands: vec![],
        };
        help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![
                leaf(),
                help_parser::types::SubCommand {
                    name: "ci".to_string(),
                    description: String::new(),
                    short_about: String::new(),
                    is_leaf: false,
                    parameters: vec![],
                    subcommands: vec![leaf()],
                },
            ],
        }
    }

    #[test]
    fn validate_short_param_sections_rejects_a_bare_section_naming_a_qualified_leaf() {
        // Only `[subcommand.release.short_param]` exists. It is the ROOT
        // `release`'s section; the parser also applied it to `ci release`,
        // whose section is `ci_release`.
        let cli = colliding_short_only_cli();
        let config = short_param_config(&[("release", "repeat_count")]);
        let err = validate_short_param_sections(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err()
        .to_string();
        assert!(
            err.contains("ci release")
                && err.contains("[subcommand.release.short_param]")
                && err.contains("[subcommand.ci_release.short_param]"),
            "must name the leaf, where the name was found, and where it belongs: {err}"
        );
    }

    #[test]
    fn validate_short_param_sections_accepts_each_leaf_under_its_own_section() {
        let cli = colliding_short_only_cli();
        let config =
            short_param_config(&[("release", "repeat_count"), ("ci_release", "repeat_count")]);
        let result = validate_short_param_sections(
            &cli,
            &config,
            &orb_generator::render::compute_effective_names(&cli, None),
        );
        assert!(result.is_ok(), "got: {result:?}");
    }

    #[test]
    fn validate_short_param_sections_rejects_a_path_section_on_a_uniquely_named_leaf() {
        // `ci deploy` is the only `deploy`, so its effective name is the bare
        // `deploy`; a `[subcommand.ci_deploy]` section matches no other
        // setting for it and would be an unnoticed one-off spelling.
        let cli = help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![help_parser::types::SubCommand {
                name: "ci".to_string(),
                description: String::new(),
                short_about: String::new(),
                is_leaf: false,
                parameters: vec![],
                subcommands: vec![help_parser::types::SubCommand {
                    name: "deploy".to_string(),
                    description: String::new(),
                    short_about: String::new(),
                    is_leaf: true,
                    parameters: vec![short_only("repeat_count", 'n')],
                    subcommands: vec![],
                }],
            }],
        };
        let effective = orb_generator::render::compute_effective_names(&cli, None);
        let err = validate_short_param_sections(
            &cli,
            &short_param_config(&[("ci_deploy", "repeat_count")]),
            &effective,
        )
        .unwrap_err()
        .to_string();
        assert!(
            err.contains("[subcommand.ci_deploy.short_param]")
                && err.contains("[subcommand.deploy.short_param]"),
            "got: {err}"
        );
        assert!(validate_short_param_sections(
            &cli,
            &short_param_config(&[("deploy", "repeat_count")]),
            &effective
        )
        .is_ok());
    }

    #[test]
    fn validate_short_param_sections_rejects_a_name_from_a_different_section() {
        // The effective section says `alpha`, but the parse picked `beta`
        // from the path-qualified one: the leaf's own section must win.
        let cli = help_parser::types::CliDefinition {
            binary_name: "demo".to_string(),
            description: String::new(),
            subcommands: vec![help_parser::types::SubCommand {
                name: "ci".to_string(),
                description: String::new(),
                short_about: String::new(),
                is_leaf: false,
                parameters: vec![],
                subcommands: vec![help_parser::types::SubCommand {
                    name: "deploy".to_string(),
                    description: String::new(),
                    short_about: String::new(),
                    is_leaf: true,
                    parameters: vec![short_only("beta", 'n')],
                    subcommands: vec![],
                }],
            }],
        };
        let err = validate_short_param_sections(
            &cli,
            &short_param_config(&[("deploy", "alpha"), ("ci_deploy", "beta")]),
            &orb_generator::render::compute_effective_names(&cli, None),
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("alpha") && err.contains("beta"), "got: {err}");
    }

    // ── validate_job_group_step_order ───────────────────────────────────────

    fn step_builtin(name: &str) -> crate::orb_config::JobGroupStep {
        crate::orb_config::JobGroupStep {
            builtin: Some(name.to_string()),
            ..Default::default()
        }
    }

    fn step_command(name: &str) -> crate::orb_config::JobGroupStep {
        crate::orb_config::JobGroupStep {
            command: Some(name.to_string()),
            ..Default::default()
        }
    }

    fn step_run(name: &str) -> crate::orb_config::JobGroupStep {
        crate::orb_config::JobGroupStep {
            run: Some(name.to_string()),
            ..Default::default()
        }
    }

    fn requiring_git_auth(
        mut step: crate::orb_config::JobGroupStep,
    ) -> crate::orb_config::JobGroupStep {
        step.requires_git_auth = Some(true);
        step
    }

    fn rich_group(
        name: &str,
        steps: Vec<crate::orb_config::JobGroupStep>,
    ) -> crate::orb_config::JobGroup {
        crate::orb_config::JobGroup {
            name: name.to_string(),
            step: Some(steps),
            ..Default::default()
        }
    }

    fn with_args(
        mut step: crate::orb_config::JobGroupStep,
        args: &[(&str, &str)],
    ) -> crate::orb_config::JobGroupStep {
        step.with = Some(
            args.iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        step
    }

    fn with_condition(
        mut step: crate::orb_config::JobGroupStep,
        param: &str,
    ) -> crate::orb_config::JobGroupStep {
        step.condition = Some(param.to_string());
        step
    }

    fn group_declaring(
        mut group: crate::orb_config::JobGroup,
        params: &[&str],
    ) -> crate::orb_config::JobGroup {
        group.parameter = Some(
            params
                .iter()
                .map(|name| crate::orb_config::JobGroupParam {
                    name: name.to_string(),
                    ..Default::default()
                })
                .collect(),
        );
        group
    }

    #[test]
    fn builtin_store_artifacts_with_path_and_condition_is_accepted() {
        let group = group_declaring(
            rich_group(
                "report",
                vec![with_condition(
                    with_args(
                        step_builtin("store_artifacts"),
                        &[
                            ("path", "<< parameters.failures_file >>"),
                            ("destination", "gate"),
                        ],
                    ),
                    "failures_file",
                )],
            ),
            &["failures_file"],
        );
        assert!(validate_job_group_steps(&[group], &[]).is_ok());
    }

    #[test]
    fn builtin_store_artifacts_without_path_is_an_error() {
        let group = rich_group("report", vec![step_builtin("store_artifacts")]);
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("report")
                && err.contains("store_artifacts")
                && err.contains("`with` must set `path`"),
            "got: {err}"
        );
    }

    #[test]
    fn builtin_with_unknown_key_is_an_error() {
        let group = rich_group(
            "report",
            vec![with_args(
                step_builtin("store_test_results"),
                &[("path", "t"), ("destination", "d")],
            )],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("`destination`") && err.contains("accepted: `path`"),
            "got: {err}"
        );
    }

    #[test]
    fn with_on_a_builtin_that_takes_no_arguments_is_an_error() {
        let group = rich_group(
            "report",
            vec![
                with_args(step_builtin("checkout"), &[("path", "src")]),
                with_args(step_builtin("attach_workspace"), &[("at", "/x")]),
            ],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("builtin \"checkout\"") && err.contains("builtin \"attach_workspace\""),
            "both steps must be reported together: {err}"
        );
        assert!(
            err.contains("`store_artifacts`, `store_test_results`"),
            "{err}"
        );
    }

    #[test]
    fn builtins_needing_list_arguments_are_an_error_bare_or_with_with() {
        let group = rich_group(
            "report",
            vec![
                step_builtin("persist_to_workspace"),
                with_args(step_builtin("save_cache"), &[("key", "k")]),
                step_builtin("restore_cache"),
            ],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        for name in ["persist_to_workspace", "save_cache", "restore_cache"] {
            assert!(
                err.contains(&format!("builtin \"{name}\"")) && err.contains("list arguments"),
                "{name} must be reported: {err}"
            );
        }
    }

    #[test]
    fn undeclared_condition_with_no_parameters_says_to_declare_one() {
        let group = rich_group(
            "report",
            vec![with_condition(
                with_args(step_builtin("store_artifacts"), &[("path", "p")]),
                "failures_file",
            )],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("declares no parameters") && !err.contains("declared: )"),
            "got: {err}"
        );
    }

    #[test]
    fn condition_must_name_a_declared_parameter() {
        let group = rich_group(
            "report",
            vec![with_condition(
                with_args(step_builtin("store_artifacts"), &[("path", "p")]),
                "failures_file",
            )],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("`condition = \"failures_file\"` is not a parameter declared"),
            "got: {err}"
        );
    }

    #[test]
    fn condition_on_attach_workspace_is_an_error() {
        let group = rich_group(
            "report",
            vec![with_condition(
                step_builtin("attach_workspace"),
                "attach_workspace",
            )],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(err.contains("already runs only when"), "got: {err}");
    }

    fn with_when(
        mut step: crate::orb_config::JobGroupStep,
        when: &str,
    ) -> crate::orb_config::JobGroupStep {
        step.when = Some(when.to_string());
        step
    }

    #[test]
    fn validate_job_group_step_when_accepts_each_value_on_a_run_step() {
        for when in ["always", "on_success", "on_fail"] {
            let group = rich_group("g", vec![with_when(step_run("Upload"), when)]);
            assert!(validate_job_group_steps(&[group], &[]).is_ok(), "{when}");
        }
    }

    #[test]
    fn validate_job_group_step_when_rejects_a_command_orb_or_builtin_step() {
        let mut orb = step_run("x");
        orb.run = None;
        orb.orb = Some("toolkit/setup".to_string());
        let group = rich_group(
            "g",
            vec![
                with_when(step_command("upload"), "always"),
                with_when(orb, "on_fail"),
                with_when(step_builtin("checkout"), "always"),
            ],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert_eq!(
            err.matches("only valid on a custom `run` step").count(),
            3,
            "{err}"
        );
        assert!(err.contains("command \"upload\""), "{err}");
        assert!(err.contains("orb \"toolkit/setup\""), "{err}");
        assert!(err.contains("builtin \"checkout\""), "{err}");
    }

    #[test]
    fn validate_job_group_step_when_rejects_a_step_the_renderer_treats_as_builtin() {
        // `builtin` wins over `run` when rendering, so `when` would be dropped.
        let mut step = with_when(step_run("x"), "always");
        step.builtin = Some("checkout".to_string());
        let group = rich_group("g", vec![step]);
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(err.contains("only valid on a custom `run` step"), "{err}");
    }

    #[test]
    fn validate_job_group_step_when_rejects_an_unknown_value() {
        let group = rich_group("g", vec![with_when(step_run("Upload"), "sometimes")]);
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("`when = \"sometimes\"` is not one of always, on_success, on_fail"),
            "{err}"
        );
    }

    #[test]
    fn validate_job_group_step_when_is_reported_with_ordering_errors() {
        // A step with `when` stays subject to the ordering rule, and both are
        // reported together.
        let group = rich_group(
            "g",
            vec![
                step_command("set_https_remote"),
                requiring_git_auth(with_when(step_run("Late"), "always")),
                with_when(step_command("upload"), "always"),
            ],
        );
        let err = validate_job_group_steps(&[group], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("requires_git_auth") || err.contains("authenticated"),
            "{err}"
        );
        assert!(err.contains("only valid on a custom `run` step"), "{err}");
    }

    #[test]
    fn validate_job_group_step_order_accepts_correct_order() {
        let group = rich_group(
            "build_mcp_server",
            vec![
                step_builtin("checkout"),
                step_builtin("attach_workspace"),
                requiring_git_auth(step_run("Set up git and environment")),
                requiring_git_auth(step_command("prime")),
                step_command("set_https_remote"),
                step_command("generate"),
                step_command("publish"),
                step_command("save"),
            ],
        );
        let push_subcommands = ["save".to_string()];
        let result = validate_job_group_steps(&[group], &push_subcommands);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_job_group_step_order_rejects_requires_git_auth_step_after_https_remote() {
        let group = rich_group(
            "build_mcp_server",
            vec![
                step_command("set_https_remote"),
                requiring_git_auth(step_command("prime")),
            ],
        );
        let err = validate_job_group_steps(&[group], &[]).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("build_mcp_server"), "got: {msg}");
        assert!(msg.contains("prime"), "got: {msg}");
        assert!(
            msg.contains("requires an authenticated git remote"),
            "got: {msg}"
        );
    }

    #[test]
    fn validate_job_group_step_order_rejects_push_subcommand_before_https_remote() {
        let group = rich_group(
            "build_mcp_server",
            vec![step_command("save"), step_command("set_https_remote")],
        );
        let push_subcommands = ["save".to_string()];
        let err = validate_job_group_steps(&[group], &push_subcommands).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("save"), "got: {msg}");
        assert!(msg.contains("invokes push subcommand"), "got: {msg}");
    }

    #[test]
    fn validate_job_group_step_order_skips_group_with_no_https_remote_step() {
        // No set_https_remote step at all: even a would-be violation ordering
        // is fine, since there's no boundary to enforce against.
        let group = rich_group(
            "other",
            vec![
                step_command("save"),
                requiring_git_auth(step_command("prime")),
            ],
        );
        let push_subcommands = ["save".to_string()];
        let result = validate_job_group_steps(&[group], &push_subcommands);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_job_group_step_order_rejects_multiple_https_remote_steps() {
        let group = rich_group(
            "build_mcp_server",
            vec![
                step_command("set_https_remote"),
                step_command("generate"),
                step_command("set_https_remote"),
            ],
        );
        let err = validate_job_group_steps(&[group], &[]).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains('2'), "got: {msg}");
        assert!(msg.contains("expected at most one"), "got: {msg}");
    }

    #[test]
    fn validate_job_group_step_order_still_checks_ordering_despite_multiple_https_remote_steps() {
        // A second, genuine ordering violation must still surface alongside
        // the multiplicity error, not be swallowed by it — otherwise fixing
        // the duplicate alone would look sufficient on the next run.
        let group = rich_group(
            "build_mcp_server",
            vec![
                step_command("set_https_remote"),
                requiring_git_auth(step_command("prime")),
                step_command("set_https_remote"),
            ],
        );
        let err = validate_job_group_steps(&[group], &[]).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("expected at most one"), "got: {msg}");
        assert!(
            msg.contains("requires an authenticated git remote"),
            "got: {msg}"
        );
    }

    #[test]
    fn validate_job_group_step_order_treats_builtin_checkout_as_implicit_git_auth() {
        let group = rich_group(
            "build_mcp_server",
            vec![step_command("set_https_remote"), step_builtin("checkout")],
        );
        let err = validate_job_group_steps(&[group], &[]).unwrap_err();
        assert!(
            err.to_string()
                .contains("requires an authenticated git remote"),
            "got: {err}"
        );
    }

    #[test]
    fn validate_job_group_step_order_skips_simple_mode_groups() {
        let group = crate::orb_config::JobGroup {
            name: "simple".to_string(),
            steps: vec!["prime".to_string(), "save".to_string()],
            ..Default::default()
        };
        // Simple-mode groups (step: None) are never inspected, regardless of
        // what would otherwise be a violation.
        let push_subcommands = ["save".to_string()];
        let result = validate_job_group_steps(&[group], &push_subcommands);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    #[test]
    fn validate_job_group_step_order_reports_multiple_groups_violations_together() {
        let group_a = rich_group(
            "group_a",
            vec![step_command("save"), step_command("set_https_remote")],
        );
        let group_b = rich_group(
            "group_b",
            vec![
                step_command("set_https_remote"),
                requiring_git_auth(step_command("prime")),
            ],
        );
        let push_subcommands = ["save".to_string()];
        let err = validate_job_group_steps(&[group_a, group_b], &push_subcommands).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("group_a"), "got: {msg}");
        assert!(msg.contains("group_b"), "got: {msg}");
    }

    #[test]
    fn validate_job_group_step_order_accepts_when_git_push_subcommands_empty() {
        let group = rich_group(
            "build_mcp_server",
            vec![step_command("set_https_remote"), step_command("save")],
        );
        let result = validate_job_group_steps(&[group], &[]);
        assert!(result.is_ok(), "expected Ok, got {result:?}");
    }

    // ── MCP feature auto-provisions the executor image ─────────────────────

    fn mcp_config() -> crate::orb_config::OrbConfig {
        use crate::orb_config::{CiSection, OrbConfig};
        OrbConfig {
            ci: Some(CiSection {
                mcp: Some(true),
                ..CiSection::default()
            }),
            ..OrbConfig::default()
        }
    }

    #[test]
    fn mcp_enabled_reads_ci_section() {
        use crate::orb_config::OrbConfig;
        assert!(mcp_enabled(&mcp_config()));
        assert!(!mcp_enabled(&OrbConfig::default()));
    }

    #[test]
    fn resolve_base_image_defaults_to_rust_when_mcp_enabled() {
        let result = resolve_base_image(None, &mcp_config());
        assert_eq!(result, MCP_DEFAULT_BASE_IMAGE);
    }

    #[test]
    fn resolve_base_image_explicit_config_overrides_mcp_default() {
        use crate::orb_config::{CiSection, OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                base_image: "rust:1.85-slim".to_string(),
                ..OrbSection::default()
            }),
            ci: Some(CiSection {
                mcp: Some(true),
                ..CiSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(resolve_base_image(None, &config), "rust:1.85-slim");
    }

    #[test]
    fn resolve_apt_packages_injects_mcp_deps_when_enabled() {
        let result = resolve_apt_packages(&[], &mcp_config());
        for pkg in MCP_APT_PACKAGES {
            assert!(
                result.iter().any(|p| p == pkg),
                "mcp must inject {pkg}; got {result:?}"
            );
        }
    }

    #[test]
    fn resolve_apt_packages_injects_record_deps_when_enabled() {
        // With auto-record enabled, the executor image must carry gnupg (signing)
        // and openssh-client (add_ssh_keys + read-only-key trim) so the push works.
        let config = crate::orb_config::OrbConfig {
            record: Some(crate::orb_config::RecordConfig {
                enabled: true,
                ..Default::default()
            }),
            ..crate::orb_config::OrbConfig::default()
        };
        let result = resolve_apt_packages(&[], &config);
        for pkg in RECORD_APT_PACKAGES {
            assert!(
                result.iter().any(|p| p == pkg),
                "record must inject {pkg}; got {result:?}"
            );
        }
    }

    #[test]
    fn resolve_apt_packages_no_record_deps_when_disabled() {
        let result = resolve_apt_packages(&[], &crate::orb_config::OrbConfig::default());
        assert!(
            !result.iter().any(|p| p == "openssh-client"),
            "no record deps when record is disabled; got {result:?}"
        );
    }

    #[test]
    fn resolve_apt_packages_mcp_deps_union_with_user_packages() {
        use crate::orb_config::{CiSection, OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                apt_packages: Some(vec!["cmake".to_string()]),
                ..OrbSection::default()
            }),
            ci: Some(CiSection {
                mcp: Some(true),
                ..CiSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_apt_packages(&[], &config);
        assert!(
            result.iter().any(|p| p == "cmake"),
            "keep user pkg: {result:?}"
        );
        assert!(
            result.iter().any(|p| p == "gnupg"),
            "inject gnupg: {result:?}"
        );
    }

    #[test]
    fn resolve_apt_packages_no_mcp_deps_when_disabled() {
        use crate::orb_config::OrbConfig;
        let result = resolve_apt_packages(&[], &OrbConfig::default());
        assert!(
            !result.iter().any(|p| p == "gnupg"),
            "no mcp deps when mcp disabled: {result:?}"
        );
    }

    #[test]
    fn resolve_apt_packages_mcp_deps_not_duplicated() {
        use crate::orb_config::{CiSection, OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                apt_packages: Some(vec!["gnupg".to_string()]),
                ..OrbSection::default()
            }),
            ci: Some(CiSection {
                mcp: Some(true),
                ..CiSection::default()
            }),
            ..OrbConfig::default()
        };
        let result = resolve_apt_packages(&[], &config);
        assert_eq!(
            result.iter().filter(|p| *p == "gnupg").count(),
            1,
            "gnupg must not be duplicated: {result:?}"
        );
    }

    // ── git_push_subcommands: config fallback ───────────────────────────────

    #[test]
    fn git_push_subcommands_falls_back_to_config_when_cli_empty() {
        // When --git-push-subcommand is not passed on the CLI but the config
        // has [orb] git_push_subcommands = ["save"], generate must use the config value
        // so that set_https_remote is generated without requiring the flag every time.
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                git_push_subcommands: Some(vec!["save".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let resolved = resolve_git_push_subcommands(&[], &config);
        assert_eq!(resolved, vec!["save".to_string()]);
    }

    #[test]
    fn git_push_subcommands_cli_takes_precedence_over_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                git_push_subcommands: Some(vec!["save".to_string()]),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        let resolved = resolve_git_push_subcommands(&["commit".to_string()], &config);
        assert_eq!(resolved, vec!["commit".to_string()]);
    }

    // ── #251: the resolvers read the materialised value ────────────────────

    #[test]
    fn resolve_builder_image_reads_the_materialised_value() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                builder_image: "rust:1-slim-trixie@sha256:abc".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(
            resolve_builder_image(None, &config),
            "rust:1-slim-trixie@sha256:abc"
        );
    }

    /// The MCP correction has to survive materialisation. `base_image` now
    /// always carries a value, so the old "unset → pick per MCP" branch can
    /// never fire; without an explicit correction, a config that records the
    /// plain default and later turns MCP on would build an executor with no
    /// cargo, and `build_mcp_server` would fail at runtime.
    #[test]
    fn resolve_base_image_corrects_the_plain_default_when_mcp_is_enabled() {
        let mut config = mcp_config();
        config.orb = Some(crate::orb_config::OrbSection::default());
        assert_eq!(resolve_base_image(None, &config), MCP_DEFAULT_BASE_IMAGE);
    }

    /// …but a deliberately chosen image is never second-guessed, MCP or not.
    #[test]
    fn resolve_base_image_leaves_a_chosen_image_alone_under_mcp() {
        let mut config = mcp_config();
        config.orb = Some(crate::orb_config::OrbSection {
            base_image: "rust:1-slim-trixie@sha256:abc".to_string(),
            ..crate::orb_config::OrbSection::default()
        });
        assert_eq!(
            resolve_base_image(None, &config),
            "rust:1-slim-trixie@sha256:abc"
        );
    }

    /// An explicit `--base-image` is an instruction, not a recommendation. A
    /// consumer who wants debian under MCP and supplies cargo themselves via
    /// `[orb] apt_packages` has to be able to say so.
    #[test]
    fn resolve_base_image_honours_an_explicit_flag_naming_the_plain_default() {
        let mut config = mcp_config();
        config.orb = Some(crate::orb_config::OrbSection::default());
        assert_eq!(
            resolve_base_image(Some(DEFAULT_BASE_IMAGE), &config),
            DEFAULT_BASE_IMAGE
        );
    }

    /// `init` generates before it writes the config, so without an override the
    /// Dockerfile it emits contradicts the `builder_image` it is about to record.
    #[test]
    fn resolve_builder_image_uses_the_override_ahead_of_the_config() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                builder_image: "rust:1-slim-trixie@sha256:recorded".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert_eq!(
            resolve_builder_image(Some("rust:1-slim-trixie@sha256:override"), &config),
            "rust:1-slim-trixie@sha256:override"
        );
        assert_eq!(
            resolve_builder_image(None, &config),
            "rust:1-slim-trixie@sha256:recorded",
            "no override leaves the recorded value in force"
        );
    }

    #[test]
    fn resolve_install_method_falls_back_when_the_recorded_value_is_unrecognised() {
        use crate::orb_config::{OrbConfig, OrbSection};
        let config = OrbConfig {
            orb: Some(OrbSection {
                install_method: "carrier-pigeon".to_string(),
                ..OrbSection::default()
            }),
            ..OrbConfig::default()
        };
        assert!(matches!(
            resolve_install_method(None, &config),
            InstallMethod::Binstall
        ));
    }
}
