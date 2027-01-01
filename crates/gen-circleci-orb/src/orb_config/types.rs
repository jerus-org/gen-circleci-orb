use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct OrbConfig {
    pub orb: Option<OrbSection>,
    pub ci: Option<CiSection>,
    pub orbs: Option<IndexMap<String, String>>,
    pub subcommand: Option<IndexMap<String, SubcommandConfig>>,
    pub job_group: Option<Vec<JobGroup>>,
    pub extra_job: Option<Vec<ExtraJob>>,
    pub record: Option<RecordConfig>,
    /// Deprecated: superseded by `post_merge_check`, and emits the same
    /// check-only chain. See [`PostMergeRegenConfig`].
    pub post_merge_regen: Option<PostMergeRegenConfig>,
    pub post_merge_check: Option<PostMergeCheckConfig>,
}

impl OrbConfig {
    /// The post-merge check in force: `[post_merge_check]`, or the deprecated
    /// `[post_merge_regen]` read as one (its `branch_patterns` both select the
    /// merges to check and skip the pack and review jobs on those PR branches).
    /// `None` when neither section is present.
    pub fn effective_post_merge_check(&self) -> Option<PostMergeCheckConfig> {
        if let Some(check) = &self.post_merge_check {
            return Some(check.clone());
        }
        self.post_merge_regen
            .as_ref()
            .map(|regen| PostMergeCheckConfig {
                branch_patterns: regen.branch_patterns.clone(),
                skip_branch_patterns: None,
                workflow: regen.workflow.clone(),
                file: regen.file.clone(),
                requires: regen.requires.clone(),
            })
    }
}

/// Check-only post-merge validation, run in a "PR merged"-triggered workflow
/// after a qualifying PR merges: build the binary, `generate --check` against
/// `main`, then pack and review the committed orb. It never records or pushes;
/// when it finds drift it fails, and the fix reaches `main` through a reviewed
/// PR. See gen-circleci-orb#462 and docs/post-merge-regeneration.md.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct PostMergeCheckConfig {
    /// Bash-glob branch-name pattern(s) selecting which merged PRs get the
    /// check (e.g. `["renovate/*"]`, or `["*"]` for every merge). A branch
    /// matching any pattern qualifies.
    pub branch_patterns: Vec<String>,
    /// Bash-glob pattern(s) for PR branches whose validation-workflow
    /// *testing* jobs (`pack-orb`, `review-orb`) are skipped (through branch
    /// `filters:`, so they cost nothing), because the post-merge check covers
    /// them. Generation (`build-binary`, `regenerate-orb`) is never skipped:
    /// the post-merge check cannot commit to `main`. Unset means the same as
    /// `branch_patterns`; set it explicitly when `branch_patterns` is `["*"]`,
    /// since every PR must still be tested somewhere. `[]` skips nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_branch_patterns: Option<Vec<String>>,
    /// Name of the workflow (within `file`) the check jobs are added to.
    pub workflow: String,
    /// CI file (relative to the CI directory) containing `workflow`.
    /// Defaults to `config.yml`.
    #[serde(default = "default_post_merge_regen_file")]
    pub file: String,
    /// Job name(s) already in `workflow` for the check chain's first job to
    /// wait on. Empty requires every job already in the workflow.
    #[serde(default)]
    pub requires: Vec<String>,
}

impl PostMergeCheckConfig {
    /// The PR branch patterns whose pack and review jobs are skipped
    /// (generation always runs).
    pub fn effective_skip_branch_patterns(&self) -> Vec<String> {
        self.skip_branch_patterns
            .clone()
            .unwrap_or_else(|| self.branch_patterns.clone())
    }
}

impl Default for PostMergeCheckConfig {
    fn default() -> Self {
        Self {
            branch_patterns: Vec::new(),
            skip_branch_patterns: None,
            workflow: String::new(),
            file: default_post_merge_regen_file(),
            requires: Vec::new(),
        }
    }
}

/// Auto-record configuration: after `generate`, commit the regenerated orb
/// source back (GPG-signed) and push it **to the PR branch** so the change is
/// reviewable, keeping the published orb in sync with the CLI without the dev
/// maintaining the CLI locally. The fields name the **environment variables**
/// that hold the GPG signing material at runtime — the names are the consumer's
/// choice (no defaults), so the tool never dictates an env-var convention. Only
/// the names are stored here (committed); the secret values live in the CI
/// context(s).
///
/// The push uses **ambient authorization** — pcu's `Client::new_local()` carries
/// no credentials of its own and relies on whatever auth `checkout` left in the
/// environment. In a standard CircleCI + GitHub checkout that is the read-only
/// deploy key, so the push fails (by design, with guidance): the recommended
/// setup is a single user-supplied end-of-workflow push job. The tool therefore
/// holds no write token — only the GPG signing names needed to sign the commit.
#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
// A minimal `[record]` section (e.g. only `enabled = false`, the documented
// silence opt-out) must parse: fall back to Default for any field the user omits
// rather than erroring on "missing field".
#[serde(default)]
pub struct RecordConfig {
    /// Whether auto-record is enabled.
    pub enabled: bool,
    /// Name of the env var holding the base64-encoded GPG private key.
    pub gpg_key_env: String,
    /// Name of the env var holding the GPG ownertrust export.
    pub gpg_trust_env: String,
    /// Name of the env var holding the committer name.
    pub user_name_env: String,
    /// Name of the env var holding the committer email.
    pub user_email_env: String,
    /// Name of the env var holding the GPG signing key id.
    pub signing_key_env: String,
    /// SSH key fingerprint (a public-key hash, **not** a secret) for the
    /// end-of-workflow push job. When set, the push job loads this write key and
    /// drops the read-only checkout key, giving the push write authority. Empty
    /// falls back to the ambient environment credentials (the push then fails on
    /// a read-only key, with guidance). Stored as a value, not an env-var name,
    /// because CircleCI's `add_ssh_keys` resolves fingerprints at config-compile
    /// time and cannot read environment variables.
    #[serde(default)]
    pub push_ssh_fingerprint: String,
    /// CircleCI context(s) that supply the values for the env vars named above.
    /// The record CI job attaches these so the signing material is available at
    /// runtime.
    pub contexts: Vec<String>,
}

/// Deprecated: use [`PostMergeCheckConfig`] (`[post_merge_check]`).
///
/// Originally relocated regen+record off a qualifying PR branch into a
/// post-merge workflow that committed to `main` (gen-circleci-orb#328). CI no
/// longer commits to `main` (gen-circleci-orb#462), so this section is read as
/// `[post_merge_check]` and emits the check-only chain.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct PostMergeRegenConfig {
    /// Bash-glob branch-name pattern(s) identifying a PR whose regen+record
    /// should be relocated here instead of running on the PR's own branch
    /// (e.g. `["renovate/*", "dependabot/*"]`). Any branch matching any
    /// pattern qualifies.
    pub branch_patterns: Vec<String>,
    /// Name of the workflow (within `file` below) the relocated jobs are
    /// added to.
    pub workflow: String,
    /// CI file (relative to the CI directory, e.g. `.circleci/`) containing
    /// that workflow. Defaults to `config.yml` (the primary file) — only
    /// specify this when the target workflow lives in a separate file (e.g.
    /// a dedicated "pull_request merged"-triggered pipeline).
    #[serde(default = "default_post_merge_regen_file")]
    pub file: String,
    /// Job name(s) already in `workflow` for the relocated chain's first job
    /// to wait on. Empty (the default) keeps the auto-detect behavior:
    /// require every job already in the workflow, correct when the relocated
    /// chain should simply run last. Set this explicitly when the workflow
    /// has, or will have, a job that must instead run AFTER the relocated
    /// chain — naming only the job(s) that should precede it, never the
    /// one(s) meant to follow (see docs/post-merge-regeneration.md).
    #[serde(default)]
    pub requires: Vec<String>,
}

fn default_post_merge_regen_file() -> String {
    "config.yml".to_string()
}

/// Hand-written (not derived) so a bare `::default()` agrees with what
/// deserializing an omitted `file` key produces — `derive(Default)` would
/// give `String::default()` (empty), silently disagreeing with the
/// `#[serde(default = "default_post_merge_regen_file")]` on the field itself.
impl Default for PostMergeRegenConfig {
    fn default() -> Self {
        Self {
            branch_patterns: Vec::new(),
            workflow: String::new(),
            file: default_post_merge_regen_file(),
            requires: Vec::new(),
        }
    }
}

/// CI pipeline values gathered at `init` time, stored so future re-runs
/// can reproduce the same CI config without re-supplying every flag.
#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct CiSection {
    pub build_workflow: Option<String>,
    pub release_workflow: Option<String>,
    pub requires_job: Option<String>,
    pub release_after_job: Option<String>,
    pub crate_tag_prefix: Option<String>,
    pub docker_namespace: Option<String>,
    pub docker_context: Option<String>,
    pub orb_context: Option<String>,
    pub mcp: Option<bool>,
    pub mcp_context: Option<Vec<String>>,
    pub mcp_earliest_version: Option<String>,
    /// jerus-org/gen-orb-mcp orb version pinned for the build_mcp_server job.
    /// Overrides the generator default when set. Only used when `mcp` is true.
    pub gen_orb_mcp_orb_version: Option<String>,
    /// CircleCI executor reference (e.g. `"toolkit/rust_env_rolling"`) the
    /// `build-binary` CI job compiles in. This configures the CI pipeline — not
    /// the orb's own container (see `[orb].base_image`/`builder_image` for
    /// that). Unset falls back to the job's own bundled default executor
    /// (`rust_builder`, image `rust:latest`) — sufficient for most consumers;
    /// set this when a crate needs extra build tooling (e.g. libclang, for a
    /// bindgen-based `-sys` crate) the default doesn't carry. Recommended to
    /// match whatever executor `[ci].requires_job` already runs in.
    pub build_executor: Option<String>,
    /// `false` opts this consumer's validation workflow out of the entire
    /// generation self-test chain — `build-binary`, `regenerate-orb`,
    /// `pack-orb` and `review-orb` are all omitted (not just build/regenerate),
    /// leaving only `check-ci-wiring`. Unset (`None`) falls back to `true`,
    /// preserving today's live-dogfood behavior for every existing consumer
    /// with zero action required. See gen-circleci-orb#367.
    pub test_generation: Option<bool>,
    /// Name of a job in `release_workflow` (in `release.yml`), normally the
    /// release approval, that must wait on the managed release gate. When
    /// set, `update` adds the gate (build the binary, `generate --check`,
    /// pack, review) to `release_workflow`. The consumer makes this job
    /// require the gate's last job, `release-gate-review-orb`; `update` never
    /// edits it, and fails (as does `update --check`) until it's wired. The
    /// release then can't be approved, and the crate can't be published,
    /// while the committed orb source is out of sync or fails pack or review.
    /// Unset leaves `release.yml` untouched. See gen-circleci-orb#462 (D5).
    pub release_gate_before: Option<String>,
}

/// Default number of `cargo install` attempts in the generated Dockerfile's
/// crates.io propagation gate.
pub const DEFAULT_CRATE_WAIT_ATTEMPTS: u32 = 16;
/// Default seconds before the second attempt. Each later wait doubles, up to
/// [`DEFAULT_CRATE_WAIT_MAX_SECONDS`]: 15, 30, 60, 120, 240, then 300 apiece,
/// so the 15 waits of 16 attempts add up to 57m45s (see
/// [`crate_wait_window_seconds`]).
pub const DEFAULT_CRATE_WAIT_SECONDS: u32 = 15;
/// Default ceiling on the wait between two attempts.
pub const DEFAULT_CRATE_WAIT_MAX_SECONDS: u32 = 300;
/// Ceiling on `crate_wait_seconds` and `crate_wait_max_seconds`.
///
/// A wait prints nothing, and CircleCI ends a step that prints nothing for ten
/// minutes, so a single wait must stay well inside that even with the gate's
/// up-to-20% jitter added: 450s plus 20% is 540s.
pub const MAX_CRATE_WAIT_INTERVAL_SECONDS: u32 = 450;
/// Ceiling on the total time the gate waits (the sum of its waits, before the
/// per-wait jitter).
///
/// Past some point a "window" is just a hang: the job sits until CircleCI's own
/// timeout kills it, which is a worse outcome than the loud failure the gate
/// exists to produce. An hour is beyond any propagation delay ever observed (the
/// longest, a crates.io incident, was about 45 minutes), and it is the ceiling
/// the fixed-interval gate had (240 tries x 15s). It also makes the old default
/// of 40 attempts, which every saved config carries, resolve to the new default
/// of 16.
pub const MAX_CRATE_WAIT_WINDOW_SECONDS: u32 = 3600;

/// Seconds the gate waits in total: the sum of the `attempts - 1` waits between
/// attempts, the first `initial` seconds and each later one double the one
/// before, up to `cap`. The generated gate adds up to 20% random jitter to each
/// wait, so the real window can run that much longer.
pub fn crate_wait_window_seconds(attempts: u32, initial: u32, cap: u32) -> u64 {
    let mut wait = u64::from(initial.max(1));
    let cap = u64::from(cap.max(initial.max(1)));
    let mut total = 0;
    for _ in 1..attempts {
        total += wait;
        wait = (wait * 2).min(cap);
    }
    total
}

/// Directory the generated orb source is written to, relative to the repo root.
pub const DEFAULT_ORB_DIR: &str = "orb";

/// How the generated Dockerfile gets the binary into the image. One of
/// `binstall`, `apt`, `local` — see `commands::generate::InstallMethod`.
pub const DEFAULT_INSTALL_METHOD: &str = "binstall";

/// Runtime stage image for the generated Dockerfile.
pub const DEFAULT_BASE_IMAGE: &str = "debian:13-slim";

/// Runtime stage image when the MCP feature is enabled. `build_mcp_server`
/// compiles the MCP server at runtime via `gen-orb-mcp generate --format
/// binary`, so the executor needs a Rust toolchain (cargo) present.
pub const MCP_DEFAULT_BASE_IMAGE: &str = "rust:1-slim-trixie";

/// Image for the Rust `builder` stage (Binstall method) that `cargo install`s
/// the binary.
pub const DEFAULT_BUILDER_IMAGE: &str = "rust:1-slim-trixie";

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct OrbSection {
    pub binary: Option<String>,
    /// What the orb and its image are called when that is not the binary's
    /// name: the `<namespace>/<name>` published, the
    /// `<docker_namespace>/<name>` image the release pushes, the executor's
    /// image name and the example's orb alias. The jobs
    /// still run `binary`, and the Dockerfile still installs
    /// `package`/`binary`. Unset means the orb is named `binary`.
    pub name: Option<String>,
    pub namespaces: Option<Vec<String>>,
    /// Directory the orb source is generated into, relative to the repo root.
    /// Carries [`DEFAULT_ORB_DIR`] rather than "unset" — see the note on
    /// [`crate_wait_attempts`](Self::crate_wait_attempts).
    pub orb_dir: String,
    /// Runtime stage image for the generated Dockerfile. Set a pinned
    /// `…@sha256:…` here so the digest survives regeneration (Renovate tracks
    /// it in this file). Defaults to [`DEFAULT_BASE_IMAGE`], corrected to
    /// [`MCP_DEFAULT_BASE_IMAGE`] when `[ci] mcp` is on and this still carries
    /// the plain default — `build_mcp_server` needs cargo in the executor.
    pub base_image: String,
    /// Image for the Rust `builder` stage (Binstall method) that `cargo install`s
    /// the binary. Set a pinned `rust:…@sha256:…` here so the digest survives
    /// regeneration (Renovate tracks it in this file). Defaults to
    /// [`DEFAULT_BUILDER_IMAGE`].
    pub builder_image: String,
    /// The crate to `cargo install` when it is not named after the binary
    /// (`binstall` install method only). `binary` is what the orb runs;
    /// `package` is the crate that provides it, set only when the two differ,
    /// e.g. `package = "jci-audit"` with `binary = "jci-audit-ci"`. When set,
    /// the Dockerfile runs `cargo install <package> --bin <binary>` and waits
    /// for crates.io to serve `<package>`. Unset means the crate is named
    /// `binary`.
    pub package: Option<String>,
    /// circleci-cli version to install into the generated Docker image. This is a
    /// version *override* only — it does not control *whether* the CLI is
    /// installed. Binaries that intrinsically need the CLI (those exposing a
    /// circleci-using subcommand, e.g. `ensure-orb-registered`) always get it, at
    /// `DEFAULT_CIRCLECI_CLI_VERSION` when this is unset — so removing this key
    /// cannot silently drop the CLI. Set it (Renovate-tracked) to pin/update the
    /// version, or to opt a consumer's own binary into bundling the CLI.
    ///
    /// Deliberately still `Option` while the settings around it carry real
    /// defaults: because a recorded version is *also* an opt-in, materialising
    /// one would bundle the CLI into every executor that never asked for it.
    /// `init` records it only for a binary that intrinsically needs the CLI.
    pub circleci_cli_version: Option<String>,
    /// How the generated Dockerfile obtains the binary: `binstall`, `apt` or
    /// `local`. Defaults to [`DEFAULT_INSTALL_METHOD`]; an unrecognised value
    /// is warned about and treated as `binstall`.
    pub install_method: String,
    /// Extra apt packages installed in the generated Docker image's runtime stage.
    /// Use for tools that need build dependencies at runtime (e.g. a tool that
    /// compiles code via `cargo` needs libssl-dev + pkg-config).
    pub apt_packages: Option<Vec<String>>,
    /// Extra cargo tools to install into the executor image (Binstall method
    /// only). Each entry is a crate name (`"cargo-audit"`), or `"crate:binary"`
    /// when the installed binary name differs from the crate name
    /// (`"rsign2:rsign"` installs crate `rsign2` and exposes its binary as
    /// `rsign`). Either form takes an optional `"@version"` suffix
    /// (`"cargo-audit@0.21.0"`, `"rsign2:rsign@2.1.0"`) to pin an exact
    /// version instead of floating to whatever's latest on crates.io at
    /// container-build time. The generated Dockerfile installs `cargo-binstall`
    /// in the builder stage, `cargo binstall`s these crates (pinned entries as
    /// `crate@version`), and copies their binaries into the runtime stage. Use
    /// for orbs whose executor orchestrates other cargo tools (e.g. a security
    /// gate needs `cargo-audit` and `cargo-deny` on PATH).
    pub cargo_tools: Option<Vec<String>>,
    /// Rustup components to pre-install in the executor image (`binstall` and
    /// `local` install methods), e.g. `["llvm-tools-preview"]` for an orb that
    /// wraps `cargo-llvm-cov`. Without this, a tool that needs a component
    /// downloads it on every job run. Added with `rustup component add` as root
    /// in the runtime stage, so the runtime `base_image` must provide `rustup`
    /// (the official `rust:` images do) and the component is installed for
    /// that image's default toolchain only.
    pub rustup_components: Option<Vec<String>>,
    pub home_url: Option<String>,
    pub source_url: Option<String>,
    /// Subcommand names whose generated jobs include a set_https_remote step.
    /// Persisted here so `generate` can reproduce the same output without re-supplying the flag.
    pub git_push_subcommands: Option<Vec<String>>,
    /// Hand-authored orb files the generator does **not** produce but that must be
    /// kept — paths relative to the orb root (e.g. `src/commands/build_container.yml`,
    /// `src/jobs/build_container.yml`, `src/scripts/build-container.sh`). These
    /// "authorise" custom commands/jobs/scripts so the prune step preserves them
    /// instead of deleting them as orphans. The orb tree is otherwise treated as
    /// fully owned by (CLI subcommands ∪ config): anything in the generated dirs
    /// that is neither generated nor listed here is pruned.
    pub custom_files: Option<Vec<String>>,
    /// Generate even when the binary's `--help` declares an option or argument
    /// the parser could not turn into an orb parameter.
    ///
    /// Generation fails on such a declaration by default: the alternative is a
    /// job that silently cannot supply an input the CLI requires (#240/#241/#242).
    /// Set this to `true` to ship in spite of the gap — the missing input is
    /// then logged as a warning — while the generator is taught the shape.
    pub allow_unparsed_help: Option<bool>,
    /// How many times the generated Dockerfile tries `cargo install` while
    /// waiting for crates.io to serve the version being released.
    ///
    /// The container is built from the crate that was just published, so it
    /// races the sparse index. The wait between tries starts at
    /// `crate_wait_seconds` and doubles up to `crate_wait_max_seconds`, so a
    /// long window costs few requests. When the gate expires the release stalls
    /// half-published — crate on crates.io, no container, no orb — so raise
    /// this (or the waits) if a release keeps outrunning it.
    ///
    /// Unlike the `Option` fields around it this carries a real default rather
    /// than "unset", so a saved config states the value in force and gives the
    /// consumer the knob already written out. Floored at 1 and lowered, if
    /// need be, so the whole wait stays within
    /// [`MAX_CRATE_WAIT_WINDOW_SECONDS`].
    pub crate_wait_attempts: u32,
    /// Seconds before the second try; each later wait doubles. Floored at 1 —
    /// a zero would spin — and capped at [`MAX_CRATE_WAIT_INTERVAL_SECONDS`].
    pub crate_wait_seconds: u32,
    /// Ceiling on the wait between two tries, so a long window is a few slow
    /// requests, not many fast ones. Never below `crate_wait_seconds`, and
    /// capped at [`MAX_CRATE_WAIT_INTERVAL_SECONDS`].
    pub crate_wait_max_seconds: u32,
}

impl OrbSection {
    /// The configured `name` when it differs from `binary`; `None` when the
    /// orb is named after the binary.
    ///
    /// The name lands in YAML, shell and image references, so it is held to
    /// lowercase letters and digits, joined by single `-` or `_`.
    pub fn distinct_name(&self, binary: &str) -> anyhow::Result<Option<String>> {
        let Some(name) = super::non_empty(self.name.clone()) else {
            return Ok(None);
        };
        if name == binary {
            return Ok(None);
        }
        let valid = name.split(['-', '_']).all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
        if !valid {
            anyhow::bail!(
                "invalid [orb] name {name:?}: an orb name uses lowercase letters and digits, \
                 separated by single `-` or `_`"
            );
        }
        Ok(Some(name))
    }
}

/// Hand-written because `derive(Default)` would give the crate-wait settings
/// `u32::default()` — zero — which as an attempt count means "never wait" and
/// as an interval means "spin", and the image settings `String::default()` —
/// empty — which is an unbuildable `FROM`. The defaults are the constants
/// above, and this impl is what `#[serde(default)]` uses for a config that
/// omits them.
impl Default for OrbSection {
    fn default() -> Self {
        Self {
            binary: None,
            name: None,
            namespaces: None,
            orb_dir: DEFAULT_ORB_DIR.to_string(),
            base_image: DEFAULT_BASE_IMAGE.to_string(),
            builder_image: DEFAULT_BUILDER_IMAGE.to_string(),
            package: None,
            circleci_cli_version: None,
            install_method: DEFAULT_INSTALL_METHOD.to_string(),
            apt_packages: None,
            cargo_tools: None,
            rustup_components: None,
            home_url: None,
            source_url: None,
            git_push_subcommands: None,
            custom_files: None,
            allow_unparsed_help: None,
            crate_wait_attempts: DEFAULT_CRATE_WAIT_ATTEMPTS,
            crate_wait_seconds: DEFAULT_CRATE_WAIT_SECONDS,
            crate_wait_max_seconds: DEFAULT_CRATE_WAIT_MAX_SECONDS,
        }
    }
}

#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct SubcommandConfig {
    pub generate_job: Option<bool>,
    /// When true, the subcommand is reserved as interactive/CLI-only and is FULLY
    /// excluded from orb generation — no job, no command, no script (and, for a
    /// parent, its whole subtree). Stronger than `generate_job = false`, which
    /// drops only the job. Unset falls back to a built-in default: `init` and
    /// `config` are interactive by default; set `false` to expose them in CI.
    pub interactive: Option<bool>,
    pub param: Option<IndexMap<String, ParamOverride>>,
    /// Names for the subcommand's short-only options (`-f` with no `--force`),
    /// keyed by the short flag: `[subcommand.check.short_param] f = "force"`.
    ///
    /// A short-only option has no long form to name its orb parameter after.
    /// The generator derives one from the first word of the description where
    /// that works; set an entry here to choose the name, or to supply one where
    /// nothing usable can be derived (generation fails until you do).
    pub short_param: Option<IndexMap<String, String>>,
    /// Curated display name for the command's `run` step. When unset, the
    /// generator falls back to the command's short about (the first sentence
    /// of its `--help`), then to the bare subcommand name.
    pub label: Option<String>,
    /// Set `false` to stop this subcommand's repeatable `verbose`/`quiet`
    /// pair (clap-verbosity-flag's own two Count args) from being merged
    /// into one `log_level` enum parameter. Merging is the default: it
    /// matches the naming convention used org-wide, but is a name-based
    /// heuristic — a CLI whose `--verbose`/`--quiet` mean something other
    /// than clap-verbosity-flag's linked counter pair can opt out here.
    pub merge_verbosity: Option<bool>,
    /// When true, this subcommand's own `check` boolean flag is baked into
    /// its generated script as a literal, unconditional `--check` — never
    /// exposed as a forwarded orb parameter on either the command or the
    /// job. Mirrors the safety property `check_ci_wiring`
    /// (`build_check_ci_wiring_step`) already gives every orb-producing
    /// job's own `update --check` invocation: a check-only flag baked in
    /// this way can never be silently dropped or overridden by a consumer,
    /// because it isn't consumer-controlled at all (gen-circleci-orb#350).
    pub hardcode_check: Option<bool>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct ParamOverride {
    pub default: Option<String>,
    /// Explicit orb-facing parameter key for this param, overriding both the
    /// bare CLI flag name and any automatic restricted-name renaming
    /// (`name` -> `{subcommand}_name`). The escape hatch for a
    /// `resolve_command_param_name` renamed-key collision
    /// (gen-circleci-orb#412) — always available via `gen-circleci-orb.toml`,
    /// even when the consumer doesn't control the underlying CLI.
    pub orb_name: Option<String>,
    /// When true, this param's generated job gains a `<key>_env_var`/
    /// `<key>_source_file` pair letting a consumer resolve its value at
    /// runtime from an attached workspace file, instead of only a
    /// pipeline-compile-time literal — for a param whose real value (e.g. a
    /// release version) is only known once an earlier job in the same
    /// pipeline has run. See `render::build_workspace_sourced_params` and
    /// `render::render_command_script_content`'s fallback codegen for a
    /// flagged param. Unset/false: no change to the existing, unconditional
    /// literal-only behavior.
    pub workspace_sourced: Option<bool>,
}

/// A composed job assembled from the tool's own generated commands plus optional
/// custom `run` steps and third-party orb steps.
///
/// Two authoring modes are supported:
///
/// * **Simple** — set [`steps`](Self::steps) to a list of command names. Each is
///   invoked in sequence with its parameters wired through from auto-detected
///   shared job parameters. This is what `config add-job-group` writes.
/// * **Rich** — set [`step`](Self::step) to an ordered list of [`JobGroupStep`]
///   values (built-ins, tool commands with explicit values, third-party orb
///   steps, custom `run` steps) and declare job parameters explicitly via
///   [`parameter`](Self::parameter). Use this to build goal-oriented jobs such as
///   `sync_and_publish`.
///
/// When [`step`](Self::step) is present it takes precedence over
/// [`steps`](Self::steps).
#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct JobGroup {
    pub name: String,
    pub description: Option<String>,
    /// Simple-mode command sequence (command names).
    #[serde(default)]
    pub steps: Vec<String>,
    /// Simple-mode explicit parameter selection (omit for auto-detected shared params).
    pub params: Option<Vec<String>>,
    /// Executor to run the job in (defaults to `default`).
    pub executor: Option<String>,
    /// Rich-mode explicit job parameter declarations.
    pub parameter: Option<Vec<JobGroupParam>>,
    /// Rich-mode ordered step list. Takes precedence over [`steps`](Self::steps).
    pub step: Option<Vec<JobGroupStep>>,
}

/// An explicitly declared job-level parameter for a rich-mode [`JobGroup`].
#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct JobGroupParam {
    pub name: String,
    /// CircleCI parameter type (default: `string`).
    #[serde(rename = "type")]
    pub param_type: Option<String>,
    pub default: Option<String>,
    pub description: Option<String>,
    /// Allowed values, rendered as an `enum` parameter (implies
    /// `type = "enum"` when `type` is unset). Needed to wire a job parameter
    /// into a command's enum argument, which CircleCI type-checks (#457).
    #[serde(rename = "enum", default, skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<String>>,
}

/// A single step in a rich-mode [`JobGroup`].
///
/// Exactly one of the discriminant fields should be set:
///
/// * [`builtin`](Self::builtin) — a built-in step (`checkout`, `attach_workspace`,
///   or `store_artifacts` / `store_test_results` with their arguments in
///   [`with`](Self::with)).
/// * [`command`](Self::command) — invoke a tool-generated orb command (e.g. `prime`),
///   or the synthetic `set_https_remote` command. Parameter values come from
///   [`with`](Self::with) (literals or `<< parameters.x >>` references); when
///   omitted the command's parameters are wired through by name.
/// * [`orb`](Self::orb) — invoke a third-party orb command (e.g. `toolkit/setup`),
///   with values from [`with`](Self::with).
/// * [`run`](Self::run) — a custom `run` step whose name is this field's value,
///   shell body is [`script`](Self::script), and env block is
///   [`environment`](Self::environment).
///
/// Every option of a [`command`](Self::command) step must be addressed: set in
/// [`with`](Self::with) (pinned to a literal, or exposed as
/// `<< parameters.x >>`) or listed in [`defaults`](Self::defaults).
///
/// [`requires_git_auth`](Self::requires_git_auth) is orthogonal to the above —
/// it can be set on any step kind, not just one of the discriminants.
#[derive(Debug, Default, Clone, Deserialize, Serialize, PartialEq)]
pub struct JobGroupStep {
    pub builtin: Option<String>,
    pub command: Option<String>,
    pub orb: Option<String>,
    pub run: Option<String>,
    pub script: Option<String>,
    /// When a custom `run` step runs: `always`, `on_success` (CircleCI's
    /// default) or `on_fail`, rendered as the step's `when:`. Valid only with
    /// [`run`](Self::run): CircleCI accepts `when` on a `run` step but not on
    /// the invocation of an orb command, so setting it on any other kind of
    /// step is an error (gen-circleci-orb#503).
    pub when: Option<String>,
    /// Arguments of the step. On a `command` or `orb` step these are the
    /// command's parameters; on a `builtin` step only `store_artifacts`
    /// (`path`, `destination`) and `store_test_results` (`path`) take
    /// arguments, and any other built-in rejects `with` (gen-circleci-orb#527).
    pub with: Option<IndexMap<String, String>>,
    /// Name of a job parameter that gates the step: it runs only when that
    /// parameter is set (a non-empty string, or `true`), rendered as a
    /// CircleCI `when: {condition: << parameters.x >>}` block around the step.
    /// The parameter must be declared in the job group's `parameter` list
    /// (gen-circleci-orb#527).
    pub condition: Option<String>,
    /// For a `command` step: options of the command deliberately left at the
    /// command's own default, named as `with` names them (the command's
    /// orb-facing parameter names). Every option of the invoked command must be
    /// pinned or exposed in [`with`](Self::with) or listed here, or `generate`
    /// fails. It is also an error to list a name that is not an option of the
    /// command, or one that `with` also sets (gen-circleci-orb#501).
    pub defaults: Option<Vec<String>>,
    pub environment: Option<IndexMap<String, String>>,
    /// Marks a step as needing the authenticated git remote CircleCI's
    /// checkout injects, before a later `set_https_remote` step strips it.
    /// `builtin = "checkout"` gets this implicitly. See
    /// `validate_job_group_steps` for the enforced ordering rule and
    /// the bug history behind it (gen-orb-mcp#266, #288).
    pub requires_git_auth: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ExtraJob {
    pub name: String,
    pub yaml: String,
}
