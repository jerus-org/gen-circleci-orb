use anyhow::Result;

use crate::output_writer;

pub struct PatchOpts {
    pub binary: String,
    /// What the orb and its image are called when not `binary`.
    pub name: Option<String>,
    /// The crate providing `binary` when it is named differently.
    pub package: Option<String>,
    /// One or more CircleCI namespaces to publish the orb under.
    /// Each namespace gets its own `gen-circleci-orb/ensure_orb_registered` workflow step and
    /// `orb-tools/publish: name: publish-orb-<ns>` workflow step.
    pub namespaces: Vec<String>,
    pub docker_namespace: String,
    pub orb_dir: String,
    pub build_workflow: String,
    pub release_workflow: String,
    pub requires_job: Option<String>,
    /// The tag prefix used by `toolkit/release_crate` (e.g. `"gen-orb-mcp-v"`).
    /// Used to filter the `orb-release:` workflow trigger and to strip the prefix
    /// when normalising `CIRCLE_TAG` for `orb-tools/publish`.
    pub crate_tag_prefix: String,
    pub orb_tools_version: String,
    pub docker_orb_version: String,
    pub docker_context: String,
    pub orb_context: String,
    /// Namespaces that should be registered as private orbs.
    /// A namespace listed here gets `private: true` in its `ensure_orb_registered` step.
    /// Visibility is set at orb creation time and cannot be changed afterwards.
    pub private_namespaces: Vec<String>,
    /// Version of jerus-org/gen-circleci-orb orb to pin in the orbs section.
    pub gen_circleci_orb_version: String,
    pub mcp: bool,
    /// Earliest orb version to include when priming prior-version snapshots.
    /// Passed to `gen-circleci-orb/build_mcp_server` as `earliest_version`.
    /// Only used when `mcp` is true.
    pub mcp_earliest_version: String,
    /// CircleCI context providing push authority for MCP server build + publish + save steps.
    /// Only used when `mcp` is true.
    pub mcp_context: Vec<String>,
    /// Version of the jerus-org/gen-orb-mcp orb to declare in the orbs section
    /// and invoke for build_mcp_server (Mechanism A: gen-orb-mcp owns the MCP
    /// build). Only used when `mcp` is true.
    pub gen_orb_mcp_orb_version: String,
    /// CircleCI context(s) the regenerate-orb job attaches when auto-record is
    /// enabled, supplying the signing material. Empty when auto-record is
    /// disabled (no context attached, and no end push job wired).
    pub record_contexts: Vec<String>,
    /// SSH key fingerprint (a public-key hash, not a secret) for the end-of-workflow
    /// push job. When non-empty, the push job loads this write key (and drops the
    /// read-only checkout key). Empty falls back to the ambient environment
    /// credentials (the push then fails on a read-only key, with guidance).
    pub record_push_ssh_fingerprint: String,
    /// CircleCI executor reference (e.g. `"toolkit/rust_env_rolling"`) the
    /// `build-binary` job compiles in. Empty falls back to the job's own bundled
    /// default executor (`rust_builder`, image `rust:latest`) — sufficient for
    /// most consumers. Set this to an executor with extra build tooling (e.g.
    /// libclang, for a bindgen-based `-sys` crate) when the default isn't
    /// enough; recommended to match whatever executor the consumer's other test
    /// jobs already use (e.g. the executor backing `[ci].requires_job`).
    pub build_executor: String,
    /// Gates `pack-orb`/`review-orb` — the pack/review re-validation of
    /// freshly-generated content. `true` (the default, preserving today's
    /// behavior for every existing consumer) keeps them in the validation
    /// workflow; `false` drops them, since generator regressions are instead
    /// caught by this crate's own test suite (the `generate_fixture` trycmd
    /// case + focused unit tests), not by production CI re-validating
    /// already-proven output on every PR (gen-circleci-orb#378).
    ///
    /// `build-binary`/`regenerate-orb` are independent of this flag alone —
    /// see `needs_generation_regen`: they also keep running whenever
    /// `[record]` is enabled (non-empty `record_contexts`), because that's
    /// the mechanism keeping `orb/src` in sync with the CLI and reviewable
    /// pre-merge, not a test (gen-circleci-orb#382). Only a consumer with
    /// neither `[record]` nor `test_generation` enabled sees the whole
    /// chain drop to `check-ci-wiring` alone. See gen-circleci-orb#367.
    pub test_generation: bool,
    /// Bash-glob branch-name pattern(s) selecting which merged PRs get the
    /// check-only post-merge chain in `post_merge_workflow`/
    /// `post_merge_ci_file` (build, `generate --check`, pack, review; never a
    /// record or push). Empty disables the post-merge chain entirely. See
    /// gen-circleci-orb#462.
    pub post_merge_branch_patterns: Vec<String>,
    /// Bash-glob pattern(s) for PR branches on which the validation
    /// workflow's build-binary/regenerate-orb/pack-orb/review-orb are skipped
    /// through branch `filters:` (no container starts), because the
    /// post-merge check covers them. Empty skips nothing.
    pub validation_skip_patterns: Vec<String>,
    /// Job in `release_workflow` (release.yml) that must require the managed
    /// release gate (build, `generate --check`, pack, review). Empty leaves
    /// release.yml untouched. See gen-circleci-orb#462 (D5).
    pub release_gate_before: String,
    /// Name of the workflow (within `post_merge_ci_file`) the check-only
    /// jobs are added to. Only meaningful when
    /// `post_merge_branch_patterns` is non-empty.
    pub post_merge_workflow: String,
    /// CI file (relative to the CI directory) containing
    /// `post_merge_workflow`. Only meaningful when
    /// `post_merge_branch_patterns` is non-empty.
    pub post_merge_ci_file: String,
    /// Explicit job name(s) for the post-merge chain's first job to wait on,
    /// overriding the `pre_existing_job_names` auto-detect (which requires
    /// EVERY job currently in the workflow — wrong the moment a consumer
    /// places a job after the post-merge chain that must instead run after
    /// it, e.g. a Renovate-PR-rebase-label step gated on the chain's own
    /// push). Empty keeps the auto-detect default.
    pub post_merge_requires: Vec<String>,
}

pub struct PatchReport {
    pub insertions: Vec<String>,
    pub skipped: Vec<String>,
    /// Diagnostics surfaced during a re-sync (`resync_build`): content the strip
    /// kept because it was not recognised as gen-circleci-orb-managed, yet sat
    /// inside a managed-marker region. Preserved, but flagged for operator review.
    pub warnings: Vec<String>,
}

/// Marker comment opening a gen-circleci-orb-managed block in a consumer's
/// config. The markers are advisory: `update` re-syncs the managed items by
/// matching them by content (the orbs entry, the `orb-release` workflow, and the
/// validation jobs it generates), not by deleting whatever sits between the
/// markers. The consumer's own jobs/customizations are preserved whether they
/// sit outside or inside a marker region — content kept inside a region that
/// was not recognised as ours is additionally surfaced as a warning.
pub(crate) const MANAGED_BEGIN: &str =
    "# >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')";
/// Marker comment closing a gen-circleci-orb-managed block.
pub(crate) const MANAGED_END: &str = "# <<< gen-circleci-orb";

fn managed_begin(indent: &str) -> String {
    format!("{indent}{MANAGED_BEGIN}")
}
fn managed_end(indent: &str) -> String {
    format!("{indent}{MANAGED_END}")
}

/// Patch a build/validation CircleCI config string.
/// Returns the modified content and a report of what was changed or skipped.
pub fn patch_build(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let mut report = PatchReport {
        insertions: vec![],
        skipped: vec![],
        warnings: vec![],
    };
    let mut lines: Vec<String> = content.lines().map(ToString::to_string).collect();

    // Order matters: all three insert at the END of the `orbs:` section, so the
    // call order fixes the resulting layout. The UNMARKED pins (gen-orb-mcp,
    // orb-tools) must go in before the MANAGED gen-circleci-orb block, because
    // that is the layout `resync_build` produces — `strip_managed` removes only
    // the managed block, leaving the unmarked pins in place, and the block is
    // then re-inserted at the section end (i.e. after them). Inserting the
    // managed block first here would make `patch_build` (what `init` writes)
    // differ from `resync_build` (what `update --check` gates on), so every new
    // consumer repo's first orb PR would fail CI on wiring drift it never
    // introduced.
    patch_step0b_gen_orb_mcp_orb(content, &mut lines, opts, &mut report);
    patch_step1_orb_tools(content, &mut lines, opts, &mut report);
    patch_step0_gen_circleci_orb_orb(content, &mut lines, opts, &mut report);
    patch_step2_build_regen_jobs(content, &mut lines, opts, &mut report);
    patch_step3_pack_validate(content, &mut lines, opts, &mut report);
    patch_step5_orb_release_workflow(content, &mut lines, opts, &mut report);

    let mut output = lines.join("\n");
    if content.ends_with('\n') {
        output.push('\n');
    }
    (output, report)
}

/// As `patch_build`, but when `[post_merge_regen]` targets `config.yml`
/// itself, also inserts that block on the same content. Mirrors
/// `resync_build_composed`'s composition for the fresh-`init` (insert-only)
/// path. A no-op addition when `post_merge_ci_file` names a different file
/// (or the feature is off) — `patch_post_merge_regen` itself no-ops then.
fn patch_build_composed(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let (out, mut report) = patch_build(content, opts);
    if opts.post_merge_ci_file == "config.yml" {
        let (out, pm_report) = patch_post_merge_regen(&out, opts);
        report.insertions.extend(pm_report.insertions);
        report.skipped.extend(pm_report.skipped);
        report.warnings.extend(pm_report.warnings);
        return (out, report);
    }
    (out, report)
}

fn insert_block_at(lines: &mut Vec<String>, pos: usize, block: &[String]) {
    for (i, l) in block.iter().enumerate() {
        lines.insert(pos + i, l.clone());
    }
}

/// Names of the orb-managed jobs in a consumer's validation workflow — used by
/// the name-set fallback when a config has no managed-block markers yet.
const MANAGED_VALIDATION_JOBS: &[&str] = &[
    "build-binary",
    "regenerate-orb",
    "check-ci-wiring",
    "pack-orb",
    "review-orb",
    "push-orb",
];

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Re-sync a consumer's config to the current generator flow: strip the existing
/// gen-circleci-orb-managed content and re-insert it fresh — with markers — via
/// `patch_build`. Everything outside the managed content (the consumer's own jobs,
/// params and customizations) is preserved. Any warnings raised by the strip (for
/// unrecognised content found inside a managed-marker region) are folded into the
/// report.
pub fn resync_build(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let (stripped, warnings) = strip_managed(content);
    let (out, mut report) = patch_build(&stripped, opts);
    report.warnings.extend(warnings);
    (out, report)
}

/// As `resync_build`, but when `[post_merge_regen]` targets `config.yml`
/// itself (rather than a dedicated file), also resyncs that block on the same
/// content — composing the two managed regions in one file. A no-op addition
/// when `post_merge_ci_file` names a different file (or the feature is off):
/// `resync_build`'s own strip already recognises and removes a stray
/// post-merge-regen block from `config.yml` in that case (via
/// `MANAGED_POST_MERGE_REGEN_JOBS`), and nothing re-inserts it here.
pub fn resync_build_composed(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let (out, mut report) = resync_build(content, opts);
    if opts.post_merge_ci_file == "config.yml" {
        let (out, pm_report) = patch_post_merge_regen(&out, opts);
        report.insertions.extend(pm_report.insertions);
        report.skipped.extend(pm_report.skipped);
        report.warnings.extend(pm_report.warnings);
        return (out, report);
    }
    (out, report)
}

/// Strip gen-circleci-orb-managed content so it can be re-inserted fresh.
///
/// Removal is authorised by CONTENT, never by marker position: we delete only the
/// items we generate — the `gen-circleci-orb:` orbs entry, the `orb-release:`
/// workflow, and validation jobs whose `name:` is in `MANAGED_VALIDATION_JOBS` —
/// each bounded by its own indentation (the same locate-by-name → indentation-block
/// approach used by gen-orb-mcp's migration applicator). Managed-marker comments
/// are advisory: we drop them wherever they appear, but a damaged, partial or
/// missing marker can never cause us to consume adjacent user content. Anything
/// kept while inside a marker region that we did not recognise is reported as a
/// warning (preserved, but flagged for review).
///
/// Spacing follows the same rule: a removal closes the one blank it left, and
/// every other blank is the consumer's. `update --check` compares byte for
/// byte, so any reflow reads as drift nobody caused (#273).
///
/// This strips every managed job name, which is right for `config.yml`. A file
/// holding only one kind of managed job uses `strip_managed_jobs` instead.
fn strip_managed(content: &str) -> (String, Vec<String>) {
    strip_managed_jobs(content, &ALL_MANAGED_JOBS)
}

/// Every job name the generator emits, in any file.
const ALL_MANAGED_JOBS: [&[&str]; 3] = [
    MANAGED_VALIDATION_JOBS,
    MANAGED_POST_MERGE_REGEN_JOBS,
    MANAGED_RELEASE_GATE_JOBS,
];

/// As `strip_managed`, but a job is removed only when its `name:` is in one
/// of `owned`: the names the generator emits into this file. In release.yml or
/// a dedicated post-merge file, a consumer job that happens to share a name
/// with a validation job (e.g. its own `build-binary`) is the consumer's, and
/// stays.
fn strip_managed_jobs(content: &str, owned: &[&[&str]]) -> (String, Vec<String>) {
    let lines: Vec<&str> = content.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut warnings: Vec<String> = Vec::new();
    let mut in_marked_region = false;
    let mut gap_open = false;
    let mut i = 0;
    while i < lines.len() {
        // A marker, a block we own, or the consumer's — each decided elsewhere.
        if let Some(region_open) = marker_toggle(lines[i]) {
            in_marked_region = region_open;
            gap_open |= ends_blank(&out);
            i += 1;
        } else if let Some(next) = managed_item_end(&lines, i, owned) {
            gap_open |= ends_blank(&out);
            i = next;
        } else {
            // Any kept line shuts the gap, so a run of blanks loses only its first.
            if !(gap_open && is_blank(lines[i])) {
                keep_line(lines[i], in_marked_region, &mut out, &mut warnings);
            }
            gap_open = false;
            i += 1;
        }
    }
    if gap_open && ends_blank(&out) {
        out.pop();
    }
    let mut stripped = out.join("\n");
    if content.ends_with('\n') {
        stripped.push('\n');
    }
    (stripped, warnings)
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

fn ends_blank(out: &[String]) -> bool {
    out.last().is_some_and(|line| is_blank(line))
}

/// `Some(true)` for a begin marker, `Some(false)` for an end marker.
///
/// Marker comments are advisory only: they are dropped (`patch_build` re-inserts
/// a fresh pair) and the region is tracked so unrecognised content inside it can
/// be flagged — but a marker never authorises a deletion by position.
fn marker_toggle(line: &str) -> Option<bool> {
    let trimmed = line.trim_start();
    if trimmed.starts_with(MANAGED_BEGIN) {
        Some(true)
    } else if trimmed.starts_with(MANAGED_END) {
        Some(false)
    } else {
        None
    }
}

/// Index just past the generator-owned item starting at `i`, or `None` when the
/// line is not the start of one.
///
/// This is the whole authority to delete: each arm names content we generate and
/// bounds it by its own indentation. Nothing here consults the markers.
fn managed_item_end(lines: &[&str], i: usize, owned: &[&[&str]]) -> Option<usize> {
    let line = lines[i];
    let trimmed = line.trim_start();

    // (1) the gen-circleci-orb orbs entry — a single line.
    if trimmed.starts_with("gen-circleci-orb: ") {
        return Some(i + 1);
    }

    // (2) the orb-release workflow — its header plus the indented body.
    if line.trim_end() == "  orb-release:" {
        return Some(indented_block_end(lines, i + 1, 4));
    }

    // (3) a managed validation job block — a 6-space job invocation whose
    // `name:` is in the managed set; the `- ` line plus its continuation.
    if indent_of(line) == 6 && trimmed.starts_with("- ") {
        let end = indented_block_end(lines, i + 1, 7);
        if block_is_managed_job(&lines[i..end], owned) {
            return Some(end);
        }
    }

    None
}

/// Index just past a run of lines that are empty or indented at least `indent`.
fn indented_block_end(lines: &[&str], mut i: usize, indent: usize) -> usize {
    while i < lines.len() && (lines[i].is_empty() || indent_of(lines[i]) >= indent) {
        i += 1;
    }
    i
}

/// Keep a line. If it sits inside a managed-marker region but was not one of our
/// items, surface it: preserved, but the operator should know custom content
/// lives in a managed block (or that a marker is damaged).
fn keep_line(
    line: &str,
    in_marked_region: bool,
    out: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    let trimmed = line.trim_start();
    if in_marked_region && !trimmed.is_empty() {
        warnings.push(format!(
            "kept unrecognised content inside a gen-circleci-orb managed region (preserved, review): {trimmed}"
        ));
    }
    out.push(line.to_string());
}

fn block_is_managed_job(block: &[&str], owned: &[&[&str]]) -> bool {
    block.iter().any(|l| {
        let t = l.trim_start();
        owned
            .iter()
            .flat_map(|names| names.iter())
            .any(|n| t == format!("name: {n}"))
    })
}

/// Whether the top-level `orbs:` section already declares `key` (e.g.
/// `gen-circleci-orb`). Only the section's own entries count: the same text
/// elsewhere in the file, such as a job parameter
/// `crates: "gen-circleci-orb:gen-circleci-orb-v"`, is not a pin, and must not
/// stop the pin being added.
fn orbs_declares(content: &str, key: &str) -> bool {
    let mut in_orbs = false;
    let mut entry_indent: Option<usize> = None;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - trimmed.len();
        if indent == 0 {
            in_orbs = line.trim_end() == "orbs:";
            entry_indent = None;
            continue;
        }
        if !in_orbs {
            continue;
        }
        // The first entry fixes the section's indentation; deeper lines
        // belong to an inline orb definition, not to `orbs:` itself.
        let entry = *entry_indent.get_or_insert(indent);
        if indent == entry
            && trimmed
                .strip_prefix(key)
                .is_some_and(|rest| rest.starts_with(':'))
        {
            return true;
        }
    }
    false
}

fn patch_step0_gen_circleci_orb_orb(
    content: &str,
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    report: &mut PatchReport,
) {
    let version = &opts.gen_circleci_orb_version;
    let orb_entry = format!("  gen-circleci-orb: jerus-org/gen-circleci-orb@{version}");
    if orbs_declares(content, "gen-circleci-orb") {
        report.skipped.push("gen-circleci-orb orb".to_string());
    } else if let Some(pos) = find_section_end(lines, "orbs:") {
        let block = vec![managed_begin("  "), orb_entry, managed_end("  ")];
        insert_block_at(lines, pos, &block);
        report.insertions.push("gen-circleci-orb orb".to_string());
    }
}

/// Declare the jerus-org/gen-orb-mcp orb when the MCP feature is enabled, so the
/// build_mcp_server job (Mechanism A) resolves. Skips if the consumer already
/// declares the orb (a hand-authored pin is respected).
///
/// Inserted UNMARKED (a plain orbs entry, like `orb-tools`), NOT wrapped in
/// gen-circleci-orb managed markers: `strip_managed` only recognises the
/// `gen-circleci-orb:` entry, so a marked `gen-orb-mcp:` block would be flagged
/// "unrecognised" on every resync (not round-trip stable, #155 Gap B). Leaving it
/// unmarked also lets Renovate own the version pin (public orb) without the
/// generator overwriting the bump on the next `update`.
fn patch_step0b_gen_orb_mcp_orb(
    content: &str,
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    report: &mut PatchReport,
) {
    if !opts.mcp {
        return;
    }
    let version = &opts.gen_orb_mcp_orb_version;
    let orb_entry = format!("  gen-orb-mcp: jerus-org/gen-orb-mcp@{version}");
    if orbs_declares(content, "gen-orb-mcp") {
        report.skipped.push("gen-orb-mcp orb".to_string());
    } else if let Some(pos) = find_section_end(lines, "orbs:") {
        lines.insert(pos, orb_entry);
        report.insertions.push("gen-orb-mcp orb".to_string());
    }
}

fn patch_step1_orb_tools(
    content: &str,
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    report: &mut PatchReport,
) {
    let orb_entry = format!("  orb-tools: circleci/orb-tools@{}", opts.orb_tools_version);
    if orbs_declares(content, "orb-tools") {
        report.skipped.push("orb-tools orb".to_string());
    } else if let Some(pos) = find_section_end(lines, "orbs:") {
        lines.insert(pos, orb_entry);
        report.insertions.push("orb-tools orb".to_string());
    }
}

fn patch_step2_build_regen_jobs(
    content: &str,
    _lines: &mut Vec<String>,
    opts: &PatchOpts,
    report: &mut PatchReport,
) {
    if !needs_generation_regen(opts) {
        // pack_validate_steps (patch_step3) never emits build-binary/
        // regenerate-orb when needs_generation_regen is false (test_generation
        // off AND [record] disabled) — nothing was inserted or skipped, so
        // nothing to report.
        return;
    }
    // Detect either the old inline-job approach or the orb-reference approach.
    // Both are considered "already present" for idempotency — no inline job defs are
    // added any more; the workflow steps reference gen-circleci-orb orb jobs directly.
    let has_build = content.contains("build-binary:")
        || content.contains("gen-circleci-orb/build_rust_binary:");
    let has_regen =
        content.contains("regenerate-orb:") || content.contains("gen-circleci-orb/generate:");
    if has_build && has_regen {
        report
            .skipped
            .push("build-binary and regenerate-orb jobs".to_string());
    } else {
        // Nothing to insert — the workflow steps added by patch_step3 now reference
        // gen-circleci-orb orb jobs directly so no inline job definitions are needed.
        report
            .insertions
            .push("build-binary and regenerate-orb jobs".to_string());
    }
}

fn patch_step3_pack_validate(
    content: &str,
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    report: &mut PatchReport,
) {
    if content.contains("orb-tools/pack:") {
        report.skipped.push("workflow steps".to_string());
        return;
    }
    let step_block = pack_validate_steps(opts);
    if let Some(pos) = find_workflow_jobs_end(lines, &opts.build_workflow) {
        insert_block_at(lines, pos, &step_block);
    }
    report.insertions.push("workflow steps".to_string());
}

fn patch_step5_orb_release_workflow(
    content: &str,
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    report: &mut PatchReport,
) {
    if content.contains("  orb-release:") {
        report.skipped.push("orb-release workflow".to_string());
        return;
    }
    let wf_block = orb_release_workflow_section(opts);
    if let Some(pos) = find_section_end(lines, "workflows:") {
        insert_block_at(lines, pos, &wf_block);
    }
    report.insertions.push("orb-release workflow".to_string());
}

/// Job names emitted by `patch_post_merge_regen` — recognised by `strip_managed`
/// (via `managed_item_end`) alongside `MANAGED_VALIDATION_JOBS`, so a re-sync
/// removes and re-inserts them cleanly whether they live in a dedicated file or
/// (composed) inside `config.yml` alongside the validation block.
/// `post-merge-regenerate-orb` is the recording job the chain emitted before it
/// became check-only (gen-circleci-orb#462); it stays listed so `update` removes
/// it from existing configs.
const MANAGED_POST_MERGE_REGEN_JOBS: &[&str] = &[
    "post-merge-build-binary",
    "post-merge-check-orb",
    "post-merge-regenerate-orb",
    "post-merge-pack-orb",
    "post-merge-review-orb",
];

/// Job names emitted by `patch_release` for the release gate, recognised by
/// `strip_managed` so a re-sync of release.yml replaces them cleanly.
const MANAGED_RELEASE_GATE_JOBS: &[&str] = &[
    "release-gate-build-binary",
    "release-gate-check-orb",
    "release-gate-pack-orb",
    "release-gate-review-orb",
];

/// The release gate's last job: `[ci].release_gate_before` is made to require it.
const RELEASE_GATE_FINAL_JOB: &str = "release-gate-review-orb";

/// Patch an arbitrary CircleCI config string, adding the check-only post-merge
/// chain to `opts.post_merge_workflow`: build the binary, `generate --check`
/// against `main`, then pack and review the committed orb. It runs once, after
/// a qualifying PR merges, and never records or pushes — CI does not commit to
/// `main` (gen-circleci-orb#462). Drift fails the chain, and the fix reaches
/// `main` through a reviewed PR.
///
/// No-ops when `opts.post_merge_branch_patterns` is empty (feature off).
/// Idempotent: skips re-inserting when the block is already present.
///
/// Most consumers do not already run a post-merge workflow (see the
/// prerequisite in docs/post-merge-regeneration.md), so `content` may be
/// empty (a brand-new dedicated file), or already valid but missing the
/// named `workflow` or the orb pins the post-merge jobs need — all three are
/// created/added here rather than left as a silent no-op.
pub fn patch_post_merge_regen(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let mut report = PatchReport {
        insertions: vec![],
        skipped: vec![],
        warnings: vec![],
    };
    if opts.post_merge_branch_patterns.is_empty() {
        return (content.to_string(), report);
    }
    if content.contains("name: post-merge-build-binary") {
        report
            .skipped
            .push("post-merge check workflow steps".to_string());
        return (content.to_string(), report);
    }
    let is_fresh_file = content.trim().is_empty();
    let mut lines: Vec<String> = if is_fresh_file {
        vec!["version: 2.1".to_string()]
    } else {
        content.lines().map(ToString::to_string).collect()
    };

    // pack/review always run in the check-only chain, so orb-tools is always
    // needed.
    ensure_orb_pins(content, &mut lines, opts, true, &mut report);
    ensure_workflow_exists(&mut lines, &opts.post_merge_workflow);
    // Ensure the post-merge chain runs after every job already in the
    // workflow, without editing any of their blocks — unless
    // post_merge_requires overrides that (see its doc comment).
    let pre_existing = if opts.post_merge_requires.is_empty() {
        pre_existing_job_names(&lines, &opts.post_merge_workflow)
    } else {
        opts.post_merge_requires.clone()
    };

    let step_block = post_merge_regen_steps(opts, &pre_existing);
    let pos = insertion_point_after_required(&lines, &opts.post_merge_workflow, &pre_existing);
    insert_block_at(&mut lines, pos, &step_block);
    report
        .insertions
        .push("post-merge check workflow steps".to_string());

    settle_orbs_block_spacing(&mut lines);

    let mut output = lines.join("\n");
    if is_fresh_file || content.ends_with('\n') {
        output.push('\n');
    }
    (output, report)
}

/// Lay out the managed `orbs:` pin block the way a resync leaves it: the blank
/// line that separates `orbs:` from the next top-level section sits before the
/// block, not after it.
///
/// A resync strips the managed block and inserts it again at the end of
/// `orbs:`, which is past that blank line. A file created from scratch is
/// built the other way round (`workflows:` is added after the pins), so the
/// blank line ends up after the block. The two layouts differ only in that
/// blank line, but `update --check` compares text, so it failed straight after
/// the first `update` and the next `update` rewrote the file (#457).
fn settle_orbs_block_spacing(lines: &mut Vec<String>) {
    let begin = managed_begin("  ");
    let end = managed_end("  ");
    let Some(end_at) = lines.iter().position(|l| *l == end) else {
        return;
    };
    let Some(begin_at) = lines[..end_at].iter().rposition(|l| *l == begin) else {
        return;
    };
    let blank_after = lines.get(end_at + 1).is_some_and(String::is_empty);
    let section_follows = lines
        .get(end_at + 2)
        .is_some_and(|l| !l.is_empty() && indent_of(l) == 0);
    let blank_before = begin_at > 0 && lines[begin_at - 1].is_empty();
    if blank_after && section_follows && !blank_before {
        lines.remove(end_at + 1);
        lines.insert(begin_at, String::new());
    }
}

/// Effective job names (an explicit `name:` override when present, else the
/// job reference itself) of every job already in `workflow`, in document
/// order. Read-only: used so the post-merge chain can require these jobs,
/// never to edit them.
fn pre_existing_job_names(lines: &[String], workflow: &str) -> Vec<String> {
    job_entries_with_end(lines, workflow)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// `(effective name, end-index)` for every job entry in `workflow`'s job
/// list, in document order — `end` is one past the entry's last line, the
/// same bound `pre_existing_job_names` used to walk past each entry once.
/// Shared with `insertion_point_after_required`, which needs a specific
/// entry's end rather than just its name.
fn job_entries_with_end(lines: &[String], workflow: &str) -> Vec<(String, usize)> {
    job_entries(lines, workflow)
        .into_iter()
        .map(|(name, _, end)| (name, end))
        .collect()
}

/// `(effective name, start, end)` for every job entry in `workflow`'s job
/// list: `start` is the entry's `- ` line, `end` one past its last line.
fn job_entries(lines: &[String], workflow: &str) -> Vec<(String, usize, usize)> {
    let Some((jobs_start, jobs_end)) = find_workflow_jobs_bounds(lines, workflow) else {
        return Vec::new();
    };
    // Derived from the `jobs:` line's own indent, not a hardcoded constant —
    // `find_workflow_jobs_bounds` accepts more than one header indent, so a
    // fixed entry indent could silently miss every job under a form it
    // doesn't expect.
    let entry_indent = indent_of(&lines[jobs_start]) + 2;
    let mut entries = Vec::new();
    let mut i = jobs_start + 1;
    while i < jobs_end {
        if indent_of(&lines[i]) == entry_indent && lines[i].trim_start().starts_with("- ") {
            let mut end = i + 1;
            while end < jobs_end && (lines[end].is_empty() || indent_of(&lines[end]) > entry_indent)
            {
                end += 1;
            }
            // Only a name: at this job's own top-level indent counts as an
            // override — a nested one (e.g. under matrix parameters) does
            // not. An override inside an inline flow mapping isn't parsed;
            // the bare job reference is used instead.
            let param_indent = entry_indent + 4;
            let explicit_name = (i + 1..end).find_map(|j| {
                if indent_of(&lines[j]) != param_indent {
                    return None;
                }
                lines[j]
                    .trim_start()
                    .strip_prefix("name: ")
                    .map(|s| strip_trailing_comment(s.trim()).to_string())
            });
            let name = explicit_name.unwrap_or_else(|| job_name_from_dash_line(&lines[i]));
            entries.push((name, i, end));
            i = end;
        } else {
            i += 1;
        }
    }
    entries
}

/// Where the post-merge chain's managed block belongs: right after the last
/// (by document position) job named in `required`. When `required` is
/// empty — the workflow had no jobs yet, so `post_merge_requires` fell back
/// to an empty auto-detect (see `patch_post_merge_regen`) — or names no job
/// actually present, falls back to the absolute end of the job list, same
/// as before this function existed.
///
/// For the auto-detect default (`required` = every job already in the
/// workflow, from `pre_existing_job_names`), this is always exactly the
/// absolute end anyway — the last of "every job" IS the last job — so this
/// changes nothing for any consumer that hasn't set `[post_merge_regen].requires`.
/// It only matters once `requires` narrows the list, e.g. to let a
/// hand-added trailing job (gen-circleci-orb#405) end up positioned after
/// the block instead of wedged before it.
fn insertion_point_after_required(lines: &[String], workflow: &str, required: &[String]) -> usize {
    let jobs_end = find_workflow_jobs_end(lines, workflow).unwrap_or(lines.len());
    if required.is_empty() {
        return jobs_end;
    }
    job_entries_with_end(lines, workflow)
        .into_iter()
        .filter(|(name, _)| required.contains(name))
        .map(|(_, end)| end)
        .max()
        .unwrap_or(jobs_end)
}

/// The job reference/name portion of a workflow job-list dash line, e.g.
/// `- toolkit/x:` -> `toolkit/x`, `- lint` -> `lint`. Trailing comments are
/// stripped first.
fn job_name_from_dash_line(dash_line: &str) -> String {
    let rest = dash_line.trim_start().trim_start_matches("- ").trim();
    let rest = strip_trailing_comment(rest);
    match rest.find(':') {
        Some(idx) => rest[..idx].trim().to_string(),
        None => rest.to_string(),
    }
}

/// Strip a trailing ` #...` YAML comment (a `#` preceded by whitespace) from
/// `s`. Job references and names never legitimately contain a space, so the
/// first ` #` is unambiguously the start of a comment.
fn strip_trailing_comment(s: &str) -> &str {
    match s.find(" #") {
        Some(idx) => s[..idx].trim_end(),
        None => s,
    }
}

/// Insertion point for entries directly under a top-level `header:` section,
/// creating an empty section at the end of the file first when the header
/// doesn't exist yet — unlike `find_section_end`, which returns `None` in
/// that case. Used where the target file may be new or minimal (a dedicated
/// `[post_merge_regen]` file), where `config.yml`'s always-present `orbs:`/
/// `workflows:` sections make the non-creating version safe to use as-is.
fn find_or_create_section_end(lines: &mut Vec<String>, header: &str) -> usize {
    if find_top_level(lines, header).is_some() {
        return find_section_end(lines, header).unwrap_or(lines.len());
    }
    if lines.last().is_some_and(|l| !l.is_empty()) {
        lines.push(String::new());
    }
    lines.push(header.to_string());
    lines.len()
}

/// Ensure `workflow` exists as a top-level entry under `workflows:`, creating
/// the `workflows:` section itself first when the file doesn't have one yet.
/// Idempotent: a no-op when the workflow is already there.
fn ensure_workflow_exists(lines: &mut Vec<String>, workflow: &str) {
    let wf_line = format!("  {workflow}:");
    if lines.iter().any(|l| l.trim_end() == wf_line) {
        return;
    }
    let pos = find_or_create_section_end(lines, "workflows:");
    let block = vec![wf_line, "    jobs:".to_string()];
    insert_block_at(lines, pos, &block);
}

/// Ensure `orbs:` declares `gen-circleci-orb` (always — every managed job in
/// the file references it) and, when `with_orb_tools`, `orb-tools` (for the
/// pack/review jobs) — creating the `orbs:` section itself first when the
/// target file doesn't have one yet. Checks against `content` (the pre-mutation string), so a
/// pin already declared — hand-authored, or Renovate-owned — is respected
/// and never overwritten, matching `patch_step0_gen_circleci_orb_orb` /
/// `patch_step1_orb_tools`'s behaviour for `config.yml`.
fn ensure_orb_pins(
    content: &str,
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    with_orb_tools: bool,
    report: &mut PatchReport,
) {
    // Order matters, and must match patch_build's (patch_step1_orb_tools then
    // patch_step0_gen_circleci_orb_orb): the UNMARKED orb-tools pin goes in
    // FIRST. On a strip+repatch, strip_managed removes only the MARKED
    // gen-circleci-orb block — orb-tools survives untouched — so inserting
    // gen-circleci-orb second, at the (then-current) end of `orbs:`, is what
    // reliably reproduces the same layout on every resync. Reversing this
    // order is non-idempotent: the first patch (orb-tools absent yet) and
    // every resync after it (orb-tools already present) would place the
    // gen-circleci-orb block on opposite sides of the orb-tools line.
    if with_orb_tools {
        if orbs_declares(content, "orb-tools") {
            report.skipped.push("orb-tools orb".to_string());
        } else {
            let pos = find_or_create_section_end(lines, "orbs:");
            let entry = format!("  orb-tools: circleci/orb-tools@{}", opts.orb_tools_version);
            lines.insert(pos, entry);
            report.insertions.push("orb-tools orb".to_string());
        }
    }
    if orbs_declares(content, "gen-circleci-orb") {
        report.skipped.push("gen-circleci-orb orb".to_string());
    } else {
        let pos = find_or_create_section_end(lines, "orbs:");
        let entry = format!(
            "  gen-circleci-orb: jerus-org/gen-circleci-orb@{}",
            opts.gen_circleci_orb_version
        );
        let block = vec![managed_begin("  "), entry, managed_end("  ")];
        insert_block_at(lines, pos, &block);
        report.insertions.push("gen-circleci-orb orb".to_string());
    }
}

/// Re-sync a file's post-merge-regen content to the current generator flow:
/// strip the existing gen-circleci-orb-managed content and re-insert it fresh
/// via `patch_post_merge_regen`. Mirrors `resync_build` for the dedicated
/// `post_merge_ci_file` case; other content in the file (the consumer's own
/// jobs, or, when the file is shared with `config.yml`, the validation/
/// orb-release blocks `resync_build` owns) is untouched.
pub fn resync_post_merge_regen(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let (stripped, warnings) = strip_managed_jobs(content, &[MANAGED_POST_MERGE_REGEN_JOBS]);
    let (out, mut report) = patch_post_merge_regen(&stripped, opts);
    report.warnings.extend(warnings);
    (out, report)
}

/// Whether a branch glob matches every branch name: `*` (or `**`, ...). With
/// such a pattern every merge qualifies, so the post-merge jobs carry no
/// qualifying-branch guard at all rather than a `case` whose fallback arm can
/// never be reached.
pub(crate) fn matches_every_branch(pattern: &str) -> bool {
    !pattern.is_empty() && pattern.chars().all(|c| c == '*')
}

/// Bash `case` guard: halts the job (marks it successful, skips remaining
/// steps) unless `CIRCLE_BRANCH` matches one of `patterns`. Branch filters are
/// blocked entirely on a "pr merged" pipeline (see gen-circleci-orb#328's
/// design notes), so this pre-step is the only way to keep a non-qualifying
/// merge a no-op — every post-merge job carries its own copy, since a halted
/// job is still reported successful and would not otherwise block jobs that
/// `requires:` it.
fn qualifying_branch_guard_steps(patterns: &[String]) -> Vec<String> {
    if patterns.iter().any(|p| matches_every_branch(p)) {
        return Vec::new();
    }
    let mut steps = vec!["          pre-steps:".to_string()];
    steps.extend(qualifying_branch_guard_run_step(patterns));
    steps
}

/// As `qualifying_branch_guard_steps`, but folded into a single `pre-steps:`
/// list alongside `attach_workspace` — `orb-tools/pack`/`review` already carry
/// their own `pre-steps:`, and YAML forbids a duplicate `pre-steps:` key on
/// the same job invocation.
fn qualifying_branch_guard_pre_steps_with_attach_workspace(patterns: &[String]) -> Vec<String> {
    let mut steps = vec!["          pre-steps:".to_string()];
    if !patterns.iter().any(|p| matches_every_branch(p)) {
        steps.extend(qualifying_branch_guard_run_step(patterns));
    }
    steps.push("            - attach_workspace:".to_string());
    steps.push("                at: .".to_string());
    steps
}

/// The `run:` step itself (everything after `pre-steps:`) shared by both
/// wrapping functions above — kept in exactly one place so a future change to
/// the guard (its message, or a new pattern-matching edge case) can't be
/// applied to one job's copy and missed on another's.
fn qualifying_branch_guard_run_step(patterns: &[String]) -> Vec<String> {
    let pattern_arm = patterns.join("|");
    vec![
        "            - run:".to_string(),
        "                name: Check qualifying branch".to_string(),
        "                command: |".to_string(),
        "                  case \"$CIRCLE_BRANCH\" in".to_string(),
        format!("                    {pattern_arm}) ;;"),
        "                    *) echo \"Not a qualifying branch ($CIRCLE_BRANCH) - nothing to do.\"; circleci-agent step halt ;;".to_string(),
        "                  esac".to_string(),
    ]
}

/// A branch-name bash glob (`*` and `?` wildcards, as in the post-merge guard's
/// `case` arm) as a CircleCI branch-filter regex, e.g. `renovate/*` ->
/// `/^renovate\/.*$/`. Every other character matches literally.
fn branch_glob_to_filter_regex(glob: &str) -> String {
    let mut re = String::from("/^");
    for c in glob.chars() {
        match c {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            '\\' | '.' | '+' | '(' | ')' | '[' | ']' | '{' | '}' | '^' | '$' | '|' | '/' => {
                re.push('\\');
                re.push(c);
            }
            _ => re.push(c),
        }
    }
    re.push_str("$/");
    re
}

/// Branch-filter entries for `opts.validation_skip_patterns`, as regexes.
fn validation_skip_filters(opts: &PatchOpts) -> Vec<String> {
    opts.validation_skip_patterns
        .iter()
        .map(|p| branch_glob_to_filter_regex(p))
        .collect()
}

/// `filters: branches: ignore:` for a validation-workflow *testing* job
/// (`pack-orb`/`review-orb`): `extra` (e.g. `main`) plus the skip patterns.
/// Generation jobs never take the skip patterns (see
/// `push_build_and_regenerate_steps`). Filters stop the job before any
/// container starts, unlike the `pre-steps` halt the post-merge chain has to
/// use (filters are unavailable on a "PR merged" pipeline). Emits nothing when
/// both are empty.
fn push_validation_branch_ignore(steps: &mut Vec<String>, opts: &PatchOpts, extra: &[&str]) {
    let skips = validation_skip_filters(opts);
    let mut ignored: Vec<&str> = extra.to_vec();
    ignored.extend(skips.iter().map(String::as_str));
    if !ignored.is_empty() {
        push_branch_ignore(steps, &ignored);
    }
}

impl PatchOpts {
    /// What the orb and its image are called.
    fn orb_name(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.binary)
    }

    /// The `build_rust_binary` parameters selecting what to build: the crate,
    /// plus the binary when the crate is not named after it.
    fn build_target_lines(&self) -> Vec<String> {
        match &self.package {
            Some(package) => vec![
                format!("          package: {package}"),
                format!("          binary: {}", self.binary),
            ],
            None => vec![format!("          package: {}", self.binary)],
        }
    }
}

/// The check-only post-merge chain: `post-merge-build-binary` ->
/// `post-merge-check-orb` (`generate --check` on `main`, persisting the
/// committed orb) -> `post-merge-pack-orb` -> `post-merge-review-orb`. Every
/// job carries the qualifying-branch guard and no `filters:` block (filters are
/// blocked on a "PR merged" pipeline). Nothing here records, pushes, loads a
/// write key or attaches a signing context: a failure means the committed orb
/// needs a reviewed regeneration PR (gen-circleci-orb#462).
///
/// Pack and review always run, whatever `test_generation` says: this is the
/// one place each merge's orb is packed and reviewed.
fn post_merge_regen_steps(opts: &PatchOpts, pre_existing: &[String]) -> Vec<String> {
    let orb_dir = &opts.orb_dir;
    let binary = &opts.binary;
    let mut steps = vec![managed_begin("      ")];

    steps.push("      - gen-circleci-orb/build_rust_binary:".to_string());
    steps.push("          name: post-merge-build-binary".to_string());
    steps.extend(opts.build_target_lines());
    if !opts.build_executor.is_empty() {
        steps.push(format!("          executor: {}", opts.build_executor));
    }
    // Run the chain last, after every job already in the workflow (see
    // pre_existing_job_names).
    if !pre_existing.is_empty() {
        steps.push(format!("          requires: [{}]", pre_existing.join(", ")));
    }
    steps.extend(qualifying_branch_guard_steps(
        &opts.post_merge_branch_patterns,
    ));

    // On a "PR merged" pipeline `checkout` lands on the merged PR's head, so
    // switch onto `main`: the check is of what landed there.
    steps.push("      - gen-circleci-orb/generate:".to_string());
    steps.push("          name: post-merge-check-orb".to_string());
    steps.push(format!("          binary: {binary}"));
    for ns in &opts.namespaces {
        steps.push(format!("          orb_namespace: {ns}"));
    }
    steps.push(format!("          orb_dir: {orb_dir}"));
    steps.push("          attach_workspace: true".to_string());
    steps.push("          target_branch: main".to_string());
    steps.push("          check: true".to_string());
    steps.push("          persist_orb_workspace: true".to_string());
    steps.push("          requires: [post-merge-build-binary]".to_string());
    steps.extend(qualifying_branch_guard_steps(
        &opts.post_merge_branch_patterns,
    ));

    steps.push("      - orb-tools/pack:".to_string());
    steps.push("          name: post-merge-pack-orb".to_string());
    steps.push("          checkout: false".to_string());
    steps.push(format!("          source_dir: {orb_dir}/src"));
    steps.extend(qualifying_branch_guard_pre_steps_with_attach_workspace(
        &opts.post_merge_branch_patterns,
    ));
    steps.push("          requires: [post-merge-check-orb]".to_string());

    steps.push("      - orb-tools/review:".to_string());
    steps.push("          name: post-merge-review-orb".to_string());
    steps.push("          checkout: false".to_string());
    steps.push(format!("          source_dir: {orb_dir}/src"));
    steps.extend(qualifying_branch_guard_pre_steps_with_attach_workspace(
        &opts.post_merge_branch_patterns,
    ));
    steps.push("          requires: [post-merge-pack-orb]".to_string());

    steps.push(managed_end("      "));
    steps
}

/// The release gate: `release-gate-build-binary` -> `release-gate-check-orb`
/// (`generate --check` against the release commit) -> `release-gate-pack-orb`
/// -> `release-gate-review-orb`. `[ci].release_gate_before` (normally the
/// approval) is made to require the last of these, so a release that would
/// publish an out-of-sync or invalid orb stops before anything is published
/// (gen-circleci-orb#462, D5).
fn release_gate_steps(opts: &PatchOpts) -> Vec<String> {
    let orb_dir = &opts.orb_dir;
    let binary = &opts.binary;
    let mut steps = vec![managed_begin("      ")];

    steps.push("      - gen-circleci-orb/build_rust_binary:".to_string());
    steps.push("          name: release-gate-build-binary".to_string());
    steps.extend(opts.build_target_lines());
    if !opts.build_executor.is_empty() {
        steps.push(format!("          executor: {}", opts.build_executor));
    }

    steps.push("      - gen-circleci-orb/generate:".to_string());
    steps.push("          name: release-gate-check-orb".to_string());
    steps.push(format!("          binary: {binary}"));
    for ns in &opts.namespaces {
        steps.push(format!("          orb_namespace: {ns}"));
    }
    steps.push(format!("          orb_dir: {orb_dir}"));
    steps.push("          attach_workspace: true".to_string());
    steps.push("          check: true".to_string());
    steps.push("          requires: [release-gate-build-binary]".to_string());

    // Pack and review check out the release commit themselves: unlike the
    // post-merge chain, there is no branch switch to hand on, so nothing is
    // persisted between jobs.
    steps.push("      - orb-tools/pack:".to_string());
    steps.push("          name: release-gate-pack-orb".to_string());
    steps.push(format!("          source_dir: {orb_dir}/src"));
    steps.push("          requires: [release-gate-check-orb]".to_string());

    steps.push("      - orb-tools/review:".to_string());
    steps.push(format!("          name: {RELEASE_GATE_FINAL_JOB}"));
    steps.push(format!("          source_dir: {orb_dir}/src"));
    steps.push("          requires: [release-gate-pack-orb]".to_string());

    steps.push(managed_end("      "));
    steps
}

/// Patch a release CircleCI config string: add the managed release gate jobs
/// to `opts.release_workflow`.
///
/// No-ops when `opts.release_gate_before` is empty. The gate only works once
/// `opts.release_gate_before` (normally the approval) requires its last job;
/// that job belongs to the consumer, so this never edits it —
/// `release_gate_problems` reports when the requirement is missing. The orb
/// release pipeline itself (Docker build, orb pack, orb publish) lives in
/// `config.yml` as the tag-triggered `orb-release:` workflow (see
/// `patch_build`); the gate runs earlier, in the crate release.
pub fn patch_release(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let mut report = PatchReport {
        insertions: vec![],
        skipped: vec![],
        warnings: vec![],
    };
    if opts.release_gate_before.is_empty() {
        return (content.to_string(), report);
    }
    if content.contains("name: release-gate-build-binary") {
        report.skipped.push("release gate".to_string());
        return (content.to_string(), report);
    }
    let mut lines: Vec<String> = content.lines().map(ToString::to_string).collect();
    let Some(pos) = find_workflow_jobs_end(&lines, &opts.release_workflow) else {
        report.warnings.push(format!(
            "release gate not added: workflow `{}` (with a `jobs:` list) not found in \
             release.yml — check [ci].release_workflow",
            opts.release_workflow
        ));
        return (content.to_string(), report);
    };
    insert_block_at(&mut lines, pos, &release_gate_steps(opts));
    // Pins go in last: they only add lines above `workflows:`, so the
    // workflow lookup above sees the file as the consumer wrote it.
    ensure_orb_pins(content, &mut lines, opts, true, &mut report);
    report.insertions.push("release gate".to_string());

    let mut output = lines.join("\n");
    if content.ends_with('\n') {
        output.push('\n');
    }
    (output, report)
}

/// Re-sync release.yml's release gate: strip the managed gate (its jobs and
/// the managed gen-circleci-orb pin) and re-insert it via `patch_release`.
pub fn resync_release(content: &str, opts: &PatchOpts) -> (String, PatchReport) {
    let (stripped, warnings) = strip_managed_jobs(content, &[MANAGED_RELEASE_GATE_JOBS]);
    let (out, mut report) = patch_release(&stripped, opts);
    report.warnings.extend(warnings);
    (out, report)
}

/// What stops the release gate gating anything, in release.yml `content`:
/// `opts.release_gate_before` missing from `opts.release_workflow`, or not
/// requiring the gate's last job. Each entry says what to change. Empty when
/// the gate is off or wired correctly. The consumer owns that job, so `update`
/// reports this (and `update --check` fails on it) rather than editing it.
pub fn release_gate_problems(content: &str, opts: &PatchOpts) -> Vec<String> {
    if opts.release_gate_before.is_empty() {
        return Vec::new();
    }
    let lines: Vec<String> = content.lines().map(ToString::to_string).collect();
    let job = &opts.release_gate_before;
    let workflow = &opts.release_workflow;
    match job_requires(&lines, workflow, job) {
        None => vec![format!(
            "[ci].release_gate_before names `{job}`, but workflow `{workflow}` in release.yml \
             has no such job — nothing waits on the release gate"
        )],
        Some(requires) if !requires.iter().any(|r| r == RELEASE_GATE_FINAL_JOB) => {
            vec![format!(
                "`{job}` in workflow `{workflow}` (release.yml) doesn't wait on the release \
                 gate — add `{RELEASE_GATE_FINAL_JOB}` to its `requires:`, e.g. \
                 `requires: [{}]`",
                requires
                    .iter()
                    .map(String::as_str)
                    .chain([RELEASE_GATE_FINAL_JOB])
                    .collect::<Vec<_>>()
                    .join(", ")
            )]
        }
        Some(_) => Vec::new(),
    }
}

/// The `requires:` of the job named `job` in `workflow`, from an inline `[..]`
/// list or a block list (empty when it has none). `None` when there is no such
/// job.
fn job_requires(lines: &[String], workflow: &str, job: &str) -> Option<Vec<String>> {
    let (jobs_start, _) = find_workflow_jobs_bounds(lines, workflow)?;
    let (start, end) = job_entries(lines, workflow)
        .into_iter()
        .find(|(name, _, _)| name == job)
        .map(|(_, start, end)| (start, end))?;
    let param_indent = indent_of(&lines[jobs_start]) + 6;
    let Some(r) = (start + 1..end).find(|&j| {
        indent_of(&lines[j]) == param_indent && lines[j].trim_start().starts_with("requires:")
    }) else {
        return Some(Vec::new());
    };
    let value = strip_trailing_comment(lines[r].trim_start()["requires:".len()..].trim());
    if let Some(inner) = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
        return Some(
            inner
                .split(',')
                .map(|i| i.trim().to_string())
                .filter(|i| !i.is_empty())
                .collect(),
        );
    }
    let items = lines
        .iter()
        .take(end)
        .skip(r + 1)
        .filter(|l| !l.trim().is_empty())
        .take_while(|l| indent_of(l) > param_indent && l.trim_start().starts_with("- "))
        .map(|l| strip_trailing_comment(l.trim_start()[2..].trim()).to_string())
        .collect();
    Some(items)
}

/// Apply patches to CI config files on disk. Under `WriteMode::Preview` or
/// `WriteMode::Verify`, nothing is written — the returned summary is the same
/// either way.
///
/// Each file is replaced atomically, but the set is not: an interruption can
/// leave one patched and another not. What makes that safe is that patching is
/// idempotent — every insertion checks whether it is already present — so the
/// answer to a half-finished run is to run it again.
/// A patch/resync function: given a file's current content and opts, returns
/// the new content plus a report of what changed. Shared by `apply_patches`'s
/// insert-only entries and `commands::update`'s resync-fn entries.
pub type PatchFn = fn(&str, &PatchOpts) -> (String, PatchReport);

pub fn apply_patches(
    ci_dir: &std::path::Path,
    opts: &PatchOpts,
    mode: output_writer::WriteMode,
) -> Result<Vec<String>> {
    let mut summary = vec![];

    let mut targets: Vec<(String, PatchFn)> = vec![
        ("config.yml".to_string(), patch_build_composed),
        ("release.yml".to_string(), patch_release),
    ];
    if !opts.post_merge_branch_patterns.is_empty() && opts.post_merge_ci_file != "config.yml" {
        targets.push((opts.post_merge_ci_file.clone(), patch_post_merge_regen));
    }

    for (filename, patch_fn) in &targets {
        let path = ci_dir.join(filename);
        // The post_merge_ci_file is the one target most consumers won't
        // already have (see docs/post-merge-regeneration.md): most don't
        // already run a post-merge workflow, so its absence means "create
        // it," not "skip, nothing to do" — unlike config.yml/release.yml,
        // which every consumer already has from `init`.
        let is_post_merge_target = !opts.post_merge_branch_patterns.is_empty()
            && filename == &opts.post_merge_ci_file
            && filename != "config.yml";
        let content = if path.exists() {
            std::fs::read_to_string(&path)?
        } else if is_post_merge_target {
            String::new()
        } else {
            summary.push(format!("{filename}: not found, skipped"));
            continue;
        };
        let (patched, report) = patch_fn(&content, opts);

        for ins in &report.insertions {
            summary.push(format!("{filename}: inserted {ins}"));
        }
        for sk in &report.skipped {
            summary.push(format!("{filename}: skipped {sk} (already present)"));
        }
        if filename == "release.yml" {
            for problem in release_gate_problems(&patched, opts) {
                summary.push(format!("{filename}: action needed: {problem}"));
            }
        }

        if mode.writes() && patched != content {
            // Same file, same reason as `update`: the consumer wrote most of it.
            crate::fs_atomic::write_atomically(&path, &patched)?;
        }
    }

    Ok(summary)
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn find_top_level(lines: &[String], header: &str) -> Option<usize> {
    lines.iter().position(|l| l.trim_end() == header)
}

/// Find the line index where new entries should be inserted inside a top-level section.
/// Returns the index of the first top-level line *after* the section header.
fn find_section_end(lines: &[String], header: &str) -> Option<usize> {
    let start = find_top_level(lines, header)?;
    for (i, l) in lines.iter().enumerate().skip(start + 1) {
        if !l.is_empty() && !l.starts_with(' ') && !l.starts_with('\t') && !l.starts_with('#') {
            return Some(i);
        }
    }
    Some(lines.len())
}

/// Find the insertion point at the end of a named workflow's `jobs:` list.
fn find_workflow_jobs_end(lines: &[String], workflow: &str) -> Option<usize> {
    Some(find_workflow_jobs_bounds(lines, workflow)?.1)
}

/// The `jobs:` line's own index, and the insertion point at the end of its
/// list (one past the last job entry, or the first line that ends the
/// workflow/section) — the same end `find_workflow_jobs_end` returns, plus
/// the start needed to walk the list's existing entries.
fn find_workflow_jobs_bounds(lines: &[String], workflow: &str) -> Option<(usize, usize)> {
    let wf_line = format!("  {workflow}:");
    let wf_idx = lines
        .iter()
        .position(|l| l.trim_end() == wf_line.trim_end())?;

    // Find `    jobs:` within this workflow
    let mut jobs_idx = None;
    for (i, line) in lines.iter().enumerate().skip(wf_idx + 1) {
        let l = line.trim_end();
        if !line.starts_with("  ") {
            break;
        }
        if l == "    jobs:" || l == "  jobs:" {
            jobs_idx = Some(i);
            break;
        }
    }
    let jobs_start = jobs_idx?;

    // Scan forward to find where the jobs list ends
    for (i, l) in lines.iter().enumerate().skip(jobs_start + 1) {
        if l.trim_end().is_empty() {
            continue;
        }
        // Jobs entries are indented 6+ spaces; anything less ends the block
        let indent = l.len() - l.trim_start().len();
        if indent <= 2 {
            return Some((jobs_start, i));
        }
    }
    // The list runs to end of file: end after its last non-blank line, not
    // after trailing blanks. `strip_managed` drops a trailing blank that
    // follows a managed block, so inserting after one made the first `update`
    // differ from every re-sync of it (#457). Only this EOF case: when a
    // section follows, existing consumers' committed layout must not move.
    let mut end = lines.len();
    while end > jobs_start + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    Some((jobs_start, end))
}

/// Whether build-binary/regenerate-orb should run at all: either there's a
/// reason to keep orb/src in sync ([record] enabled) or a reason to feed
/// pack-orb/review-orb (test_generation on). Independent of whether
/// pack-orb/review-orb themselves run — see `pack_validate_steps`.
/// gen-circleci-orb#382: regenerate-orb (with record) is the only mechanism
/// that keeps orb/src in sync and reviewable pre-merge, so it must not be
/// silently dropped just because the pack/review self-test is turned off.
fn needs_generation_regen(opts: &PatchOpts) -> bool {
    !opts.record_contexts.is_empty() || opts.test_generation
}

fn pack_validate_steps(opts: &PatchOpts) -> Vec<String> {
    let mut steps = vec![managed_begin("      ")];

    if needs_generation_regen(opts) {
        push_build_and_regenerate_steps(&mut steps, opts);
    }
    push_check_ci_wiring_step(&mut steps);
    if opts.test_generation {
        push_live_pack_and_review_steps(&mut steps, opts);
    }

    steps.push(managed_end("      "));
    steps
}

/// build-binary + regenerate-orb — only emitted when `needs_generation_regen`.
fn push_build_and_regenerate_steps(steps: &mut Vec<String>, opts: &PatchOpts) {
    let orb_dir = &opts.orb_dir;
    let binary = &opts.binary;
    let records = !opts.record_contexts.is_empty();

    // build_rust_binary — compiles the (release) binary and persists it to the
    // workspace. It does NOT depend on the test job: the slow release build runs
    // in parallel with the test suite rather than serially after it. The test
    // gate moves to regenerate-orb, so a regen is only pushed once tests pass.
    steps.push("      - gen-circleci-orb/build_rust_binary:".to_string());
    steps.push("          name: build-binary".to_string());
    steps.extend(opts.build_target_lines());
    if !opts.build_executor.is_empty() {
        steps.push(format!("          executor: {}", opts.build_executor));
    }
    // No skip-pattern filter: generation always runs, on every branch.

    // regenerate-orb — regenerate the orb from the freshly-built binary.
    //
    // With auto-record on it regenerates WITH record: when the committed orb is
    // out of date the binary commits + pushes the regen (no ci-skip marker). That
    // push starts a fresh pipeline on the new HEAD and CircleCI auto-cancels this
    // now-redundant run, so the expensive jobs are not run to completion twice;
    // the fresh run finds the orb in sync and its required checks gate the merge.
    // With auto-record off it just validates (no_record). Gated on build-binary +
    // the configured test job so a regen is never pushed for broken code. Forked
    // PRs still validate here — the binary's branch guard skips the push on a
    // fork. (No separate push job: the push now happens here, early.)
    steps.push("      - gen-circleci-orb/generate:".to_string());
    steps.push("          name: regenerate-orb".to_string());
    steps.push(format!("          binary: {binary}"));
    for ns in &opts.namespaces {
        steps.push(format!("          orb_namespace: {ns}"));
    }
    steps.push(format!("          orb_dir: {orb_dir}"));
    steps.push("          attach_workspace: true".to_string());
    // The wiring check does NOT run here: attach_workspace puts the freshly-built
    // (in-PR) binary ahead of the container's own pinned CLI on PATH, so its
    // CARGO_PKG_VERSION is routinely ahead of the committed self-pin right after a
    // release — comparing that to the self-pin would spuriously fail on every PR
    // opened in that window. See the standalone check-ci-wiring job below, which
    // runs the container's own pinned CLI instead.
    if records && !opts.record_push_ssh_fingerprint.is_empty() {
        steps.push(format!(
            "          ssh_fingerprint: \"{}\"",
            opts.record_push_ssh_fingerprint
        ));
    } else if !records {
        steps.push("          no_record: true".to_string());
    }
    steps.push("          persist_orb_workspace: true".to_string());
    if records {
        steps.push(format!(
            "          context: [{}]",
            opts.record_contexts.join(", ")
        ));
    }
    let mut req = vec!["build-binary".to_string()];
    if let Some(j) = &opts.requires_job {
        req.push(j.clone());
    }
    steps.push(format!("          requires: [{}]", req.join(", ")));
    // The orb chain is a no-op on `main` (can't push; the orb-release verify gate
    // covers publish-time drift). Run on PR branches only; the regen still
    // validates on forked PRs (the binary's branch guard skips the push there).
    // Skip-pattern branches (e.g. Renovate) are NOT skipped: a dependency bump
    // can change the generated orb, the post-merge check cannot commit to `main`
    // to fix that, so the regeneration must be recorded on the PR branch. Only
    // the testing of the generated orb is deferred (see the pack/review steps).
    push_branch_ignore(steps, &["main"]);
}

/// check-ci-wiring — the self-pin wiring check, isolated in its own job so it
/// runs the container's own pinned CLI (no attach_workspace) rather than the
/// freshly-built binary regenerate-orb uses. That keeps it deterministic: it
/// validates the committed wiring against what the actually-pinned orb version
/// would generate, not against whatever the current PR happens to build.
/// Present in the block regardless of `opts.test_generation`.
fn push_check_ci_wiring_step(steps: &mut Vec<String>) {
    steps.push("      - gen-circleci-orb/update:".to_string());
    steps.push("          name: check-ci-wiring".to_string());
    steps.push("          check: true".to_string());
    push_branch_ignore(steps, &["main"]);
}

/// `pre-steps:` for a validation-workflow job that reads the workspace
/// (`pack-orb`/`review-orb`).
fn pack_review_pre_steps() -> Vec<String> {
    vec![
        "          pre-steps:".to_string(),
        "            - attach_workspace:".to_string(),
        "                at: .".to_string(),
    ]
}

/// pack-orb/review-orb reading the freshly-generated workspace artifact.
/// Only emitted when `opts.test_generation` is true.
fn push_live_pack_and_review_steps(steps: &mut Vec<String>, opts: &PatchOpts) {
    let orb_dir = &opts.orb_dir;

    // orb-tools/pack — checkout:false + attach the regenerated orb from the
    // workspace (persisted by regenerate-orb), so the packed/validated orb is
    // exactly what was just generated, not the (possibly stale) committed copy.
    steps.push("      - orb-tools/pack:".to_string());
    steps.push("          name: pack-orb".to_string());
    steps.push("          checkout: false".to_string());
    steps.push(format!("          source_dir: {orb_dir}/src"));
    steps.extend(pack_review_pre_steps());
    steps.push("          requires: [regenerate-orb]".to_string());
    push_validation_branch_ignore(steps, opts, &["main"]);

    // orb-tools/review (best-practice review of the regenerated, packed orb)
    steps.push("      - orb-tools/review:".to_string());
    steps.push("          name: review-orb".to_string());
    steps.push("          checkout: false".to_string());
    steps.push(format!("          source_dir: {orb_dir}/src"));
    steps.extend(pack_review_pre_steps());
    steps.push("          requires: [pack-orb]".to_string());
    push_validation_branch_ignore(steps, opts, &["main"]);
}

// ── orb-release helpers (tag-triggered, lives in config.yml) ─────────────────

fn push_tag_filters(lines: &mut Vec<String>, only_tag: &str, ignore_branches: &str) {
    lines.push("          filters:".to_string());
    lines.push("            tags:".to_string());
    lines.push(only_tag.to_string());
    lines.push("            branches:".to_string());
    lines.push(ignore_branches.to_string());
}

/// Append a `filters: branches: ignore:` block (block sequence — never an inline
/// `[a, b]` flow sequence, whose `\` in `/pull\/...` is invalid YAML).
fn push_branch_ignore(steps: &mut Vec<String>, branches: &[&str]) {
    steps.push("          filters:".to_string());
    steps.push("            branches:".to_string());
    steps.push("              ignore:".to_string());
    for b in branches {
        steps.push(format!("                - {b}"));
    }
}

/// Generate the complete `orb-release:` workflow section for config.yml.
/// Uses orb job references (gen-circleci-orb/build_rust_binary, build_container,
/// ensure_orb_registered) instead of inline job definitions.
fn orb_release_workflow_section(opts: &PatchOpts) -> Vec<String> {
    let prefix = &opts.crate_tag_prefix;
    let orb_dir = &opts.orb_dir;
    let docker_ns = &opts.docker_namespace;
    let docker_ctx = &opts.docker_context;
    let orb_ctx = &opts.orb_context;
    let orb_name = opts.orb_name();

    let only_tag = format!("              only: /^{prefix}.*/");
    let ignore_branches = "              ignore: /.*/".to_string();

    let mut lines = vec![
        String::new(),
        managed_begin("  "),
        "  orb-release:".to_string(),
        "    jobs:".to_string(),
    ];

    // #201: no orb-release-binary (release-time compile) and no verify-orb job.
    // For the binstall method the container Dockerfile builds the binary itself
    // via `cargo install` (#200), so a persisted workspace binary is never
    // consumed; and the committed orb source is already regenerated and checked
    // on every PR (regenerate-orb + `update --check`), so a release-tag re-check
    // adds nothing a version bump could invalidate. pack and container therefore
    // gate directly on the release tag.

    // orb-tools/pack (checkout: false + pre-steps for version injection)
    lines.push("      - orb-tools/pack:".to_string());
    lines.push("          name: orb-release-pack".to_string());
    lines.push("          checkout: false".to_string());
    lines.push(format!("          source_dir: {orb_dir}/src"));
    lines.push("          pre-steps:".to_string());
    lines.push("            - checkout".to_string());
    lines.push("            - run:".to_string());
    lines
        .push("                name: Inject release version into executor default tag".to_string());
    lines.push("                command: |".to_string());
    lines.push(format!(
        "                  VERSION=${{CIRCLE_TAG#{prefix}}}"
    ));
    lines.push("                  echo \"Injecting version: ${VERSION}\"".to_string());
    lines.push(format!("                  sed -i \"s/default: latest/default: ${{VERSION}}/\" {orb_dir}/src/executors/default.yml"));
    lines.push("                  echo \"Updated executor:\"".to_string());
    lines.push(format!(
        "                  cat {orb_dir}/src/executors/default.yml"
    ));
    push_tag_filters(&mut lines, &only_tag, &ignore_branches);
    lines.push(String::new());

    // gen-circleci-orb/build_container — Docker build + push via orb job
    lines.push("      - gen-circleci-orb/build_container:".to_string());
    lines.push("          name: orb-release-container".to_string());
    lines.push(format!("          binary: {orb_name}"));
    lines.push(format!("          docker_namespace: {docker_ns}"));
    lines.push(format!("          orb_dir: {orb_dir}"));
    lines.push(format!("          crate_tag_prefix: {prefix}"));
    lines.push(format!("          context: [{docker_ctx}]"));
    push_tag_filters(&mut lines, &only_tag, &ignore_branches);
    lines.push(String::new());

    // Per-namespace: ensure_orb_registered + publish
    for ns in &opts.namespaces {
        let is_private = opts.private_namespaces.contains(ns);
        lines.push("      - gen-circleci-orb/ensure_orb_registered:".to_string());
        lines.push(format!(
            "          name: orb-release-ensure-registered-{ns}"
        ));
        lines.push(format!("          orb_name: {ns}/{orb_name}"));
        if is_private {
            lines.push("          private: true".to_string());
        }
        lines.push(format!("          context: [{orb_ctx}]"));
        push_tag_filters(&mut lines, &only_tag, &ignore_branches);
        lines.push(String::new());

        lines.push("      - orb-tools/publish:".to_string());
        lines.push(format!("          name: publish-orb-{ns}"));
        lines.push("          pre-steps:".to_string());
        lines.push("            - run:".to_string());
        lines.push("                name: Normalize CIRCLE_TAG for orb version".to_string());
        lines.push("                command: |".to_string());
        lines.push(format!(
            "                  VERSION=${{CIRCLE_TAG#{prefix}}}"
        ));
        lines.push(
            "                  echo \"export CIRCLE_TAG=v${VERSION}\" >> \"$BASH_ENV\"".to_string(),
        );
        lines.push(format!("          orb_name: {ns}/{orb_name}"));
        lines.push("          pub_type: production".to_string());
        lines.push("          vcs_type: github".to_string());
        lines.push("          enable_pr_comment: false".to_string());
        lines.push(format!("          requires: [orb-release-container, orb-release-pack, orb-release-ensure-registered-{ns}]"));
        lines.push(format!("          context: [{orb_ctx}]"));
        push_tag_filters(&mut lines, &only_tag, &ignore_branches);
        if ns != opts.namespaces.last().unwrap() {
            lines.push(String::new());
        }
    }

    if opts.mcp {
        lines.push(String::new());
        push_mcp_workflow_steps(&mut lines, opts, &only_tag, &ignore_branches);
    }

    lines.push(managed_end("  "));
    lines
}

fn push_mcp_workflow_steps(
    lines: &mut Vec<String>,
    opts: &PatchOpts,
    only_tag: &str,
    ignore_branches: &str,
) {
    let orb_name = opts.orb_name();
    let orb_dir = &opts.orb_dir;
    let prefix = &opts.crate_tag_prefix;
    let mcp_ctx_str = opts.mcp_context.join(", ");
    let earliest = &opts.mcp_earliest_version;

    // Build the requires list from all publish-orb-<ns> steps
    let requires: Vec<String> = opts
        .namespaces
        .iter()
        .map(|ns| format!("publish-orb-{ns}"))
        .collect();
    let requires_str = requires.join(", ");

    // gen-orb-mcp/build_mcp_server — primes, generates, compiles, publishes, saves
    // (Mechanism A: gen-orb-mcp owns the MCP build; gen-circleci-orb ceded it).
    lines.push("      - gen-orb-mcp/build_mcp_server:".to_string());
    lines.push("          name: build-mcp-server".to_string());
    lines.push(format!("          binary_name: {orb_name}"));
    lines.push(format!("          tag_prefix: {prefix}"));
    lines.push(format!("          orb_path: {orb_dir}/src/@orb.yml"));
    lines.push(format!("          earliest_version: \"{earliest}\""));
    lines.push(format!("          requires: [{requires_str}]"));
    lines.push(format!("          context: [{mcp_ctx_str}]"));
    push_tag_filters(lines, only_tag, ignore_branches);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output_writer::WriteMode;
    use pretty_assertions::{assert_eq, assert_ne};
    use rstest::rstest;
    use tempfile::TempDir;

    fn make_opts() -> PatchOpts {
        PatchOpts {
            binary: "mytool".to_string(),
            name: None,
            package: None,
            namespaces: vec!["my-org".to_string()],
            docker_namespace: "my-docker-org".to_string(),
            orb_dir: "orb".to_string(),
            build_workflow: "validation".to_string(),
            release_workflow: "release".to_string(),
            requires_job: Some("common-tests".to_string()),
            crate_tag_prefix: "mytool-v".to_string(),
            orb_tools_version: "12.3.3".to_string(),
            docker_orb_version: "3.0.1".to_string(),
            docker_context: "docker".to_string(),
            orb_context: "orb-publishing".to_string(),
            private_namespaces: vec![],
            gen_circleci_orb_version: "0.0.1".to_string(),
            mcp: false,
            mcp_earliest_version: "1.0.0".to_string(),
            mcp_context: vec!["pcu-app".to_string()],
            gen_orb_mcp_orb_version: "0.1.48".to_string(),
            record_contexts: vec![],
            record_push_ssh_fingerprint: String::new(),
            build_executor: String::new(),
            test_generation: true,
            post_merge_branch_patterns: vec![],
            post_merge_workflow: String::new(),
            post_merge_ci_file: String::new(),
            post_merge_requires: vec![],
            validation_skip_patterns: vec![],
            release_gate_before: String::new(),
        }
    }

    fn all_wiring(opts: &PatchOpts) -> String {
        let mut regenerate = Vec::new();
        push_build_and_regenerate_steps(&mut regenerate, opts);
        [
            orb_release_workflow_section(opts),
            post_merge_regen_steps(opts, &[]),
            release_gate_steps(opts),
            regenerate,
        ]
        .concat()
        .join("\n")
    }

    #[test]
    fn name_renames_the_orb_and_image_but_not_the_binary() {
        let opts = PatchOpts {
            name: Some("n".to_string()),
            mcp: true,
            ..make_opts()
        };
        let out = all_wiring(&opts);
        assert!(out.contains("orb_name: my-org/n"), "{out}");
        assert!(!out.contains("orb_name: my-org/mytool"), "{out}");
        assert!(
            out.contains("binary: n\n          docker_namespace:"),
            "{out}"
        );
        assert!(out.contains("binary_name: n\n"), "{out}");
        assert!(
            out.contains("binary: mytool\n          orb_namespace:"),
            "{out}"
        );
        assert!(out.contains("package: mytool"), "{out}");
    }

    #[test]
    fn distinct_package_is_built_and_the_binary_selected() {
        let opts = PatchOpts {
            package: Some("mypkg".to_string()),
            ..make_opts()
        };
        let out = all_wiring(&opts);
        assert_eq!(
            out.matches("package: mypkg\n          binary: mytool")
                .count(),
            3,
            "{out}"
        );
        assert!(!out.contains("package: mytool"), "{out}");
    }

    fn make_opts_mcp() -> PatchOpts {
        PatchOpts {
            mcp: true,
            ..make_opts()
        }
    }

    fn make_opts_two_ns() -> PatchOpts {
        PatchOpts {
            namespaces: vec!["my-org".to_string(), "other-org".to_string()],
            ..make_opts()
        }
    }

    // ── test_generation toggle ─────────────────────────────────────────────────
    //
    // `true` (make_opts()'s default) is today's shape, still fully covered by
    // every other test in this module — no dedicated regression test needed
    // beyond `test_generation_true_keeps_build_and_regenerate_jobs` below, which
    // pins the two job names that must stay present.

    #[test]
    fn test_generation_true_keeps_build_and_regenerate_jobs() {
        let steps = pack_validate_steps(&make_opts()).join("\n");
        assert!(steps.contains("name: build-binary"));
        assert!(steps.contains("name: regenerate-orb"));
        assert!(steps.contains("attach_workspace: true"));
    }

    #[test]
    fn test_generation_false_leaves_only_check_ci_wiring() {
        // No-record case: with [record] also disabled (make_opts()'s
        // record_contexts: vec![]), turning test_generation off removes the
        // whole chain — build-binary, regenerate-orb, pack-orb AND
        // review-orb. There's no reason left to regenerate at all: nothing
        // consumes the output (no record to keep in sync, no pack/review to
        // feed). See test_generation_false_with_record_keeps_regen_drops_
        // pack_review below for the [record]-enabled case, where
        // build-binary/regenerate-orb keep running (gen-circleci-orb#382).
        let opts = PatchOpts {
            test_generation: false,
            ..make_opts()
        };
        let steps = pack_validate_steps(&opts).join("\n");
        assert!(steps.contains("name: check-ci-wiring"));
        assert!(
            !steps.contains("name: build-binary"),
            "build-binary must be omitted when test_generation is false and no record:\n{steps}"
        );
        assert!(
            !steps.contains("name: regenerate-orb"),
            "regenerate-orb must be omitted when test_generation is false and no record:\n{steps}"
        );
        assert!(
            !steps.contains("name: pack-orb"),
            "pack-orb must be omitted when test_generation is false:\n{steps}"
        );
        assert!(
            !steps.contains("name: review-orb"),
            "review-orb must be omitted when test_generation is false:\n{steps}"
        );
        assert!(
            !steps.contains("attach_workspace"),
            "no attach_workspace anywhere once test_generation is false and no record:\n{steps}"
        );
    }

    #[test]
    fn test_generation_false_with_record_keeps_regen_drops_pack_review() {
        // gen-circleci-orb#382 regression: with [record] enabled,
        // regenerate-orb is the only mechanism that keeps orb/src in sync
        // and reviewable pre-merge — turning test_generation off must NOT
        // silently kill that too. Only pack-orb/review-orb (the redundant
        // #378 CI expense) should drop.
        let opts = PatchOpts {
            test_generation: false,
            record_contexts: vec!["release".to_string()],
            ..make_opts()
        };
        let steps = pack_validate_steps(&opts).join("\n");
        assert!(
            steps.contains("name: build-binary"),
            "build-binary must keep running when [record] is enabled, even with test_generation false:\n{steps}"
        );
        assert!(
            steps.contains("name: regenerate-orb"),
            "regenerate-orb must keep running when [record] is enabled, even with test_generation false:\n{steps}"
        );
        assert!(
            steps.contains("attach_workspace: true"),
            "regenerate-orb must still attach the freshly-built binary:\n{steps}"
        );
        assert!(
            steps.contains("context: [release]"),
            "regenerate-orb must still attach the record context:\n{steps}"
        );
        assert!(steps.contains("name: check-ci-wiring"));
        assert!(
            !steps.contains("name: pack-orb"),
            "pack-orb must still be omitted when test_generation is false:\n{steps}"
        );
        assert!(
            !steps.contains("name: review-orb"),
            "review-orb must still be omitted when test_generation is false:\n{steps}"
        );
    }

    // ── build_executor on the build_rust_binary job ───────────────────────────

    #[test]
    fn build_rust_binary_emits_executor_when_set() {
        // When build_executor is configured, the validation `build-binary`
        // invocation of build_rust_binary must pass it so it compiles in that
        // executor (e.g. one with libclang, needed by a bindgen-based `-sys`
        // crate that stock rust:latest can't build). The release workflow no
        // longer compiles the binary (#201; the container Dockerfile builds
        // it), so there is no release-side invocation.
        let opts = PatchOpts {
            build_executor: "toolkit/rust_env_rolling".to_string(),
            ..make_opts()
        };

        let val = pack_validate_steps(&opts).join("\n");
        assert!(val.contains("name: build-binary"));
        assert!(
            val.contains("executor: toolkit/rust_env_rolling"),
            "validation build-binary must pass executor when set"
        );
    }

    #[test]
    fn build_rust_binary_omits_executor_when_empty() {
        // Empty build_executor (the default) emits no line, so the job falls
        // back to its own bundled default executor (rust_builder) — external
        // consumers are unaffected.
        let val = pack_validate_steps(&make_opts()).join("\n");
        assert!(
            !val.contains("          executor:"),
            "no build-binary executor line when unset"
        );
        // orb_release_workflow_section legitimately contains the substring
        // "executor:" elsewhere (an unrelated echo of "Updated executor:" in
        // the version-injection step) — check the job-param-indented form only.
        let rel = orb_release_workflow_section(&make_opts()).join("\n");
        assert!(!rel.contains("          executor:"));
    }

    // ── auto-record context wiring on regenerate-orb ──────────────────────────

    #[test]
    fn validation_regenerate_orb_does_not_run_wiring_check_itself() {
        // regenerate-orb attaches the freshly-built (in-PR) binary to PATH via
        // attach_workspace, so its own CARGO_PKG_VERSION is routinely ahead of the
        // committed self-pin right after a release (the pin lags until someone runs
        // `update`). Running `update --check` against that binary would compare
        // "this PR's crate version" to the self-pin and spuriously fail on every PR
        // opened in that window, even when the wiring is genuinely in sync — see
        // check_ci_wiring_job_is_isolated_from_the_fresh_binary below.
        let steps = pack_validate_steps(&make_opts()).join("\n");
        let regen = steps
            .split("name: regenerate-orb")
            .nth(1)
            .expect("regenerate-orb present")
            .split("\n      - ")
            .next()
            .unwrap();
        assert!(
            !regen.contains("check_ci_wiring"),
            "regenerate-orb must not opt into the wiring check itself:\n{regen}"
        );
    }

    #[test]
    fn check_ci_wiring_job_is_isolated_from_the_fresh_binary() {
        // The wiring check must run the self-orb's OWN pinned/published CLI (the
        // container's baked binary), not the fresh in-PR build — so it validates
        // against what's actually deployed, deterministically, regardless of
        // whether the crate version was just bumped ahead of the self-pin. That
        // means: gen-circleci-orb/update (not /generate), check: true, and no
        // attach_workspace to shadow the container's own binary on PATH.
        let steps = pack_validate_steps(&make_opts()).join("\n");
        assert!(
            steps.contains("- gen-circleci-orb/update:"),
            "a standalone gen-circleci-orb/update job must run the wiring check:\n{steps}"
        );
        let check_job = steps
            .split("- gen-circleci-orb/update:")
            .nth(1)
            .expect("gen-circleci-orb/update step present");
        assert!(
            check_job.contains("check: true"),
            "the wiring-check job must run in --check mode:\n{check_job}"
        );
        assert!(
            !check_job.contains("attach_workspace: true"),
            "the wiring-check job must not attach the fresh workspace binary:\n{check_job}"
        );
    }

    #[test]
    fn regenerate_orb_gets_record_context_when_enabled() {
        let opts = PatchOpts {
            record_contexts: vec!["release".to_string()],
            ..make_opts()
        };
        let steps = pack_validate_steps(&opts).join("\n");
        assert!(
            steps.contains("name: regenerate-orb"),
            "regenerate-orb job must be present"
        );
        assert!(
            steps.contains("context: [release]"),
            "regenerate-orb must attach the record context:\n{steps}"
        );
    }

    #[test]
    fn model_b_regenerate_persists_and_pack_review_attach() {
        // Model B: regenerate-orb must not push (no_record) but must persist the
        // regenerated orb to the workspace; pack/review must consume it from the
        // workspace (checkout:false + attach_workspace) so they validate the
        // regenerated orb rather than the committed (possibly stale) copy.
        let steps = pack_validate_steps(&make_opts()).join("\n");
        assert!(
            steps.contains("no_record: true"),
            "regenerate-orb must run with no_record (defer the push):\n{steps}"
        );
        assert!(
            steps.contains("persist_orb_workspace: true"),
            "regenerate-orb must persist the orb dir to the workspace:\n{steps}"
        );
        // Both pack and review must attach the workspace with checkout disabled.
        assert_eq!(
            steps.matches("checkout: false").count(),
            2,
            "pack-orb and review-orb must both set checkout: false:\n{steps}"
        );
        assert_eq!(
            steps.matches("- attach_workspace:").count(),
            2,
            "pack-orb and review-orb must both attach the workspace:\n{steps}"
        );
    }

    #[test]
    fn regenerate_orb_records_and_pushes_when_record_enabled() {
        let opts = PatchOpts {
            record_contexts: vec!["release".to_string()],
            record_push_ssh_fingerprint: "SHA256:test".to_string(),
            ..make_opts()
        };
        let steps = pack_validate_steps(&opts).join("\n");
        // The push happens in regenerate-orb (early) — there is no separate push job.
        assert!(
            !steps.contains("name: push-orb"),
            "there must be no separate push-orb job:\n{steps}"
        );
        let regen = steps
            .split("name: regenerate-orb")
            .nth(1)
            .unwrap()
            .split("\n      - ")
            .next()
            .unwrap();
        assert!(
            !regen.contains("no_record"),
            "regenerate-orb must record (no no_record) when auto-record is on:\n{regen}"
        );
        assert!(
            regen.contains("ssh_fingerprint: \"SHA256:test\""),
            "regenerate-orb must pass the configured write-key fingerprint:\n{regen}"
        );
        assert!(
            regen.contains("requires: [build-binary, common-tests]"),
            "regenerate-orb must be gated on build-binary + the test job:\n{regen}"
        );
    }

    #[test]
    fn regenerate_orb_fingerprint_optional_and_no_record_when_disabled() {
        // record on, no fingerprint → records, no ssh_fingerprint line.
        let with_record = PatchOpts {
            record_contexts: vec!["release".to_string()],
            ..make_opts()
        };
        let s1 = pack_validate_steps(&with_record).join("\n");
        assert!(
            !s1.contains("name: push-orb"),
            "no separate push job:\n{s1}"
        );
        assert!(
            !s1.contains("ssh_fingerprint:"),
            "no ssh_fingerprint line when unset (ambient fallback):\n{s1}"
        );
        assert!(
            !s1.contains("no_record"),
            "regenerate-orb records when auto-record is on:\n{s1}"
        );
        // record off → regenerate-orb validates only (no_record), no push.
        let s2 = pack_validate_steps(&make_opts()).join("\n");
        assert!(
            s2.contains("no_record: true"),
            "regenerate-orb must be no_record when auto-record is disabled:\n{s2}"
        );
        assert!(
            !s2.contains("name: push-orb"),
            "no push job when record off:\n{s2}"
        );
    }

    #[test]
    fn regenerate_orb_has_no_context_when_record_disabled() {
        let opts = make_opts(); // record_contexts empty
        let steps = pack_validate_steps(&opts).join("\n");
        // The validation workflow has no other context-bearing job, so any
        // `context:` line would be the record one leaking in.
        assert!(
            !steps.contains("context:"),
            "no context must be attached when auto-record is disabled:\n{steps}"
        );
    }

    // ── patch_release: now a no-op ────────────────────────────────────────────
    // All orb release wiring (jobs + workflow) moved to patch_build in config.yml.
    // The tag-triggered `orb-release:` workflow in config.yml replaces the
    // approval-triggered inline jobs that were previously added to release.yml.

    #[test]
    fn patch_release_is_noop_without_a_release_gate() {
        let fixture = RELEASE_FIXTURE;
        let (output, report) = patch_release(fixture, &make_opts());
        assert_eq!(
            output, fixture,
            "patch_release must be a no-op: content must be unchanged"
        );
        assert!(
            report.insertions.is_empty(),
            "patch_release must report no insertions: {:?}",
            report.insertions
        );
        assert!(
            report.skipped.is_empty(),
            "patch_release must report nothing skipped: {:?}",
            report.skipped
        );
    }

    // ── patch_release: release gate (gen-circleci-orb#462, D5) ────────────────

    const GATED_RELEASE_FIXTURE: &str = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@8.0.1

workflows:
  release:
    jobs:
      - toolkit/calculate_versions:
          name: calculate-versions

      - approve-release:
          type: approval
          requires: [calculate-versions]

      - toolkit/release_crate:
          name: release-mytool
          requires: [approve-release]
";

    fn gated_opts() -> PatchOpts {
        PatchOpts {
            release_gate_before: "approve-release".to_string(),
            ..make_opts()
        }
    }

    #[test]
    fn patch_release_adds_the_gate_jobs_and_leaves_the_approval_alone() {
        let (output, report) = patch_release(GATED_RELEASE_FIXTURE, &gated_opts());
        assert!(report.insertions.contains(&"release gate".to_string()));
        assert!(report.warnings.is_empty(), "{:?}", report.warnings);
        for job in MANAGED_RELEASE_GATE_JOBS {
            assert!(output.contains(&format!("name: {job}")), "{job}:\n{output}");
        }
        assert!(
            output.contains("      - approve-release:\n          type: approval\n          requires: [calculate-versions]\n"),
            "the consumer's approval job must be left exactly as written:\n{output}"
        );
        assert!(output.contains("          check: true"), "{output}");
        assert!(
            output.contains("orb-tools: circleci/orb-tools@"),
            "{output}"
        );
        assert!(
            output.contains("gen-circleci-orb: jerus-org/gen-circleci-orb@"),
            "{output}"
        );
        // The release itself is untouched: it still requires only the approval.
        assert!(output.contains("name: release-mytool\n          requires: [approve-release]"));
    }

    /// A job parameter that happens to contain `gen-circleci-orb:` (as
    /// toolkit/calculate_versions' `crates:` does) is not an orb pin: the
    /// gate's jobs still need `gen-circleci-orb` declared under `orbs:`.
    #[test]
    fn patch_release_pins_the_orb_when_only_a_job_parameter_names_it() {
        let fixture = GATED_RELEASE_FIXTURE.replace(
            "          name: calculate-versions\n",
            "          name: calculate-versions\n          crates: \"gen-circleci-orb:gen-circleci-orb-v\"\n",
        );
        let (output, report) = patch_release(&fixture, &gated_opts());
        assert!(
            report
                .insertions
                .contains(&"gen-circleci-orb orb".to_string()),
            "{output}"
        );
        let orbs = &output[output.find("orbs:").unwrap()..output.find("workflows:").unwrap()];
        assert!(
            orbs.contains("  gen-circleci-orb: jerus-org/gen-circleci-orb@"),
            "{output}"
        );
        assert_eq!(resync_release(&output, &gated_opts()).0, output);
    }

    #[rstest]
    #[case::pinned("orbs:\n  gen-circleci-orb: jerus-org/gen-circleci-orb@0.2.0\n", true)]
    #[case::managed_block(
        "orbs:\n  # >>> gen-circleci-orb\n  gen-circleci-orb: jerus-org/gen-circleci-orb@0.2.0\n  # <<< gen-circleci-orb\n",
        true
    )]
    #[case::only_a_job_parameter(
        "orbs:\n  toolkit: jerus-org/circleci-toolkit@8.0.1\nworkflows:\n  release:\n    jobs:\n      - toolkit/calculate_versions:\n          crates: \"gen-circleci-orb:gen-circleci-orb-v\"\n",
        false
    )]
    #[case::inline_orb_definition(
        "orbs:\n  mine:\n    orbs:\n      gen-circleci-orb: jerus-org/gen-circleci-orb@0.2.0\n",
        false
    )]
    #[case::longer_key("orbs:\n  gen-circleci-orb-extra: jerus-org/extra@1.0.0\n", false)]
    #[case::no_orbs_section("jobs:\n  gen-circleci-orb:\n    docker: []\n", false)]
    fn orbs_declares_counts_only_orbs_entries(#[case] content: &str, #[case] expected: bool) {
        assert_eq!(orbs_declares(content, "gen-circleci-orb"), expected);
    }

    /// A consumer's own release job that shares a name with a validation job
    /// (jci-audit's release.yml builds its binary in a job named
    /// `build-binary`) is not the generator's to remove from release.yml.
    #[test]
    fn resync_release_keeps_a_consumer_job_named_like_a_validation_job() {
        let fixture = GATED_RELEASE_FIXTURE.replace(
            "      - toolkit/release_crate:\n",
            "      - gen-circleci-orb/build_rust_binary:\n          name: build-binary\n          package: mytool\n          requires: [approve-release]\n\n      - toolkit/release_crate:\n",
        );
        let (output, _) = resync_release(&fixture, &gated_opts());
        assert!(
            output.contains("          name: build-binary\n          package: mytool\n          requires: [approve-release]\n"),
            "the consumer's build-binary job must survive the re-sync:\n{output}"
        );
        assert!(
            output.contains("name: release-gate-build-binary"),
            "{output}"
        );
        assert_eq!(resync_release(&output, &gated_opts()).0, output);
    }

    #[test]
    fn patch_release_gate_never_records_or_pushes() {
        let opts = PatchOpts {
            record_contexts: vec!["release".to_string()],
            record_push_ssh_fingerprint: "SHA256:abc".to_string(),
            ..gated_opts()
        };
        let (output, _) = patch_release(GATED_RELEASE_FIXTURE, &opts);
        let gate = &output[output.find("release-gate-build-binary").unwrap()..];
        for forbidden in [
            "ssh_fingerprint",
            "allow_main_record",
            "context:",
            "persist_orb_workspace",
            "checkout: false",
        ] {
            assert!(!gate.contains(forbidden), "`{forbidden}` in gate:\n{gate}");
        }
    }

    /// The consumer wires the approval to the gate themselves; `update`
    /// reports (and `update --check` fails) until they do, naming the line to
    /// write, whatever shape their `requires:` takes.
    #[rstest]
    #[case::inline_missing(
        "          requires: [calculate-versions]\n",
        Some("requires: [calculate-versions, release-gate-review-orb]")
    )]
    #[case::inline_present(
        "          requires: [calculate-versions, release-gate-review-orb]\n",
        None
    )]
    #[case::block_missing(
        "          requires:\n            - calculate-versions\n",
        Some("requires: [calculate-versions, release-gate-review-orb]")
    )]
    #[case::block_present(
        "          requires:\n            - calculate-versions\n            - release-gate-review-orb # gate\n",
        None
    )]
    #[case::no_requires("", Some("requires: [release-gate-review-orb]"))]
    fn release_gate_problems_until_the_approval_requires_the_gate(
        #[case] requires: &str,
        #[case] expected: Option<&str>,
    ) {
        let content = format!(
            "version: 2.1\n\norbs:\n  toolkit: jerus-org/circleci-toolkit@8.0.1\n\nworkflows:\n  release:\n    jobs:\n      - toolkit/calculate_versions:\n          name: calculate-versions\n      - approve-release:\n          type: approval\n{requires}"
        );
        let (output, _) = patch_release(&content, &gated_opts());
        let problems = release_gate_problems(&output, &gated_opts());
        match expected {
            None => assert!(problems.is_empty(), "{problems:?}"),
            Some(line) => {
                assert_eq!(problems.len(), 1, "{problems:?}");
                assert!(problems[0].contains("approve-release"), "{problems:?}");
                assert!(problems[0].contains(line), "{problems:?}");
            }
        }
        let (resynced, _) = resync_release(&output, &gated_opts());
        assert_eq!(resynced, output, "resync must reproduce the same file");
    }

    #[test]
    fn release_gate_problems_names_a_missing_job_and_is_empty_when_off() {
        let missing = PatchOpts {
            release_gate_before: "approve-it".to_string(),
            ..make_opts()
        };
        let problems = release_gate_problems(GATED_RELEASE_FIXTURE, &missing);
        assert!(
            problems.iter().any(|p| p.contains("approve-it")),
            "{problems:?}"
        );
        assert!(release_gate_problems(GATED_RELEASE_FIXTURE, &make_opts()).is_empty());
    }

    #[test]
    fn resync_release_is_idempotent_and_reversible() {
        let opts = gated_opts();
        let (once, _) = resync_release(GATED_RELEASE_FIXTURE, &opts);
        let (twice, report) = resync_release(&once, &opts);
        assert_eq!(once, twice, "a second resync must be a no-op");
        assert!(report.warnings.is_empty(), "{:?}", report.warnings);
        let stripped = strip_managed(&once).0;
        assert!(!stripped.contains("release-gate"), "{stripped}");
        assert!(
            stripped
                .contains("          type: approval\n          requires: [calculate-versions]\n"),
            "{stripped}"
        );
    }

    #[test]
    fn patch_release_warns_and_changes_nothing_when_the_workflow_is_missing() {
        let opts = PatchOpts {
            release_workflow: "publish".to_string(),
            ..gated_opts()
        };
        let (output, report) = patch_release(GATED_RELEASE_FIXTURE, &opts);
        assert_eq!(output, GATED_RELEASE_FIXTURE);
        assert!(report.warnings.iter().any(|w| w.contains("publish")));
    }

    // ── patch_build: orb-release jobs in config.yml ───────────────────────────

    // ── gen-circleci-orb orb entry ────────────────────────────────────────────

    #[test]
    fn patch_build_adds_gen_circleci_orb_to_orbs_section() {
        let (output, report) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            output.contains("gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1"),
            "missing gen-circleci-orb orb entry:\n{output}"
        );
        let orbs_pos = output.find("orbs:").expect("no orbs: section");
        let jobs_pos = output.find("\njobs:").expect("no jobs: section");
        let pos = output
            .find("gen-circleci-orb: jerus-org")
            .expect("no gen-circleci-orb entry");
        assert!(
            pos > orbs_pos && pos < jobs_pos,
            "gen-circleci-orb must be inside orbs section:\n{output}"
        );
        assert!(
            report
                .insertions
                .iter()
                .any(|s| s.contains("gen-circleci-orb orb")),
            "report missing gen-circleci-orb insertion"
        );
    }

    #[test]
    fn gen_circleci_orb_version_uses_opts_value() {
        let opts = PatchOpts {
            gen_circleci_orb_version: "9.8.7".to_string(),
            ..make_opts()
        };
        let (output, _) = patch_build(BUILD_FIXTURE, &opts);
        assert!(
            output.contains("gen-circleci-orb: jerus-org/gen-circleci-orb@9.8.7"),
            "gen-circleci-orb orb must use version from opts:\n{output}"
        );
    }

    #[test]
    fn gen_circleci_orb_orb_entry_is_idempotent() {
        let (first, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let (second, second_report) = patch_build(&first, &make_opts());
        assert_eq!(first, second, "second patch changed content");
        assert!(
            second_report
                .skipped
                .iter()
                .any(|s| s.contains("gen-circleci-orb orb")),
            "expected gen-circleci-orb orb skipped on second run:\n{:?}",
            second_report.skipped
        );
    }

    // ── orb-release workflow: orb job references (no inline job defs) ─────────

    #[test]
    fn no_inline_orb_release_jobs_in_jobs_section() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let jobs_end = output.find("\nworkflows:").expect("no workflows: section");
        let jobs_section = &output[..jobs_end];
        assert!(
            !jobs_section.contains("  orb-release-binary:"),
            "orb-release-binary must NOT be an inline job definition:\n{jobs_section}"
        );
        assert!(
            !jobs_section.contains("  orb-release-container:"),
            "orb-release-container must NOT be an inline job definition:\n{jobs_section}"
        );
        assert!(
            !jobs_section.contains("  orb-release-ensure-registered-"),
            "ensure-registered must NOT be an inline job definition:\n{jobs_section}"
        );
    }

    #[test]
    fn orb_release_workflow_uses_build_container_orb_job() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            after_wf.contains("gen-circleci-orb/build_container:"),
            "orb-release must use gen-circleci-orb/build_container orb job:\n{after_wf}"
        );
        assert!(
            after_wf.contains("name: orb-release-container"),
            "build_container step must be named orb-release-container:\n{after_wf}"
        );
    }

    #[test]
    fn orb_release_omits_binary_build_and_verify_jobs() {
        // #201: the release-time compile (orb-release-binary) and verify-orb are
        // redundant for the binstall method — the container Dockerfile builds the
        // binary itself via `cargo install` (#200), so a persisted workspace binary
        // is never consumed, and the committed orb source is already regenerated +
        // checked on every PR (regenerate-orb + `update --check`). Neither job is
        // emitted; pack and container gate directly on the release tag.
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            !after_wf.contains("name: orb-release-binary"),
            "orb-release must NOT emit the redundant binary-build job:\n{after_wf}"
        );
        assert!(
            !after_wf.contains("name: verify-orb"),
            "orb-release must NOT emit the redundant verify-orb job:\n{after_wf}"
        );
        assert!(
            !after_wf.contains("requires: [verify-orb]")
                && !after_wf.contains("requires: [orb-release-binary]"),
            "no surviving job may require a removed job:\n{after_wf}"
        );
    }

    #[test]
    fn build_container_step_has_binary_docker_and_prefix_params() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_container = output
            .split("name: orb-release-container")
            .nth(1)
            .expect("no orb-release-container step");
        let step = after_container
            .split("\n      - ")
            .next()
            .unwrap_or(after_container);
        assert!(
            step.contains("binary: mytool"),
            "build_container step must pass binary param:\n{step}"
        );
        assert!(
            step.contains("docker_namespace: my-docker-org"),
            "build_container step must pass docker_namespace param:\n{step}"
        );
        assert!(
            step.contains("crate_tag_prefix: mytool-v"),
            "build_container step must pass crate_tag_prefix param:\n{step}"
        );
        assert!(
            step.contains("context: [docker]"),
            "build_container step must set docker context:\n{step}"
        );
    }

    #[test]
    fn orb_release_workflow_uses_ensure_orb_registered_orb_job() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            after_wf.contains("gen-circleci-orb/ensure_orb_registered:"),
            "orb-release must use gen-circleci-orb/ensure_orb_registered orb job:\n{after_wf}"
        );
        assert!(
            after_wf.contains("name: orb-release-ensure-registered-my-org"),
            "ensure_orb_registered step must be named correctly:\n{after_wf}"
        );
    }

    #[test]
    fn ensure_orb_registered_step_has_orb_name() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_ensure = output
            .split("name: orb-release-ensure-registered-my-org")
            .nth(1)
            .expect("no ensure-registered step");
        let step = after_ensure
            .split("\n      - ")
            .next()
            .unwrap_or(after_ensure);
        assert!(
            step.contains("orb_name: my-org/mytool"),
            "ensure_orb_registered step must set orb_name:\n{step}"
        );
        assert!(
            step.contains("context: [orb-publishing]"),
            "ensure_orb_registered step must set orb context:\n{step}"
        );
    }

    #[test]
    fn ensure_orb_registered_step_sets_private_for_private_ns() {
        let opts = PatchOpts {
            namespaces: vec!["private-ns".to_string()],
            private_namespaces: vec!["private-ns".to_string()],
            ..make_opts()
        };
        let (output, _) = patch_build(BUILD_FIXTURE, &opts);
        let after_ensure = output
            .split("name: orb-release-ensure-registered-private-ns")
            .nth(1)
            .expect("no ensure-registered step for private-ns");
        let step = after_ensure
            .split("\n      - ")
            .next()
            .unwrap_or(after_ensure);
        assert!(
            step.contains("private: true"),
            "ensure_orb_registered step must set private: true for private namespace:\n{step}"
        );
    }

    #[test]
    fn ensure_orb_registered_step_omits_private_for_public_ns() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_ensure = output
            .split("name: orb-release-ensure-registered-my-org")
            .nth(1)
            .expect("no ensure-registered step");
        let step = after_ensure
            .split("\n      - ")
            .next()
            .unwrap_or(after_ensure);
        assert!(
            !step.contains("private:"),
            "public namespace ensure step must NOT set private:\n{step}"
        );
    }

    // ── patch_build: orb-release workflow section ─────────────────────────────

    #[test]
    fn patch_build_adds_orb_release_workflow_section() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            output.contains("  orb-release:"),
            "orb-release workflow section missing:\n{output}"
        );
        // Must appear in the workflows section (after `workflows:`)
        let wf_pos = output.find("\nworkflows:").expect("no workflows: section");
        let orb_release_pos = output
            .find("  orb-release:")
            .expect("no orb-release workflow");
        assert!(
            orb_release_pos > wf_pos,
            "orb-release: must be inside the workflows: section:\n{output}"
        );
    }

    #[test]
    fn orb_release_workflow_steps_have_tag_filters() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        // After the orb-release workflow section starts, every step must have tag filters
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            after_wf.contains("tags:"),
            "orb-release workflow steps must have tags: filter:\n{after_wf}"
        );
        assert!(
            after_wf.contains("/^mytool-v.*/"),
            "orb-release workflow must filter on crate_tag_prefix pattern:\n{after_wf}"
        );
    }

    #[test]
    fn orb_release_workflow_steps_have_branches_ignore_all() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            after_wf.contains("branches:"),
            "orb-release workflow steps must have branches: filter:\n{after_wf}"
        );
        assert!(
            after_wf.contains("ignore: /.*/"),
            "orb-release workflow must ignore all branches (tag-triggered only):\n{after_wf}"
        );
    }

    #[test]
    fn orb_release_pack_uses_checkout_false_with_presteps() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            after_wf.contains("checkout: false"),
            "orb-release pack step must use checkout: false so orb-tools owns the workspace contract:\n{after_wf}"
        );
        assert!(
            after_wf.contains("pre-steps:"),
            "orb-release pack must have pre-steps for checkout + version injection:\n{after_wf}"
        );
        // checkout must be a pre-step
        let after_pack = after_wf
            .split("orb-release-pack")
            .nth(1)
            .expect("no orb-release-pack step");
        assert!(
            after_pack
                .split("orb-tools/publish:")
                .next()
                .unwrap_or("")
                .contains("- checkout"),
            "checkout must appear in orb-release-pack pre-steps:\n{after_pack}"
        );
    }

    #[test]
    fn orb_release_pack_pre_steps_inject_version_into_executor() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_pack = output
            .split("orb-release-pack")
            .nth(1)
            .expect("no orb-release-pack step");
        assert!(
            after_pack.contains("sed -i"),
            "orb-release-pack pre-steps must inject version via sed:\n{after_pack}"
        );
        assert!(
            after_pack.contains("s/default: latest/default:"),
            "sed must replace 'default: latest' with the release version:\n{after_pack}"
        );
        assert!(
            after_pack.contains("executors/default.yml"),
            "sed must target the executor's default.yml:\n{after_pack}"
        );
        // Version is derived from CIRCLE_TAG by stripping the crate tag prefix
        assert!(
            after_pack.contains("CIRCLE_TAG#mytool-v"),
            "pack pre-steps must strip crate_tag_prefix from CIRCLE_TAG to get version:\n{after_pack}"
        );
    }

    #[test]
    fn orb_release_publish_normalizes_circle_tag() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_publish = output
            .split("      - orb-tools/publish:")
            .nth(1)
            .expect("no orb-tools/publish step in orb-release workflow");
        assert!(
            after_publish.contains("Normalize CIRCLE_TAG"),
            "publish pre-step must normalize CIRCLE_TAG for orb-tools/publish:\n{after_publish}"
        );
        // Strip the crate tag prefix; add 'v' for orb-tools version format
        assert!(
            after_publish.contains("CIRCLE_TAG=v${"),
            "publish must set CIRCLE_TAG with v prefix (orb-tools requires v-prefixed semver):\n{after_publish}"
        );
        assert!(
            after_publish.contains("CIRCLE_TAG#mytool-v"),
            "publish must strip crate_tag_prefix when normalising CIRCLE_TAG:\n{after_publish}"
        );
        assert!(
            after_publish.contains("BASH_ENV"),
            "publish must export CIRCLE_TAG via BASH_ENV:\n{after_publish}"
        );
    }

    #[test]
    fn orb_release_publish_has_enable_pr_comment_false() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_publish = output
            .split("      - orb-tools/publish:")
            .nth(1)
            .expect("no orb-tools/publish step");
        let publish_block = after_publish
            .split("\n      - ")
            .next()
            .unwrap_or(after_publish);
        assert!(
            publish_block.contains("enable_pr_comment: false"),
            "publish must set enable_pr_comment: false (no PR to comment on in tag-triggered pipeline):\n{publish_block}"
        );
    }

    #[test]
    fn orb_release_publish_requires_container_pack_and_ensure() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_publish = output
            .split("      - orb-tools/publish:")
            .nth(1)
            .expect("no orb-tools/publish step");
        let publish_block = after_publish
            .split("\n      - ")
            .next()
            .unwrap_or(after_publish);
        assert!(
            publish_block.contains("orb-release-container"),
            "publish must require orb-release-container:\n{publish_block}"
        );
        assert!(
            publish_block.contains("orb-release-pack"),
            "publish must require orb-release-pack:\n{publish_block}"
        );
        assert!(
            publish_block.contains("orb-release-ensure-registered-my-org"),
            "publish must require orb-release-ensure-registered-my-org:\n{publish_block}"
        );
    }

    #[test]
    fn patch_build_wraps_the_three_managed_blocks_in_markers() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        // The three orb-managed regions (orbs entry, validation jobs, orb-release
        // workflow) are each wrapped in begin/end markers so `update` can replace
        // them surgically without touching the consumer's own content.
        assert_eq!(
            output.matches(MANAGED_BEGIN).count(),
            3,
            "expected 3 managed-block begin markers:\n{output}"
        );
        assert_eq!(
            output.matches(MANAGED_END).count(),
            3,
            "expected 3 managed-block end markers:\n{output}"
        );
        // The validation jobs block is marked at job indentation (6 spaces).
        assert!(
            output.contains(&format!("      {MANAGED_BEGIN}")),
            "validation jobs block must be marked at 6-space indent:\n{output}"
        );
        // The orbs entry and orb-release workflow are marked at 2-space indent.
        assert!(
            output.contains(&format!("  {MANAGED_BEGIN}")),
            "orbs entry / orb-release must be marked at 2-space indent:\n{output}"
        );
    }

    #[test]
    fn resync_is_stable_when_run_twice() {
        // `update` must not churn: re-syncing an already-resynced config is a
        // no-op. (The first resync may cosmetically reorder the orbs entry, which
        // is why we assert stability rather than exact reproduction of the
        // original patch_build output.)
        let opts = make_opts();
        let (patched, _) = patch_build(BUILD_FIXTURE, &opts);
        let (r1, _) = resync_build(&patched, &opts);
        let (r2, _) = resync_build(&r1, &opts);
        assert_eq!(
            r1, r2,
            "running update twice must be stable:\n--- r1 ---\n{r1}\n--- r2 ---\n{r2}"
        );
    }

    #[test]
    fn resync_with_mcp_is_stable_and_warning_free() {
        // Gap B (#155): when mcp is enabled the gen-orb-mcp orb declaration must be
        // round-trip stable — resync must neither churn it nor flag it as
        // "unrecognised content inside a managed region". (Regression: patch_step0b
        // wrapped it in managed markers that strip_managed didn't recognise.)
        let opts = make_opts_mcp();
        let (patched, _) = patch_build(BUILD_FIXTURE, &opts);
        let (r1, r1_report) = resync_build(&patched, &opts);
        let (r2, _) = resync_build(&r1, &opts);
        assert!(
            r1_report.warnings.is_empty(),
            "resync must not flag the gen-orb-mcp orb as unrecognised:\n{:?}",
            r1_report.warnings
        );
        assert_eq!(
            r1, r2,
            "update with mcp must be stable across runs:\n--- r1 ---\n{r1}\n--- r2 ---\n{r2}"
        );
        assert!(
            r1.contains("gen-orb-mcp: jerus-org/gen-orb-mcp@0.1.48"),
            "gen-orb-mcp orb declaration must survive resync:\n{r1}"
        );
    }

    #[test]
    fn resync_migrates_an_unmarked_old_flow_config() {
        let (out, _) = resync_build(OLD_FLOW_FIXTURE, &make_opts());
        assert!(
            out.contains(MANAGED_BEGIN),
            "managed markers must be added:\n{out}"
        );
        // consumer's own job preserved
        assert!(
            out.contains("- toolkit/common_tests"),
            "consumer jobs must be preserved:\n{out}"
        );
        // old end-of-workflow push-orb removed (record off → new flow has none)
        assert!(
            !out.contains("name: push-orb"),
            "the old push-orb job must be removed:\n{out}"
        );
        // new flow: regenerate-orb gated on build-binary + the test job
        assert!(
            out.contains("requires: [build-binary, common-tests]"),
            "regenerate-orb must be re-wired to the new flow:\n{out}"
        );
        // orb-release regenerated to the new flow: pack + container, and NOT the
        // removed release-time compile / verify-orb jobs (#201)
        assert!(
            out.contains("name: orb-release-pack") && out.contains("name: orb-release-container"),
            "orb-release must regenerate its pack + container jobs:\n{out}"
        );
        assert!(
            !out.contains("name: verify-orb") && !out.contains("name: orb-release-binary"),
            "resync must strip the removed verify-orb / orb-release-binary jobs:\n{out}"
        );
        // exactly one orbs entry (not duplicated)
        assert_eq!(
            out.matches("gen-circleci-orb: jerus-org/gen-circleci-orb@")
                .count(),
            1,
            "must keep exactly one gen-circleci-orb orbs entry:\n{out}"
        );
    }

    const OLD_FLOW_FIXTURE: &str = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@6.0.0
  gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1
  orb-tools: circleci/orb-tools@12.3.3

workflows:
  validation:
    jobs:
      - toolkit/common_tests
      - gen-circleci-orb/build_rust_binary:
          name: build-binary
          package: mytool
          requires: [common-tests]
      - gen-circleci-orb/generate:
          name: regenerate-orb
          binary: mytool
          orb_dir: orb
          no_record: true
          requires: [build-binary]
      - orb-tools/pack:
          name: pack-orb
          requires: [regenerate-orb]
      - orb-tools/review:
          name: review-orb
          requires: [pack-orb]
      - gen-circleci-orb/generate:
          name: push-orb
          binary: mytool
          requires: [pack-orb, review-orb]

  orb-release:
    jobs:
      - gen-circleci-orb/build_rust_binary:
          name: orb-release-binary
          package: mytool
";

    // A config whose validation managed-END marker has been deleted, leaving a
    // user job (`user-coverage`) immediately after where the marker used to be.
    // A blind drain-between-markers would consume the user job (it falls inside
    // the orphaned begin..next-end span); content-matched removal must not.
    const DAMAGED_END_MARKER_FIXTURE: &str = "\
version: 2.1

orbs:
  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
  gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1
  # <<< gen-circleci-orb
  toolkit: jerus-org/circleci-toolkit@6.0.0
  orb-tools: circleci/orb-tools@12.3.3

workflows:
  validation:
    jobs:
      - toolkit/common_tests
      # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
      - gen-circleci-orb/build_rust_binary:
          name: build-binary
          package: mytool
          requires: [common-tests]
      - gen-circleci-orb/generate:
          name: regenerate-orb
          binary: mytool
          requires: [build-binary]
      - orb-tools/pack:
          name: pack-orb
          requires: [regenerate-orb]
      - orb-tools/review:
          name: review-orb
          requires: [pack-orb]
      - codecov/upload:
          name: user-coverage
          requires: [review-orb]

  orb-release:
    # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
    jobs:
      - gen-circleci-orb/build_rust_binary:
          name: orb-release-binary
          package: mytool
    # <<< gen-circleci-orb
";

    #[test]
    fn resync_does_not_over_consume_user_content_when_a_marker_is_damaged() {
        let (out, _) = resync_build(DAMAGED_END_MARKER_FIXTURE, &make_opts());
        assert!(
            out.contains("name: user-coverage"),
            "user content after a damaged managed-end marker must be preserved:\n{out}"
        );
        // the managed wiring is still re-synced (markers restored).
        assert!(
            out.contains("name: build-binary"),
            "managed jobs kept:\n{out}"
        );
        assert!(out.contains(MANAGED_BEGIN), "markers restored:\n{out}");
    }

    // orbs + orb-release keep their markers; the validation block's markers were
    // removed and it is left on the OLD flow (push-orb present). The presence of
    // markers elsewhere must NOT route us to a marker-only strip that misses the
    // unmarked block — content matching locates it by job name regardless.
    const PARTIAL_MARKERS_FIXTURE: &str = "\
version: 2.1

orbs:
  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
  gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1
  # <<< gen-circleci-orb
  toolkit: jerus-org/circleci-toolkit@6.0.0
  orb-tools: circleci/orb-tools@12.3.3

workflows:
  validation:
    jobs:
      - toolkit/common_tests
      - gen-circleci-orb/build_rust_binary:
          name: build-binary
          package: mytool
          requires: [common-tests]
      - gen-circleci-orb/generate:
          name: regenerate-orb
          binary: mytool
          no_record: true
          requires: [build-binary]
      - orb-tools/pack:
          name: pack-orb
          requires: [regenerate-orb]
      - orb-tools/review:
          name: review-orb
          requires: [pack-orb]
      - gen-circleci-orb/generate:
          name: push-orb
          binary: mytool
          requires: [pack-orb, review-orb]

  orb-release:
    # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
    jobs:
      - gen-circleci-orb/build_rust_binary:
          name: orb-release-binary
          package: mytool
    # <<< gen-circleci-orb
";

    #[test]
    fn resync_with_partial_markers_still_resyncs_the_unmarked_block() {
        let (out, _) = resync_build(PARTIAL_MARKERS_FIXTURE, &make_opts());
        assert!(
            !out.contains("name: push-orb"),
            "the unmarked-but-stale validation block must still be re-synced:\n{out}"
        );
        assert!(
            out.contains("- toolkit/common_tests"),
            "consumer jobs preserved:\n{out}"
        );
    }

    // A user job placed INSIDE an intact validation managed region. Content
    // matching keeps it (it is not one of ours), and a warning surfaces it so
    // the operator knows custom content lives in a managed block.
    const CUSTOM_INSIDE_BLOCK_FIXTURE: &str = "\
version: 2.1

orbs:
  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
  gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1
  # <<< gen-circleci-orb
  toolkit: jerus-org/circleci-toolkit@6.0.0
  orb-tools: circleci/orb-tools@12.3.3

workflows:
  validation:
    jobs:
      - toolkit/common_tests
      # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
      - gen-circleci-orb/build_rust_binary:
          name: build-binary
          package: mytool
          requires: [common-tests]
      - my-org/custom:
          name: user-extra
          requires: [build-binary]
      - orb-tools/pack:
          name: pack-orb
          requires: [build-binary]
      - orb-tools/review:
          name: review-orb
          requires: [pack-orb]
      # <<< gen-circleci-orb

  orb-release:
    # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
    jobs:
      - gen-circleci-orb/build_rust_binary:
          name: orb-release-binary
          package: mytool
    # <<< gen-circleci-orb
";

    #[test]
    fn resync_warns_when_user_content_sits_inside_a_managed_region() {
        let (out, report) = resync_build(CUSTOM_INSIDE_BLOCK_FIXTURE, &make_opts());
        assert!(
            out.contains("name: user-extra"),
            "user content inside a managed region must be preserved, not dropped:\n{out}"
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("user-extra") || w.contains("unrecognized")),
            "a warning must flag user content kept inside a managed region: {:?}",
            report.warnings
        );
    }

    #[test]
    fn validation_orb_chain_is_filtered_off_main() {
        let opts = PatchOpts {
            record_contexts: vec!["release".to_string()],
            ..make_opts()
        };
        let steps = pack_validate_steps(&opts).join("\n");
        let block = |name: &str| {
            steps
                .split(&format!("name: {name}"))
                .nth(1)
                .unwrap_or_else(|| panic!("job {name} not found:\n{steps}"))
                .split("\n      - ")
                .next()
                .unwrap()
                .to_string()
        };
        for job in ["regenerate-orb", "pack-orb", "review-orb"] {
            let b = block(job);
            assert!(
                b.contains("ignore:") && b.contains("- main"),
                "{job} must be filtered off main:\n{b}"
            );
        }
        // regenerate-orb is the job that pushes (when recording); it stays on PR
        // branches via `ignore: main` and still validates on forked PRs — the
        // binary's branch guard skips the push there, so no separate forked-PR
        // filter is needed.
    }

    #[test]
    fn orb_release_pack_and_container_gate_on_tag_publish_requires_both() {
        // #201: with orb-release-binary + verify-orb removed, pack and container
        // start directly on the release tag (no `requires`), and publish gates on
        // both plus the ensure-registered job.
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let pack_block = output
            .split("name: orb-release-pack")
            .nth(1)
            .unwrap()
            .split("\n      - ")
            .next()
            .unwrap()
            .to_string();
        assert!(
            !pack_block.contains("requires:"),
            "orb-release-pack must gate on the tag, not a job:\n{pack_block}"
        );
        let container_block = output
            .split("name: orb-release-container")
            .nth(1)
            .unwrap()
            .split("\n      - ")
            .next()
            .unwrap()
            .to_string();
        assert!(
            !container_block.contains("requires:"),
            "orb-release-container must gate on the tag, not a job:\n{container_block}"
        );
        let publish_block = output
            .split("      - orb-tools/publish:")
            .nth(1)
            .expect("no publish step")
            .split("\n      - ")
            .next()
            .unwrap()
            .to_string();
        assert!(
            publish_block.contains("orb-release-container")
                && publish_block.contains("orb-release-pack"),
            "publish must require both container and pack:\n{publish_block}"
        );
    }

    #[test]
    fn orb_release_publish_has_orb_name_and_pub_type() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_publish = output
            .split("      - orb-tools/publish:")
            .nth(1)
            .expect("no orb-tools/publish step");
        let publish_block = after_publish
            .split("\n      - ")
            .next()
            .unwrap_or(after_publish);
        assert!(
            publish_block.contains("orb_name: my-org/mytool"),
            "publish must set orb_name:\n{publish_block}"
        );
        assert!(
            publish_block.contains("pub_type: production"),
            "publish must set pub_type: production:\n{publish_block}"
        );
        assert!(
            publish_block.contains("vcs_type: github"),
            "publish must set vcs_type: github:\n{publish_block}"
        );
    }

    #[test]
    fn patch_build_orb_release_is_idempotent() {
        let (first, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let (second, second_report) = patch_build(&first, &make_opts());
        assert_eq!(
            first, second,
            "second patch must not change content — not idempotent"
        );
        // The orb-release jobs and workflow should be reported as skipped
        assert!(
            second_report
                .skipped
                .iter()
                .any(|s| s.contains("orb-release")),
            "expected orb-release entries skipped on second run:\n{:?}",
            second_report.skipped
        );
    }

    #[test]
    fn patch_build_orb_release_works_when_no_jobs_section() {
        let (output, _) = patch_build(BUILD_FIXTURE_NO_JOBS, &make_opts());
        assert!(
            output.contains("gen-circleci-orb/build_rust_binary:"),
            "build_rust_binary orb job ref missing when no pre-existing jobs section:\n{output}"
        );
        assert!(
            output.contains("gen-circleci-orb/build_container:"),
            "build_container orb job ref missing when no pre-existing jobs section:\n{output}"
        );
        assert!(
            output.contains("  orb-release:"),
            "orb-release workflow section missing when no pre-existing jobs section:\n{output}"
        );
    }

    #[test]
    fn patch_build_per_namespace_orb_release_ensure_and_publish() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_two_ns());
        // Both namespaces get their own ensure_orb_registered step and publish step
        assert!(
            output.contains("name: orb-release-ensure-registered-my-org"),
            "missing ensure step for my-org:\n{output}"
        );
        assert!(
            output.contains("name: orb-release-ensure-registered-other-org"),
            "missing ensure step for other-org:\n{output}"
        );
        assert!(
            output.contains("name: publish-orb-my-org"),
            "missing publish-orb-my-org step:\n{output}"
        );
        assert!(
            output.contains("name: publish-orb-other-org"),
            "missing publish-orb-other-org step:\n{output}"
        );
    }

    // ── validation workflow: orb job references (not inline job defs) ────────

    #[test]
    fn validation_workflow_uses_build_rust_binary_orb_job() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let wf_start = output
            .find("  validation:")
            .expect("no validation workflow");
        let wf_section = &output[wf_start..];
        assert!(
            wf_section.contains("gen-circleci-orb/build_rust_binary:"),
            "validation workflow must reference gen-circleci-orb/build_rust_binary orb job (not an inline job def):\n{wf_section}"
        );
        assert!(
            wf_section.contains("name: build-binary"),
            "build_rust_binary step must be named build-binary:\n{wf_section}"
        );
    }

    #[test]
    fn validation_workflow_uses_generate_orb_job() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let wf_start = output
            .find("  validation:")
            .expect("no validation workflow");
        let wf_section = &output[wf_start..];
        assert!(
            wf_section.contains("gen-circleci-orb/generate:"),
            "validation workflow must reference gen-circleci-orb/generate orb job (not an inline job def):\n{wf_section}"
        );
        assert!(
            wf_section.contains("name: regenerate-orb"),
            "generate step must be named regenerate-orb:\n{wf_section}"
        );
    }

    #[test]
    fn no_inline_build_regen_job_defs_in_jobs_section() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        // Only inspect content before `workflows:` to isolate the jobs section
        let jobs_section = output.split("\nworkflows:").next().unwrap_or(&output);
        assert!(
            !jobs_section.contains("  build-binary:"),
            "build-binary must NOT appear as an inline job definition:\n{jobs_section}"
        );
        assert!(
            !jobs_section.contains("  regenerate-orb:"),
            "regenerate-orb must NOT appear as an inline job definition:\n{jobs_section}"
        );
    }

    #[test]
    fn validation_build_binary_starts_in_parallel() {
        // build-binary no longer depends on the test job — the release build runs
        // in parallel with the test suite; the gate moves to regenerate-orb.
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let bb_block = output
            .split("name: build-binary")
            .nth(1)
            .expect("no build-binary step in validation")
            .split("\n      - ")
            .next()
            .unwrap();
        assert!(
            !bb_block.contains("requires:"),
            "build-binary must start in parallel (no requires):\n{bb_block}"
        );
    }

    #[test]
    fn validation_generate_step_requires_build_binary_and_test_job() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_regen = output
            .split("name: regenerate-orb")
            .nth(1)
            .expect("no regenerate-orb step");
        let step_block = after_regen
            .split("\n      - ")
            .next()
            .unwrap_or(after_regen);
        assert!(
            step_block.contains("requires: [build-binary, common-tests]"),
            "regenerate-orb must require build-binary + the configured test job:\n{step_block}"
        );
    }

    const BUILD_FIXTURE: &str = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@6.0.0

jobs:
  some-job:
    docker:
      - image: cimg/base:stable
    steps:
      - run: echo hello

workflows:
  validation:
    jobs:
      - some-job
";

    // Typical toolkit 6.0 config: no top-level jobs section, only orbs + workflows.
    const BUILD_FIXTURE_NO_JOBS: &str = "\
version: 2.1

parameters:
  min_rust_version:
    type: string
    default: \"1.87\"

orbs:
  toolkit: jerus-org/circleci-toolkit@6.0.0

workflows:
  validation:
    jobs:
      - toolkit/required_builds:
          min_rust_version: << pipeline.parameters.min_rust_version >>

      - toolkit/common_tests:
          min_rust_version: << pipeline.parameters.min_rust_version >>

      - toolkit/idiomatic_rust:
          filters:
            branches:
              ignore: main
";

    const RELEASE_FIXTURE: &str = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@6.0.0

jobs:
  release-mytool:
    docker:
      - image: cimg/rust:stable
    steps:
      - checkout

workflows:
  release:
    jobs:
      - release-mytool
";

    // ── patch_build (no pre-existing jobs section) ───────────────────────────

    #[test]
    fn patch_build_wires_workflow_steps_when_no_jobs_section() {
        let (output, report) = patch_build(BUILD_FIXTURE_NO_JOBS, &make_opts());
        assert!(
            output.contains("gen-circleci-orb/build_rust_binary:"),
            "missing build_rust_binary orb step when no pre-existing jobs section:\n{output}"
        );
        assert!(
            output.contains("gen-circleci-orb/generate:"),
            "missing generate orb step when no pre-existing jobs section:\n{output}"
        );
        assert!(
            output.contains("orb-tools/pack:"),
            "pack step not wired into workflow:\n{output}"
        );
        assert!(
            output.contains("orb-tools/review:"),
            "review step not wired into workflow:\n{output}"
        );
        assert!(
            report.insertions.iter().any(|s| s.contains("workflow")),
            "report missing workflow steps"
        );
    }

    #[test]
    fn patch_build_test_generation_false_does_not_falsely_report_regen_job_insertion() {
        // Regression for a code-review finding on gen-circleci-orb#367 PR 2:
        // patch_step2_build_regen_jobs ignored the toggle and always reported
        // "inserted build-binary and regenerate-orb jobs" — even when
        // pack_validate_steps (guarded by the same toggle) never emits either
        // job, falsely claiming to the user (via init/update's println! of the
        // report) that something happened that did not.
        let opts = PatchOpts {
            test_generation: false,
            ..make_opts()
        };
        let (output, report) = patch_build(BUILD_FIXTURE_NO_JOBS, &opts);
        assert!(
            !output.contains("gen-circleci-orb/build_rust_binary:"),
            "build-binary must not be emitted when test_generation is false:\n{output}"
        );
        assert!(
            !report
                .insertions
                .iter()
                .any(|s| s.contains("build-binary and regenerate-orb")),
            "report must not claim build-binary/regenerate-orb jobs were inserted \
             when test_generation is false: {:?}",
            report.insertions
        );
        assert!(
            !report
                .skipped
                .iter()
                .any(|s| s.contains("build-binary and regenerate-orb")),
            "report must not mention build-binary/regenerate-orb at all \
             when test_generation is false: {:?}",
            report.skipped
        );
    }

    // ── patch_build: skip patterns defer testing, never generation ─────────────

    /// The text of one managed job in the patched validation workflow: from its
    /// `name:` line to the next job entry.
    fn job_block<'a>(output: &'a str, name: &str) -> &'a str {
        let start = output
            .find(&format!("name: {name}\n"))
            .unwrap_or_else(|| panic!("job {name} missing from:\n{output}"));
        let rest = &output[start..];
        let end = rest.find("\n      - ").unwrap_or(rest.len());
        &rest[..end]
    }

    const RENOVATE_FILTER: &str = r"- /^renovate\/.*$/";

    /// Generation must always happen: a dependency bump can change the
    /// generated orb, and the post-merge check cannot commit to `main` to fix
    /// it. So `build-binary` and `regenerate-orb` carry no skip-pattern filter.
    #[test]
    fn patch_build_always_regenerates_on_skip_pattern_branches() {
        let opts = PatchOpts {
            validation_skip_patterns: vec!["renovate/*".to_string()],
            // needs_generation_regen stays true (via record_contexts) with
            // test_generation off, isolating build-binary/regenerate-orb.
            record_contexts: vec!["release".to_string()],
            test_generation: false,
            ..make_opts()
        };
        let (output, _report) = patch_build(BUILD_FIXTURE_NO_JOBS, &opts);
        assert!(
            !output.contains("circleci-agent step halt"),
            "the validation chain must not use a pre-steps halt:\n{output}"
        );
        for job in ["build-binary", "regenerate-orb"] {
            assert!(
                !job_block(&output, job).contains(RENOVATE_FILTER),
                "{job} must run on skip-pattern branches:\n{output}"
            );
        }
        assert!(
            job_block(&output, "regenerate-orb").contains("- main"),
            "regenerate-orb must still skip main:\n{output}"
        );
    }

    /// The point of "always generate": on a skip-pattern branch `regenerate-orb`
    /// still carries its record settings (release context) and its dependencies, so the regenerated orb is committed to the PR branch.
    #[test]
    fn patch_build_regenerate_keeps_record_settings_on_skip_pattern_branches() {
        let opts = PatchOpts {
            validation_skip_patterns: vec!["renovate/*".to_string()],
            record_contexts: vec!["release".to_string()],
            test_generation: false,
            ..make_opts()
        };
        let (output, _report) = patch_build(BUILD_FIXTURE_NO_JOBS, &opts);
        let block = job_block(&output, "regenerate-orb");
        assert!(block.contains("context: [release]"), "{block}");
        assert!(block.contains("- main"), "{block}");
        assert!(block.contains("requires: [build-binary"), "{block}");
        assert!(!block.contains("no_record"), "{block}");
    }

    /// Only the testing of the generated orb is deferred to the post-merge
    /// chain: `pack-orb` and `review-orb` are filtered out on skip-pattern
    /// branches (no container starts), generation is not.
    #[test]
    fn patch_build_skips_only_pack_and_review_on_skip_pattern_branches() {
        let opts = PatchOpts {
            validation_skip_patterns: vec!["renovate/*".to_string()],
            test_generation: true,
            ..make_opts()
        };
        let (output, _report) = patch_build(BUILD_FIXTURE_NO_JOBS, &opts);
        for job in ["pack-orb", "review-orb"] {
            assert!(
                job_block(&output, job).contains(RENOVATE_FILTER),
                "{job} should be skipped on skip-pattern branches:\n{output}"
            );
        }
        for job in ["build-binary", "regenerate-orb"] {
            assert!(
                !job_block(&output, job).contains(RENOVATE_FILTER),
                "{job} must not be skipped:\n{output}"
            );
        }
        assert_eq!(output.matches(RENOVATE_FILTER).count(), 2, "{output}");
        assert!(
            !output.contains("circleci-agent step halt"),
            "pack-orb/review-orb must not carry a halt guard:\n{output}"
        );
    }

    /// The post-merge check's branch patterns don't skip anything in the
    /// validation workflow by themselves: `["*"]` checks every merge while
    /// every PR is still regenerated and recorded on its own branch.
    #[test]
    fn patch_build_post_merge_patterns_alone_skip_nothing() {
        let opts = PatchOpts {
            post_merge_branch_patterns: vec!["*".to_string()],
            post_merge_workflow: "update_prlog".to_string(),
            post_merge_ci_file: "update_prlog.yml".to_string(),
            test_generation: true,
            ..make_opts()
        };
        let (output, _report) = patch_build(BUILD_FIXTURE_NO_JOBS, &opts);
        assert!(
            !output.contains("                - /^"),
            "no skip filter expected without validation_skip_patterns:\n{output}"
        );
        assert!(!output.contains("circleci-agent step halt"), "{output}");
    }

    #[rstest]
    #[case("renovate/*", r"/^renovate\/.*$/")]
    #[case("dependabot/*", r"/^dependabot\/.*$/")]
    #[case("release-?.x", r"/^release-.\.x$/")]
    fn branch_glob_to_filter_regex_translates_wildcards(#[case] glob: &str, #[case] regex: &str) {
        assert_eq!(branch_glob_to_filter_regex(glob), regex);
    }

    #[test]
    fn patch_build_leaves_validation_regen_unguarded_when_post_merge_regen_disabled() {
        // Default (feature off, empty post_merge_branch_patterns): zero
        // behavior change from before this fix — no halt guard added.
        let (output, _report) = patch_build(BUILD_FIXTURE_NO_JOBS, &make_opts());
        assert!(
            !output.contains("circleci-agent step halt"),
            "no halt guard should be added to the validation chain when \
             [post_merge_regen] is not configured:\n{output}"
        );
    }

    // ── patch_build ───────────────────────────────────────────────────────────

    #[test]
    fn patch_build_adds_orb_tools_to_orbs_section() {
        let (output, report) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            output.contains("orb-tools: circleci/orb-tools@12.3.3"),
            "missing orb-tools entry:\n{output}"
        );
        assert!(
            report.insertions.iter().any(|s| s.contains("orb-tools")),
            "report missing orb-tools insertion"
        );
    }

    #[test]
    fn patch_build_output_is_a_fixed_point_of_resync() {
        // `init` writes patch_build(fresh); CI then gates on `update --check`,
        // which is resync_build. If the two disagree, EVERY new consumer repo's
        // first orb PR fails CI on wiring drift it cannot have introduced.
        let opts = make_opts();
        let (patched, _) = patch_build(BUILD_FIXTURE, &opts);
        let (resynced, _) = resync_build(&patched, &opts);
        assert_eq!(
            patched, resynced,
            "patch_build output must be unchanged by resync_build"
        );
    }

    #[test]
    fn unmarked_orb_entries_precede_the_managed_block() {
        // The canonical layout (what resync produces, since strip_managed leaves
        // the unmarked entries in place and the managed block is re-inserted at
        // the end of the orbs section): unmarked orb pins first, managed block
        // last. patch_build must emit the same order on a fresh config.
        let (patched, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let orb_tools_at = patched
            .find("orb-tools: circleci/orb-tools@")
            .expect("orb-tools entry missing");
        let managed_at = patched
            .find("# >>> gen-circleci-orb")
            .expect("managed marker missing");
        assert!(
            orb_tools_at < managed_at,
            "orb-tools must be declared before the managed gen-circleci-orb block:\n{patched}"
        );
    }

    #[test]
    fn patch_build_adds_build_rust_binary_orb_step() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            output.contains("gen-circleci-orb/build_rust_binary:"),
            "missing build_rust_binary orb step:\n{output}"
        );
        assert!(
            output.contains("name: build-binary"),
            "build_rust_binary step must be named build-binary:\n{output}"
        );
        assert!(
            output.contains("package: mytool"),
            "build_rust_binary step must set package param:\n{output}"
        );
    }

    #[test]
    fn patch_build_adds_generate_orb_step() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            output.contains("gen-circleci-orb/generate:"),
            "missing gen-circleci-orb/generate orb step:\n{output}"
        );
        assert!(
            output.contains("name: regenerate-orb"),
            "generate step must be named regenerate-orb:\n{output}"
        );
        assert!(
            output.contains("attach_workspace: true"),
            "generate step must set attach_workspace: true:\n{output}"
        );
    }

    #[test]
    fn workflow_build_binary_precedes_regenerate_orb() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let bb_pos = output
            .find("name: build-binary")
            .expect("no build-binary step");
        let regen_pos = output
            .find("name: regenerate-orb")
            .expect("no regenerate-orb step");
        assert!(
            bb_pos < regen_pos,
            "build-binary must appear before regenerate-orb in the workflow"
        );
    }

    #[test]
    fn patch_build_adds_workflow_steps() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            output.contains("orb-tools/pack:"),
            "missing pack step:\n{output}"
        );
        assert!(
            output.contains("orb-tools/review:"),
            "missing review step:\n{output}"
        );
        // Parameters must use snake_case (orb-tools@12 API)
        assert!(
            output.contains("source_dir: orb/src"),
            "pack/review must use source_dir (not source-dir):\n{output}"
        );
        assert!(
            !output.contains("destination-orb-path"),
            "must not use deprecated destination-orb-path:\n{output}"
        );
    }

    #[test]
    fn first_resync_on_a_trailing_blank_workflow_is_stable() {
        // #457: a validation workflow whose job list ends in a blank line
        // (e.g. the last line of the file). The first wiring must already be
        // in the form a re-sync produces, or `update --check` straight after
        // `update` fails with an empty diff.
        let fresh = concat!(
            "version: 2.1\n",
            "\n",
            "orbs:\n",
            "  toolkit: my-org/toolkit@2.9.1\n",
            "\n",
            "workflows:\n",
            "  validation:\n",
            "    jobs:\n",
            "      - common-tests\n",
            "      - lint:\n",
            "          filters:\n",
            "            branches:\n",
            "              ignore: main\n",
            "\n",
        );
        let (first, _) = resync_build_composed(fresh, &make_opts());
        let (second, _) = resync_build_composed(&first, &make_opts());
        assert_eq!(first, second, "first update was not stable under re-sync");
    }

    #[test]
    fn patch_build_is_idempotent() {
        let (first, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let (second, second_report) = patch_build(&first, &make_opts());
        assert_eq!(
            first, second,
            "second patch changed content — not idempotent"
        );
        assert!(
            second_report
                .skipped
                .iter()
                .any(|s| s.contains("orb-tools")),
            "expected orb-tools skipped on second run"
        );
        assert!(
            second_report
                .skipped
                .iter()
                .any(|s| s.contains("build-binary")),
            "expected build-binary and regenerate-orb skipped on second run"
        );
    }

    #[test]
    fn patch_build_orb_steps_are_in_workflow_not_jobs_section() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let workflows_pos = output.find("\nworkflows:").expect("no workflows: section");
        // orb job references live in the workflow, not as inline job defs
        let build_ref_pos = output
            .find("gen-circleci-orb/build_rust_binary:")
            .expect("no build_rust_binary ref");
        let regen_ref_pos = output
            .find("gen-circleci-orb/generate:")
            .expect("no generate ref");
        assert!(
            build_ref_pos > workflows_pos,
            "build_rust_binary ref must be inside the workflows section"
        );
        assert!(
            regen_ref_pos > workflows_pos,
            "generate ref must be inside the workflows section"
        );
    }

    // ── --mcp: gen-circleci-orb/build_mcp_server integration ─────────────────

    #[test]
    fn patch_build_mcp_disabled_does_not_add_build_mcp_server() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        let after_wf = output.split("  orb-release:").nth(1).unwrap_or("");
        assert!(
            !after_wf.contains("build_mcp_server:"),
            "build_mcp_server must not appear when --mcp is false:\n{output}"
        );
    }

    #[test]
    fn patch_build_mcp_uses_build_mcp_server_orb_job() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let after_wf = output
            .split("  orb-release:")
            .nth(1)
            .expect("no orb-release workflow");
        assert!(
            after_wf.contains("gen-orb-mcp/build_mcp_server:"),
            "mcp must use the gen-orb-mcp/build_mcp_server orb job (Mechanism A):\n{after_wf}"
        );
        assert!(
            !after_wf.contains("gen-circleci-orb/build_mcp_server:"),
            "must NOT use the ceded gen-circleci-orb/build_mcp_server job:\n{after_wf}"
        );
        assert!(
            after_wf.contains("name: build-mcp-server"),
            "build_mcp_server step must be named build-mcp-server:\n{after_wf}"
        );
    }

    #[test]
    fn patch_build_mcp_server_has_binary_name_and_tag_prefix() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("binary_name: mytool"),
            "build_mcp_server must pass binary_name:\n{step}"
        );
        assert!(
            step.contains("tag_prefix: mytool-v"),
            "build_mcp_server must pass tag_prefix:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_server_has_earliest_version() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("earliest_version: \"1.0.0\""),
            "build_mcp_server must pass earliest_version from opts:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_server_requires_publish_orb_steps() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("requires: [publish-orb-my-org]"),
            "build_mcp_server must require publish-orb steps:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_server_requires_all_namespaces() {
        let opts = PatchOpts {
            mcp: true,
            namespaces: vec!["ns-a".to_string(), "ns-b".to_string()],
            ..make_opts()
        };
        let (output, _) = patch_build(BUILD_FIXTURE, &opts);
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("publish-orb-ns-a") && step.contains("publish-orb-ns-b"),
            "build_mcp_server must require all publish-orb steps:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_server_uses_mcp_context() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("context: [pcu-app]"),
            "build_mcp_server must use mcp_context:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_server_supports_multiple_contexts() {
        let opts = PatchOpts {
            mcp: true,
            mcp_context: vec![
                "release".to_string(),
                "bot-check".to_string(),
                "pcu-app".to_string(),
            ],
            ..make_opts()
        };
        let (output, _) = patch_build(BUILD_FIXTURE, &opts);
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("context: [release, bot-check, pcu-app]"),
            "build_mcp_server must emit all contexts:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_server_has_tag_filter() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let after_step = output
            .split("name: build-mcp-server")
            .nth(1)
            .expect("no build-mcp-server step");
        let step = after_step.split("\n      - ").next().unwrap_or(after_step);
        assert!(
            step.contains("tags:") && step.contains("/^mytool-v.*/"),
            "build_mcp_server step must have tag filter:\n{step}"
        );
    }

    #[test]
    fn patch_build_mcp_is_idempotent() {
        let (first, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        let (second, second_report) = patch_build(&first, &make_opts_mcp());
        assert_eq!(first, second, "second mcp patch changed content");
        assert!(
            second_report
                .skipped
                .iter()
                .any(|s| s.contains("orb-release")),
            "expected orb-release skipped on second run:\n{:?}",
            second_report.skipped
        );
    }

    #[test]
    fn patch_build_mcp_adds_gen_orb_mcp_orb_entry() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts_mcp());
        assert!(
            output.contains("gen-orb-mcp: jerus-org/gen-orb-mcp@0.1.48"),
            "gen-orb-mcp orb must be declared at the configured version \
             (Mechanism A: gen-orb-mcp owns build_mcp_server):\n{output}"
        );
    }

    #[test]
    fn patch_build_no_gen_orb_mcp_orb_entry_when_mcp_disabled() {
        let (output, _) = patch_build(BUILD_FIXTURE, &make_opts());
        assert!(
            !output.contains("gen-orb-mcp:"),
            "gen-orb-mcp orb must not appear when mcp is disabled:\n{output}"
        );
    }

    #[test]
    fn patch_build_step2_skips_when_orb_references_present() {
        // A config that already uses gen-circleci-orb orb references (not inline jobs)
        // must not get duplicate inline job definitions added by step2.
        let (first, _) = patch_build(BUILD_FIXTURE_ORB_REFS, &make_opts());
        let (second, second_report) = patch_build(&first, &make_opts());
        assert_eq!(
            first, second,
            "second patch changed content on orb-ref config"
        );
        assert!(
            second_report
                .skipped
                .iter()
                .any(|s| s.contains("build-binary")),
            "step2 must be skipped when orb references are already present:\n{:?}",
            second_report.skipped
        );
        // Must not contain two build-binary job definitions
        let count = first.matches("build-binary:").count();
        assert!(
            count <= 2,
            "must not have duplicate build-binary entries (found {count}):\n{first}"
        );
    }

    const BUILD_FIXTURE_ORB_REFS: &str = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@6.0.0
  orb-tools: circleci/orb-tools@12.4.0
  gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1

workflows:
  validation:
    jobs:
      - toolkit/common_tests

      - gen-circleci-orb/build_rust_binary:
          name: build-binary
          package: mytool
          requires:
            - toolkit/common_tests
      - gen-circleci-orb/generate:
          name: regenerate-orb
          binary: mytool
          orb_namespace: my-org
          requires:
            - build-binary
      - orb-tools/pack:
          name: pack-orb
          source_dir: orb/src
          requires: [regenerate-orb]
      - orb-tools/review:
          name: review-orb
          source_dir: orb/src
          requires: [pack-orb]
";

    /// The property being preserved across #305's refactor: the summary
    /// `apply_patches` returns must not depend on whether anything was
    /// written, the same invariant `write_tree` holds for its report.
    #[test]
    fn apply_patches_reports_but_does_not_write_under_preview() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.yml"), BUILD_FIXTURE).unwrap();

        let summary = apply_patches(dir.path(), &make_opts(), WriteMode::Preview).unwrap();

        assert!(
            summary.iter().any(|s| s.contains("gen-circleci-orb orb")),
            "preview must still report the insertion: {summary:?}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("config.yml")).unwrap(),
            BUILD_FIXTURE,
            "preview must not write the file"
        );
    }

    #[test]
    fn apply_patches_writes_under_commit() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.yml"), BUILD_FIXTURE).unwrap();

        apply_patches(dir.path(), &make_opts(), WriteMode::Commit).unwrap();

        let written = std::fs::read_to_string(dir.path().join("config.yml")).unwrap();
        assert_ne!(
            written, BUILD_FIXTURE,
            "commit must write the patched content"
        );
        assert!(written.contains("gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1"));
    }

    #[test]
    fn apply_patches_errs_when_config_file_is_unreadable() {
        // The `?` on `std::fs::read_to_string` (apply_patches' only fallible
        // step besides the write itself) had no test exercising its Err path
        // — every existing test only reaches the Ok path via `.unwrap()`.
        // A directory in place of the file reliably fails `read_to_string`
        // (not a permissions test, so it's portable) while still passing
        // `path.exists()`, so apply_patches doesn't just skip it as absent.
        let dir = TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join("config.yml")).unwrap();

        let result = apply_patches(dir.path(), &make_opts(), WriteMode::Preview);

        assert!(
            result.is_err(),
            "a config.yml that can't be read as a file must propagate an error, got {result:?}"
        );
    }

    #[test]
    fn apply_patches_creates_a_missing_post_merge_regen_file() {
        // gen-circleci-orb#328 review finding: most consumers won't already
        // have a dedicated post-merge file — apply_patches must create it,
        // not silently skip it like an optional file that isn't relevant.
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.yml"), BUILD_FIXTURE).unwrap();
        let opts = PatchOpts {
            record_contexts: vec!["release".to_string()],
            post_merge_branch_patterns: vec!["renovate/*".to_string()],
            post_merge_workflow: "update_prlog".to_string(),
            post_merge_ci_file: "update_prlog.yml".to_string(),
            ..make_opts()
        };

        let summary = apply_patches(dir.path(), &opts, WriteMode::Commit).unwrap();

        assert!(
            summary
                .iter()
                .any(|s| s.contains("update_prlog.yml") && s.contains("post-merge check")),
            "summary must report the new file: {summary:?}"
        );
        let written = std::fs::read_to_string(dir.path().join("update_prlog.yml")).unwrap();
        assert!(written.starts_with("version: 2.1"));
        assert!(written.contains("name: post-merge-build-binary"));
    }

    // ── patch_post_merge_regen (gen-circleci-orb#328) ───────────────────────

    const UPDATE_PRLOG_FIXTURE: &str = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/update_prlog:
          context: [pcu-app]
";

    fn opts_with_post_merge_regen() -> PatchOpts {
        PatchOpts {
            record_contexts: vec!["release".to_string()],
            post_merge_branch_patterns: vec!["renovate/*".to_string()],
            post_merge_workflow: "update_prlog".to_string(),
            post_merge_ci_file: "update_prlog.yml".to_string(),
            ..make_opts()
        }
    }

    /// With a match-all pattern every merge qualifies, so the chain carries no
    /// guard (a `case` whose halting arm could never run); pack and review
    /// still attach the workspace the check persisted.
    #[test]
    fn patch_post_merge_regen_omits_the_guard_when_every_branch_qualifies() {
        let opts = PatchOpts {
            post_merge_branch_patterns: vec!["*".to_string()],
            ..opts_with_post_merge_regen()
        };
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(!output.contains("Check qualifying branch"), "{output}");
        assert!(!output.contains("circleci-agent step halt"), "{output}");
        assert_eq!(output.matches("          pre-steps:\n            - attach_workspace:\n                at: .\n").count(), 2, "{output}");
        assert_eq!(output.matches("pre-steps:").count(), 2, "{output}");
        assert_eq!(resync_post_merge_regen(&output, &opts).0, output);
    }

    /// A dedicated post-merge file only owns the post-merge chain: a consumer
    /// job there that shares a name with a validation job stays.
    #[test]
    fn resync_post_merge_regen_keeps_a_consumer_job_named_like_a_validation_job() {
        let fixture = format!(
            "{UPDATE_PRLOG_FIXTURE}      - toolkit/label:\n          name: review-orb\n          context: [pcu-app]\n"
        );
        let opts = opts_with_post_merge_regen();
        let (output, _) = resync_post_merge_regen(&fixture, &opts);
        assert!(
            output.contains("          name: review-orb\n          context: [pcu-app]\n"),
            "the consumer's review-orb job must survive the re-sync:\n{output}"
        );
        assert!(output.contains("name: post-merge-review-orb"), "{output}");
        assert_eq!(resync_post_merge_regen(&output, &opts).0, output);
    }

    #[test]
    fn patch_post_merge_regen_noops_when_branch_patterns_empty() {
        let opts = make_opts(); // post_merge_branch_patterns defaults empty
        let (output, report) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert_eq!(
            output, UPDATE_PRLOG_FIXTURE,
            "feature off must change nothing"
        );
        assert!(report.insertions.is_empty());
        assert!(report.skipped.is_empty());
    }

    #[test]
    fn patch_post_merge_regen_inserts_check_only_chain_into_named_workflow() {
        let opts = opts_with_post_merge_regen();
        let (output, report) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(!report.insertions.is_empty());
        for job in [
            "post-merge-build-binary",
            "post-merge-check-orb",
            "post-merge-pack-orb",
            "post-merge-review-orb",
        ] {
            assert!(
                output.contains(&format!("name: {job}")),
                "must insert {job}:\n{output}"
            );
        }
        assert!(
            output.contains("target_branch: main"),
            "the check must run against main:\n{output}"
        );
        assert!(
            output.contains("          check: true"),
            "the generate job must run in check mode:\n{output}"
        );
        // The pre-existing job in the workflow must be preserved untouched.
        assert!(output.contains("toolkit/update_prlog:"));
    }

    /// CI never commits to main (gen-circleci-orb#462, D1): nothing in the
    /// post-merge chain records, loads a write key or attaches the signing
    /// context, even with `[record]` fully configured.
    #[test]
    fn patch_post_merge_regen_chain_never_records_or_pushes() {
        let opts = PatchOpts {
            record_push_ssh_fingerprint: "SHA256:abc".to_string(),
            ..opts_with_post_merge_regen()
        };
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        for forbidden in [
            "allow_main_record",
            "ssh_fingerprint",
            "context: [release]",
            "post-merge-regenerate-orb",
            "no_record",
        ] {
            assert!(
                !output.contains(forbidden),
                "post-merge chain must not contain `{forbidden}`:\n{output}"
            );
        }
    }

    #[test]
    fn patch_post_merge_regen_runs_the_chain_last_after_pre_existing_jobs() {
        // Code-review finding: a pre-existing job in the target workflow
        // (UPDATE_PRLOG_FIXTURE's toolkit/update_prlog) may push to `main`
        // in the same pipeline run as post-merge-regenerate-orb (the only
        // job in the relocated chain that pushes). The fix runs our own
        // chain last — post-merge-build-binary requires every job already
        // there — never by editing a customer-owned job block ourselves.
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(
            output.contains("name: post-merge-build-binary\n          package: mytool\n          requires: [toolkit/update_prlog]"),
            "our first job must require the pre-existing one:\n{output}"
        );
        // The pre-existing job's own block must be completely untouched —
        // editing a customer-owned job is out of scope, even inside a file
        // we otherwise manage.
        assert!(
            output.contains("- toolkit/update_prlog:\n          context: [pcu-app]\n      #"),
            "pre-existing job block must be byte-for-byte unchanged:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_uses_explicit_name_override_when_present() {
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/update_prlog:
          name: update-prlog-on-main
          context: [pcu-app]
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [update-prlog-on-main]"),
            "must require the job's overridden name, not its bare reference:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_ignores_a_nested_name_key_inside_matrix_parameters() {
        // Code-review finding: a matrix job's `parameters: { name: [a, b] }`
        // is a parameter value, not the job's own name override — matching
        // any `name: ` line anywhere in the block (regardless of nesting)
        // mistakes it for one and requires a broken `[[a, b]]`.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/some_job:
          matrix:
            parameters:
              name: [a, b]
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [toolkit/some_job]"),
            "must fall back to the bare job reference, not the nested matrix param:\n{output}"
        );
        assert!(
            !output.contains("requires: [[a, b]]"),
            "must never emit the matrix parameter's own list as the required name:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_falls_back_to_bare_ref_for_inline_flow_name_override() {
        // A name: override embedded in an inline flow-mapping entry is a
        // deliberately accepted gap: two rounds of code review found further
        // ways plain string matching could misparse arbitrary flow-mapping
        // content (a nested matrix name:, a comma inside a quoted value).
        // Falling back to the bare job reference here means a worst case of
        // a loud, self-explanatory CircleCI "job not found" error — not
        // silent corruption.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/update_prlog: {name: my-name, context: [pcu-app]}
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [toolkit/update_prlog]"),
            "must fall back to the bare job reference, not attempt to parse the \
             inline flow-mapping's name: override:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_strips_a_trailing_comment_from_a_job_name() {
        // Code-review finding: a job entry with a trailing inline comment
        // (`- lint  # nightly only`) had the comment spliced verbatim into
        // the name — an unquoted `#` mid `requires: [...]` starts a YAML
        // comment there, swallowing the closing bracket.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - lint  # nightly only
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [lint]"),
            "the comment must be stripped from the required name:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_strips_a_trailing_comment_from_an_explicit_name() {
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/update_prlog:
          name: update-prlog-on-main  # primary push job
          context: [pcu-app]
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [update-prlog-on-main]"),
            "the comment must be stripped from the explicit name override:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_requires_every_pre_existing_job_in_order() {
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - lint
      - toolkit/update_prlog:
          context: [pcu-app]
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [lint, toolkit/update_prlog]"),
            "must require every pre-existing job, in document order:\n{output}"
        );
        // Neither pre-existing entry is touched.
        assert!(output.contains("      - lint\n"));
        assert!(output.contains("      - toolkit/update_prlog:\n          context: [pcu-app]\n"));
    }

    #[test]
    fn patch_post_merge_regen_explicit_requires_ignores_trailing_job() {
        // PR review finding (gen-circleci-orb#328 follow-up): a consumer may
        // place a job AFTER the relocated chain that itself `requires:` the
        // chain's own last job (e.g. a Renovate-PR-rebase-label step gated
        // on the chain's own push to main having already landed). The
        // auto-detect default (pre_existing_job_names) blindly requires
        // EVERY job in the workflow, including that trailing one — creating
        // a circular requires: the trailing job requires the chain's last
        // job, while the chain's first job would require the trailing job.
        // post_merge_requires, when set, must be used verbatim instead of
        // auto-detecting, ignoring the trailing job entirely.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/update_prlog:
          name: update-prlog-on-main
          context: [pcu-app]
      - toolkit/label:
          name: label-oldest-renovate-pr
          requires: [post-merge-check-orb]
";
        let opts = PatchOpts {
            post_merge_requires: vec!["update-prlog-on-main".to_string()],
            ..opts_with_post_merge_regen()
        };
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [update-prlog-on-main]"),
            "post-merge-build-binary must require only the explicit list, \
             not the trailing label-oldest-renovate-pr job:\n{output}"
        );
        assert!(
            !output.contains("requires: [update-prlog-on-main, label-oldest-renovate-pr]"),
            "must not fold the trailing job into requires: (that would be \
             circular — it itself requires post-merge-check-orb):\n{output}"
        );
        // The trailing job is preserved untouched.
        assert!(output.contains("requires: [post-merge-check-orb]"));
        // PR #405 review finding: the managed block must land right after
        // the job(s) named in post_merge_requires, not unconditionally at
        // the absolute end of the job list — otherwise a hand-added
        // trailing job (like label-oldest-renovate-pr here) always ends up
        // sandwiched between its own named requires job and the block,
        // regardless of where the consumer actually wants it relative to
        // the chain.
        let block_pos = output
            .find("name: post-merge-build-binary")
            .expect("block must be inserted");
        let trailing_pos = output
            .find("name: label-oldest-renovate-pr")
            .expect("trailing job must be preserved");
        assert!(
            block_pos < trailing_pos,
            "block must be inserted BEFORE the trailing job in the file \
             (i.e. right after update-prlog-on-main), not after it:\n{output}"
        );
    }

    #[test]
    fn resync_post_merge_regen_explicit_requires_inserts_before_trailing_job() {
        // As above, but on the RESYNC path (block already exists, then a
        // trailing job is added, then resynced again) — the fresh-insert
        // and resync paths must agree on position, not just on `requires:`
        // content (resync_post_merge_regen_explicit_requires_survives_a_trailing_job_added_after
        // covers content only).
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - toolkit/update_prlog:
          name: update-prlog-on-main
          context: [pcu-app]
";
        let opts = PatchOpts {
            post_merge_requires: vec!["update-prlog-on-main".to_string()],
            ..opts_with_post_merge_regen()
        };
        let (first, _) = resync_post_merge_regen(content, &opts);
        let with_trailing_job = format!(
            "{first}      - toolkit/label:\n          name: label-oldest-renovate-pr\n          requires: [post-merge-check-orb]\n"
        );
        let (resynced, _) = resync_post_merge_regen(&with_trailing_job, &opts);
        let block_pos = resynced
            .find("name: post-merge-build-binary")
            .expect("block must be inserted");
        let trailing_pos = resynced
            .find("name: label-oldest-renovate-pr")
            .expect("trailing job must be preserved");
        assert!(
            block_pos < trailing_pos,
            "resync must keep inserting the block BEFORE the trailing job:\n{resynced}"
        );
    }

    #[test]
    fn patch_post_merge_regen_names_flow_mapping_job_correctly() {
        // `- deploy: {filters: {...}}` — an inline flow-mapping job entry —
        // must be named `deploy`, not misparsed as anything else, and must
        // never itself be rewritten.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  update_prlog:
    jobs:
      - deploy: {filters: {branches: {only: main}}}
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        assert!(
            output.contains("requires: [deploy]"),
            "must extract 'deploy' as the job name from the flow-mapping entry:\n{output}"
        );
        assert!(
            output.contains("      - deploy: {filters: {branches: {only: main}}}\n"),
            "the flow-mapping entry itself must be byte-for-byte unchanged:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_adds_no_requires_when_workflow_was_just_created() {
        // A brand-new workflow has no pre-existing jobs to wait on.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0

workflows:
  other_workflow:
    jobs:
      - some-job
";
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(content, &opts);
        let build_binary = &output[output.find("name: post-merge-build-binary").unwrap()..];
        let next_job = &build_binary[..build_binary.find("pre-steps:").unwrap()];
        assert!(
            !next_job.contains("requires:"),
            "no pre-existing job in the newly created workflow means no requires: \
             to add:\n{next_job}"
        );
    }

    #[test]
    fn patch_post_merge_regen_leaves_relocated_jobs_own_internal_requires_untouched() {
        // The wiring only touches post-merge-build-binary's own requires: —
        // never rewrites the chain's other internal requires: (e.g.
        // post-merge-check-orb requiring post-merge-build-binary).
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert_eq!(
            output
                .matches("requires: [post-merge-build-binary]")
                .count(),
            1,
            "the chain's own internal requires: must be unaffected:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_pins_gen_circleci_orb_orb_when_absent() {
        // The relocated jobs (gen-circleci-orb/build_rust_binary,
        // gen-circleci-orb/generate) resolve only if the target file itself
        // declares the orb — UPDATE_PRLOG_FIXTURE does not.
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(
            output.contains(&format!(
                "gen-circleci-orb: jerus-org/gen-circleci-orb@{}",
                opts.gen_circleci_orb_version
            )),
            "target file must declare the gen-circleci-orb orb pin:\n{output}"
        );
    }

    /// Pack and review run in every post-merge check — it is the one place a
    /// merge's orb is packed and reviewed — so orb-tools is always declared,
    /// whatever `test_generation` says.
    #[rstest]
    #[case::test_generation_true(true)]
    #[case::test_generation_false(false)]
    fn patch_post_merge_regen_always_declares_orb_tools(#[case] test_generation: bool) {
        let opts = PatchOpts {
            test_generation,
            ..opts_with_post_merge_regen()
        };
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(
            output.contains(&format!(
                "orb-tools: circleci/orb-tools@{}",
                opts.orb_tools_version
            )),
            "post-merge-pack-orb/review-orb need orb-tools declared:\n{output}"
        );
    }

    #[test]
    fn patch_post_merge_regen_creates_workflow_when_absent_from_existing_file() {
        // gen-circleci-orb#328 review finding: a typo'd or not-yet-created
        // workflow name must not silently no-op — most consumers won't
        // already have a post-merge workflow, so creating it is expected.
        let content = "\
version: 2.1

orbs:
  toolkit: jerus-org/circleci-toolkit@7.4.0
  gen-circleci-orb: jerus-org/gen-circleci-orb@0.0.1

workflows:
  other_workflow:
    jobs:
      - some-job
";
        let opts = opts_with_post_merge_regen();
        let (output, report) = patch_post_merge_regen(content, &opts);
        assert!(!report.insertions.is_empty());
        assert!(
            output.contains("  update_prlog:") && output.contains("    jobs:"),
            "must create the named workflow:\n{output}"
        );
        assert!(
            output.contains("name: post-merge-build-binary"),
            "must insert the relocated chain into the newly created workflow:\n{output}"
        );
        // The pre-existing, unrelated workflow must survive untouched.
        assert!(output.contains("  other_workflow:") && output.contains("- some-job"));
    }

    #[test]
    fn patch_post_merge_regen_creates_file_from_scratch() {
        // A brand-new dedicated post_merge_ci_file (nothing on disk yet) must
        // get a minimal, valid CircleCI config: version, the orb pin(s), and
        // the named workflow with the relocated chain.
        let opts = opts_with_post_merge_regen();
        let (output, report) = patch_post_merge_regen("", &opts);
        assert!(!report.insertions.is_empty());
        assert!(output.starts_with("version: 2.1"), "output:\n{output}");
        assert!(output.contains(&format!(
            "gen-circleci-orb: jerus-org/gen-circleci-orb@{}",
            opts.gen_circleci_orb_version
        )));
        assert!(output.contains("  update_prlog:") && output.contains("    jobs:"));
        assert!(output.contains("name: post-merge-build-binary"));
        assert!(output.ends_with('\n'));
    }

    #[test]
    fn a_freshly_created_post_merge_file_is_already_in_its_resynced_form() {
        // #457: the first `update` created the file with a blank line after the
        // managed orbs block; the next `update` (a strip and re-patch) moved it
        // before the block, so `update --check` failed right after the first
        // `update`, with an empty change summary. Creating the file must leave
        // it exactly as a resync would.
        let opts = opts_with_post_merge_regen();
        let (first, _) = patch_post_merge_regen("", &opts);
        let (resynced, _) = resync_post_merge_regen(&first, &opts);
        assert_eq!(
            first, resynced,
            "first run:\n{first}\nresynced:\n{resynced}"
        );
        let (again, _) = resync_post_merge_regen(&resynced, &opts);
        assert_eq!(resynced, again, "a further resync must change nothing");
    }

    /// Every kind of starting file must come out of the first patch in the form
    /// a resync keeps (#457).
    #[test]
    fn patching_any_post_merge_file_leaves_it_in_its_resynced_form() {
        let opts = opts_with_post_merge_regen();
        let starts = [
            ("empty", ""),
            ("version only", "version: 2.1\n"),
            (
                "workflows but no orbs",
                "version: 2.1\n\nworkflows:\n  update_prlog:\n    jobs:\n      - some-job\n",
            ),
            (
                "orbs but no workflows",
                "version: 2.1\n\norbs:\n  toolkit: jerus-org/circleci-toolkit@8.0.3\n",
            ),
            (
                "orbs and workflows, no blank line between",
                "version: 2.1\norbs:\n  toolkit: jerus-org/circleci-toolkit@8.0.3\nworkflows:\n  update_prlog:\n    jobs:\n      - some-job\n",
            ),
            (
                "orbs and workflows, blank line between",
                "version: 2.1\n\norbs:\n  toolkit: jerus-org/circleci-toolkit@8.0.3\n\nworkflows:\n  update_prlog:\n    jobs:\n      - some-job\n",
            ),
            (
                "orbs, other workflow only",
                "version: 2.1\n\norbs:\n  toolkit: jerus-org/circleci-toolkit@8.0.3\n\nworkflows:\n  other:\n    jobs:\n      - x\n",
            ),
        ];
        for (name, start) in starts {
            let (first, _) = patch_post_merge_regen(start, &opts);
            let (resynced, _) = resync_post_merge_regen(&first, &opts);
            assert_eq!(
                first, resynced,
                "{name}:\nfirst:\n{first}\nresynced:\n{resynced}"
            );
        }
    }

    fn spacing_lines(text: &str) -> Vec<String> {
        text.lines().map(ToString::to_string).collect()
    }

    #[test]
    fn settle_orbs_block_spacing_moves_the_blank_line_before_the_block() {
        let mut lines = spacing_lines(
            "orbs:\n  a: x/a@1\n  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')\n  gen-circleci-orb: x/g@1\n  # <<< gen-circleci-orb\n\nworkflows:\n",
        );
        settle_orbs_block_spacing(&mut lines);
        assert_eq!(
            lines.join("\n"),
            "orbs:\n  a: x/a@1\n\n  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')\n  gen-circleci-orb: x/g@1\n  # <<< gen-circleci-orb\nworkflows:"
        );
    }

    #[test]
    fn settle_orbs_block_spacing_leaves_other_layouts_alone() {
        let block = "  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')\n  gen-circleci-orb: x/g@1\n  # <<< gen-circleci-orb";
        for (name, text) in [
            // Already in the resynced form.
            (
                "blank already before",
                format!("orbs:\n  a: x/a@1\n\n{block}\nworkflows:"),
            ),
            // More pins follow the block: nothing separates sections here.
            (
                "pins after",
                format!("orbs:\n{block}\n  b: x/b@1\n\nworkflows:"),
            ),
            // No blank line anywhere.
            (
                "no blank",
                format!("orbs:\n  a: x/a@1\n{block}\nworkflows:"),
            ),
            // No managed block at all.
            ("no block", "orbs:\n  a: x/a@1\n\nworkflows:".to_string()),
        ] {
            let mut lines = spacing_lines(&text);
            settle_orbs_block_spacing(&mut lines);
            assert_eq!(lines.join("\n"), text, "{name}");
        }
    }

    #[test]
    fn patch_post_merge_regen_guards_every_relocated_job_on_qualifying_branch() {
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        let guard_count = output.matches("circleci-agent step halt").count();
        assert_eq!(
            guard_count, 4,
            "every post-merge job (build-binary, check-orb, pack-orb, \
             review-orb) must carry its own \
             qualifying-branch guard, not just the first:\n{output}"
        );
        assert!(output.contains("case \"$CIRCLE_BRANCH\" in"));
        assert!(output.contains("renovate/*)"));
    }

    #[rstest]
    #[case::test_generation_false(false)]
    #[case::test_generation_true(true)]
    fn patch_post_merge_regen_always_packs_and_reviews(#[case] test_generation: bool) {
        let opts = PatchOpts {
            test_generation,
            ..opts_with_post_merge_regen()
        };
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(output.contains("name: post-merge-pack-orb"), "{output}");
        assert!(output.contains("name: post-merge-review-orb"), "{output}");
    }

    /// A config wired by an earlier release carries the recording chain
    /// (`post-merge-regenerate-orb` with `allow_main_record`); `update`
    /// replaces it with the check-only chain.
    #[test]
    fn resync_post_merge_regen_replaces_the_old_recording_chain() {
        let old = format!(
            "{UPDATE_PRLOG_FIXTURE}      # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
      - gen-circleci-orb/build_rust_binary:
          name: post-merge-build-binary
          package: mytool
          requires: [toolkit/update_prlog]
      - gen-circleci-orb/generate:
          name: post-merge-regenerate-orb
          binary: mytool
          target_branch: main
          allow_main_record: true
          context: [release]
          requires: [post-merge-build-binary]
      # <<< gen-circleci-orb
"
        );
        let opts = opts_with_post_merge_regen();
        let (resynced, _) = resync_post_merge_regen(&old, &opts);
        assert!(
            !resynced.contains("post-merge-regenerate-orb"),
            "{resynced}"
        );
        assert!(!resynced.contains("allow_main_record"), "{resynced}");
        assert!(
            resynced.contains("name: post-merge-check-orb"),
            "{resynced}"
        );
        let (fresh, _) = resync_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert_eq!(
            resynced
                .lines()
                .filter(|l| !l.contains("orbs") && !l.contains("@"))
                .collect::<Vec<_>>(),
            fresh
                .lines()
                .filter(|l| !l.contains("orbs") && !l.contains("@"))
                .collect::<Vec<_>>(),
            "the resynced workflow must match a fresh insertion"
        );
    }

    #[test]
    fn patch_post_merge_regen_is_idempotent() {
        let opts = opts_with_post_merge_regen();
        let (once, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        let (twice, report) = patch_post_merge_regen(&once, &opts);
        assert_eq!(once, twice, "a second patch must be a no-op");
        assert!(!report.skipped.is_empty());
    }

    #[test]
    fn resync_post_merge_regen_is_idempotent_via_strip_and_repatch() {
        // The real `update --check` path: strip whatever managed content is
        // already there, then re-patch fresh. Two resyncs of the same source
        // must converge byte-for-byte (the same discipline `resync_build`
        // already gives config.yml), and the pre-existing job must survive.
        let opts = opts_with_post_merge_regen();
        let (once, _) = resync_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        let (twice, _) = resync_post_merge_regen(&once, &opts);
        assert_eq!(once, twice, "a second resync must be a no-op");
        assert!(once.contains("toolkit/update_prlog:"));
    }

    #[test]
    fn resync_post_merge_regen_explicit_requires_survives_a_trailing_job_added_after() {
        // The fresh-insert and resync paths must agree: explicit
        // post_merge_requires must ignore a trailing job on a RESYNC too,
        // not just on the first-ever insertion covered by
        // patch_post_merge_regen_explicit_requires_ignores_trailing_job.
        let opts = PatchOpts {
            post_merge_requires: vec!["update-prlog-on-main".to_string()],
            ..opts_with_post_merge_regen()
        };
        let (first, _) = resync_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(first.contains("requires: [update-prlog-on-main]"));

        // Simulate a consumer hand-adding a trailing job after the block,
        // then resyncing again (e.g. via `gen-circleci-orb update`).
        let with_trailing_job = format!(
            "{first}      - toolkit/label:\n          name: label-oldest-renovate-pr\n          requires: [post-merge-check-orb]\n"
        );
        let (resynced, _) = resync_post_merge_regen(&with_trailing_job, &opts);
        assert!(
            resynced.contains("requires: [update-prlog-on-main]"),
            "resync must keep ignoring the trailing job:\n{resynced}"
        );
        assert!(
            !resynced.contains("requires: [update-prlog-on-main, label-oldest-renovate-pr]"),
            "resync must not fold the trailing job into requires: either:\n{resynced}"
        );
        assert!(
            resynced.contains("label-oldest-renovate-pr"),
            "the trailing job itself must be preserved:\n{resynced}"
        );
    }

    #[test]
    fn resync_post_merge_regen_never_removes_an_already_inserted_orb_tools_pin() {
        // Same review question, for the orb-tools pin specifically: unlike
        // the managed block above, the pin sits OUTSIDE the markers (by the
        // same deliberate design as patch_build's own orb-tools handling —
        // it's a shared orb pin other content in the file could depend on),
        // so strip_managed never removes it. A test_generation flip to false
        // after the pin was already inserted leaves it in place rather than
        // retroactively stripping it.
        let on = PatchOpts {
            test_generation: true,
            ..opts_with_post_merge_regen()
        };
        let off = PatchOpts {
            test_generation: false,
            ..opts_with_post_merge_regen()
        };

        let (with_pin, _) = resync_post_merge_regen(UPDATE_PRLOG_FIXTURE, &on);
        assert!(with_pin.contains("orb-tools:"));

        let (flipped_off, _) = resync_post_merge_regen(&with_pin, &off);
        assert!(
            flipped_off.contains("orb-tools:"),
            "an already-inserted orb-tools pin must survive a later flip to \
             test_generation = false, not be retroactively stripped:\n{flipped_off}"
        );
    }

    #[test]
    fn patch_post_merge_regen_does_not_filter_branches() {
        // Branch filters are blocked entirely on "pr merged" pipelines
        // (CIRCLE_BRANCH is the PR's HEAD branch, not main) — the relocated
        // jobs must rely solely on the qualifying-branch guard, never a
        // `filters: branches:` block.
        let opts = opts_with_post_merge_regen();
        let (output, _) = patch_post_merge_regen(UPDATE_PRLOG_FIXTURE, &opts);
        assert!(
            !output.contains("filters:"),
            "relocated jobs must not use branch filters:\n{output}"
        );
    }
}

/// Characterisation tests for [`strip_managed`], written before the refactor in
/// #255 so the behaviour they pin is the behaviour that survives it.
///
/// The contract under test is the one the doc comment states: removal is
/// authorised by **content**, never by marker position. A damaged, partial or
/// missing marker must never cause adjacent consumer content to be consumed —
/// this runs against a config the tool does not own, on a command the operator
/// expected to be a no-op.
#[cfg(test)]
mod strip_managed_tests {
    use super::*;

    fn strip(content: &str) -> String {
        strip_managed(content).0
    }

    fn warnings(content: &str) -> Vec<String> {
        strip_managed(content).1
    }

    #[test]
    fn a_config_with_nothing_managed_is_returned_unchanged() {
        let content = "\
version: 2.1

orbs:
  toolkit: my-org/toolkit@2.9.1

workflows:
  validation:
    jobs:
      - my-own-job:
          name: mine
";
        assert_eq!(strip(content), content);
        assert!(warnings(content).is_empty());
    }

    #[test]
    fn the_managed_orbs_entry_is_removed_and_the_unmanaged_pins_kept() {
        let content = "\
orbs:
  toolkit: my-org/toolkit@2.9.1
  gen-circleci-orb: my-org/gen-circleci-orb@0.1.4
  orb-tools: circleci/orb-tools@12.3.3
";
        let stripped = strip(content);
        assert!(!stripped.contains("gen-circleci-orb:"));
        assert!(stripped.contains("toolkit: my-org/toolkit@2.9.1"));
        assert!(stripped.contains("orb-tools: circleci/orb-tools@12.3.3"));
    }

    /// Markers are advisory. Removing them must not remove what they wrapped
    /// unless that content is ours by name.
    #[test]
    fn marker_comments_are_dropped_but_the_content_they_wrap_is_judged_on_its_own() {
        let content = format!(
            "\
workflows:
  validation:
    jobs:
      {MANAGED_BEGIN}
      - my-own-job:
          name: mine
      {MANAGED_END}
"
        );
        let stripped = strip(&content);
        assert!(!stripped.contains(">>> gen-circleci-orb"));
        assert!(!stripped.contains("<<< gen-circleci-orb"));
        assert!(
            stripped.contains("name: mine"),
            "content inside a marker region is not ours to delete:\n{stripped}"
        );
    }

    /// …and it is surfaced, so an operator can see custom content is sitting
    /// where the generator will rewrite around it.
    #[test]
    fn unrecognised_content_inside_a_marker_region_is_reported() {
        let content = format!(
            "\
workflows:
  validation:
    jobs:
      {MANAGED_BEGIN}
      - my-own-job:
          name: mine
      {MANAGED_END}
"
        );
        let found = warnings(&content);
        assert!(
            found.iter().any(|w| w.contains("my-own-job")),
            "expected a warning naming the kept content, got: {found:?}"
        );
    }

    /// A truncated or hand-edited config leaves a `>>>` with no `<<<`. The
    /// region then runs to end of file — which must still not delete anything.
    #[test]
    fn an_unmatched_begin_marker_deletes_nothing() {
        let content = format!(
            "\
workflows:
  validation:
    jobs:
      {MANAGED_BEGIN}
      - my-own-job:
          name: mine
      - another-job:
          name: also-mine
"
        );
        let stripped = strip(&content);
        assert!(stripped.contains("name: mine"));
        assert!(stripped.contains("name: also-mine"));
    }

    /// The mirror case: a stray `<<<` with no opener.
    #[test]
    fn an_unmatched_end_marker_deletes_nothing() {
        let content = format!(
            "\
workflows:
  validation:
    jobs:
      - my-own-job:
          name: mine
      {MANAGED_END}
      - another-job:
          name: also-mine
"
        );
        let stripped = strip(&content);
        assert!(stripped.contains("name: mine"));
        assert!(stripped.contains("name: also-mine"));
    }

    #[test]
    fn a_managed_validation_job_is_removed_with_its_continuation() {
        let content = "\
workflows:
  validation:
    jobs:
      - my-own-job:
          name: mine
      - toolkit/build:
          name: build-binary
          requires:
            - setup
      - my-other-job:
          name: also-mine
";
        let stripped = strip(content);
        assert!(!stripped.contains("build-binary"));
        assert!(
            !stripped.contains("- setup"),
            "the job's continuation lines go with it:\n{stripped}"
        );
        assert!(stripped.contains("name: mine"));
        assert!(stripped.contains("name: also-mine"));
    }

    #[test]
    fn the_orb_release_workflow_is_removed_whole() {
        let content = "\
workflows:
  validation:
    jobs:
      - my-own-job:
          name: mine
  orb-release:
    when: << pipeline.parameters.orb_release >>
    jobs:
      - build-binary-release
      - pack-orb-release
  my-own-workflow:
    jobs:
      - something
";
        let stripped = strip(content);
        assert!(!stripped.contains("orb-release:"));
        assert!(!stripped.contains("pack-orb-release"));
        assert!(stripped.contains("my-own-workflow:"));
        assert!(stripped.contains("- something"));
    }

    /// Consumer content sitting *between* two managed regions must come through
    /// intact — comments included, since those are the operator's notes to
    /// themselves — and must not be reported, because it is not inside a region.
    #[test]
    fn consumer_content_between_managed_regions_survives_with_its_comments() {
        let content = format!(
            "\
workflows:
  validation:
    jobs:
      {MANAGED_BEGIN}
      - toolkit/build:
          name: build-binary
      {MANAGED_END}
      # our own smoke test, keep this between the orb jobs
      - my-own-job:
          name: mine
      {MANAGED_BEGIN}
      - orb-tools/pack:
          name: pack-orb
      {MANAGED_END}
"
        );
        let (stripped, found) = strip_managed(&content);
        assert!(
            stripped.contains("# our own smoke test, keep this between the orb jobs"),
            "the operator's comment must survive:\n{stripped}"
        );
        assert!(stripped.contains("name: mine"));
        assert!(!stripped.contains("build-binary"), "got:\n{stripped}");
        assert!(!stripped.contains("pack-orb"), "got:\n{stripped}");
        assert!(
            found.is_empty(),
            "content outside the regions must not be reported: {found:?}"
        );
    }

    /// A comment the operator put *inside* a region is a different case: it is
    /// still preserved, but it is surfaced, because the generator rewrites
    /// around it and they should know it is there.
    #[test]
    fn a_comment_inside_a_managed_region_is_preserved_and_reported() {
        let content = format!(
            "\
workflows:
  validation:
    jobs:
      {MANAGED_BEGIN}
      # why we pinned this one
      - toolkit/build:
          name: build-binary
      {MANAGED_END}
"
        );
        let (stripped, found) = strip_managed(&content);
        assert!(
            stripped.contains("# why we pinned this one"),
            "a comment is never ours to delete:\n{stripped}"
        );
        assert!(!stripped.contains("build-binary"));
        assert!(
            found.iter().any(|w| w.contains("why we pinned this one")),
            "expected the comment to be reported, got: {found:?}"
        );
    }

    #[test]
    fn a_file_without_a_trailing_newline_stays_without_one() {
        let content = "version: 2.1\n\norbs:\n  toolkit: my-org/toolkit@2.9.1";
        let stripped = strip(content);
        assert!(!stripped.ends_with('\n'), "got: {stripped:?}");
        assert_eq!(stripped, content);
    }

    #[test]
    fn a_file_with_a_trailing_newline_keeps_exactly_one() {
        let content = "version: 2.1\n";
        assert_eq!(strip(content), "version: 2.1\n");
    }

    #[test]
    fn a_marker_at_end_of_file_without_a_trailing_newline_is_dropped_cleanly() {
        let content = format!("version: 2.1\n{MANAGED_END}");
        let stripped = strip(&content);
        assert_eq!(stripped, "version: 2.1");
    }

    // ── #273: only the gap a removal leaves is closed ──────────────────────

    /// Spacing the operator chose is theirs.
    #[test]
    fn blank_lines_the_consumer_added_are_left_alone() {
        let content = concat!(
            "version: 2.1\n",
            "\n",
            "\n",
            "orbs:\n",
            "  toolkit: my-org/toolkit@2.9.1\n",
        );
        assert_eq!(strip(content), content);
    }

    /// Only the one. The rest of the run is the consumer's spacing.
    #[test]
    fn a_removal_closes_one_blank_and_leaves_the_rest() {
        let content = format!(
            "a\n\n  {MANAGED_BEGIN}\n  gen-circleci-orb: my-org/x@1\n  {MANAGED_END}\n\n\n\nb\n"
        );
        // One blank above, three below; the removal takes one of the four.
        assert_eq!(strip(&content), "a\n\n\n\nb\n");
    }

    #[test]
    fn a_trailing_blank_line_is_left_alone() {
        let content = "version: 2.1\n\n";
        assert_eq!(strip(content), content);
    }

    /// A wrapped block, because removing a single line cannot put two blanks
    /// together — the assertion would hold with gap-closing deleted outright.
    #[test]
    fn a_removal_closes_the_blank_it_left() {
        let content = format!(
            "\
orbs:
  toolkit: my-org/toolkit@2.9.1

  {MANAGED_BEGIN}
  gen-circleci-orb: my-org/gen-circleci-orb@0.1.4
  {MANAGED_END}

workflows:
  validation:
    jobs:
      - my-own-job:
          name: mine
"
        );
        let stripped = strip(&content);
        assert!(
            !stripped.contains("\n\n\n"),
            "the two blanks the removal left adjacent must become one:\n{stripped:?}"
        );
        assert!(stripped.contains("toolkit: my-org/toolkit@2.9.1"));
        assert!(stripped.contains("name: mine"));
    }

    #[test]
    fn stripping_is_idempotent() {
        let content = "\
orbs:
  toolkit: my-org/toolkit@2.9.1
  gen-circleci-orb: my-org/gen-circleci-orb@0.1.4

workflows:
  validation:
    jobs:
      - my-own-job:
          name: mine
      - toolkit/build:
          name: build-binary
  orb-release:
    jobs:
      - pack-orb-release
";
        let once = strip(content);
        let twice = strip(&once);
        assert_eq!(once, twice, "a second strip must be a no-op");
    }
}
