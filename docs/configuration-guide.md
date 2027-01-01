# Configuration guide

`gen-circleci-orb.toml` is the single source of truth for the generated orb and its CI. `init`
writes it, and `generate` and `update` read it — so the flags you supply once at `init` are
recorded here and never re-typed. It is plain TOML, safe to commit and review.

This guide covers the file `init` writes and the simple ways to tune generation. For composing a
single complex job from several commands, see the
[Advanced Configuration Guide](advanced-configuration.md).

## The sections `init` writes

| Section | Purpose |
|---------|---------|
| `[orb]` | The orb's own source and container |
| `[ci]` | Workflow and job wiring for the release pipeline |
| `[record]` | Optional auto-record of the regenerated orb source |
| `[post_merge_check]` | Optional: check each qualifying merged PR's orb once, after merge (check-only; replaces the deprecated `[post_merge_regen]`) |

## `[orb]` — the orb's source and container

```toml
[orb]
binary = "my-tool"                 # binary to introspect (its --help drives generation)
namespaces = ["my-org"]            # CircleCI orb namespace(s)
orb_dir = "orb"                    # output subdirectory
base_image = "debian:13-slim"      # FROM for the orb's own generated Dockerfile
builder_image = "rust:1-slim-trixie"   # image for the Dockerfile's binstall builder stage
```

`base_image` / `builder_image` configure the **orb's own container** — the image your orb's
consumers run. Do not confuse them with `[ci].build_executor`, which is the CircleCI executor
the *CI build job* compiles in (below).

### `name` — the orb and image name

The orb and its executor image are named after `binary`. Set `name` to call them something else,
for example when an already published orb is now generated from a different binary.

```toml
[orb]
name = "jci-audit"         # the orb and image
binary = "jci-audit-ci"    # the binary the orb wraps
package = "jci-audit"      # the crate that provides it
```

With `name` set, it is used for:

- the published orb, `<namespace>/<name>`, including its registration;
- the image tag the release pushes, `<docker_namespace>/<name>`, and the executor's image;
- the orb alias and job references in the generated example;
- the MCP server name, when `[ci] mcp` is on.

The jobs still run `binary`, and the Dockerfile still installs `package` / `binary`. Unset, or equal
to `binary`, the output is unchanged. It uses lowercase letters and digits, separated by single `-`
or `_`. After changing it, run `generate` and then `update` so the orb and the CI wiring agree.

The executor image's namespace is currently always `jerusdp`
([#598](https://github.com/jerus-org/gen-circleci-orb/issues/598)).

### `package` — the crate that provides the binary

`binary` is what the orb runs; `package` is the crate that provides it. Set `package` only when
the two differ. Left unset, the crate is assumed to be named after `binary`.

```toml
[orb]
package = "jci-audit"      # the crate to install
binary = "jci-audit-ci"    # the binary the orb wraps
```

With `package` set, the generated Dockerfile runs `cargo install jci-audit --bin jci-audit-ci
--locked …`, so only the selected binary is built, waits for crates.io to serve `jci-audit` (the
propagation gate is keyed on the package), and copies `jci-audit-ci` into the runtime image. With
it unset, or equal to `binary`, the Dockerfile is unchanged.

This is the reverse of cargo's own convention, where the package is always named and `--bin`
selects a binary only when needed. It keeps existing configs valid; see
[#575](https://github.com/jerus-org/gen-circleci-orb/issues/575) for the possible alignment, which
would be a breaking change.

`package` is only supported with the `binstall` install method, and must be a valid crate name.

### `apt_packages` — extra OS packages in the executor

Extra apt packages installed into the generated Dockerfile's **runtime** stage, alongside the
baseline (`ca-certificates`, `git`) and sorted together. Use for OS-level runtime dependencies of
the orb's binary (e.g. a tool that shells out to `cargo` needs `libssl-dev` + `pkg-config`).

```toml
[orb]
apt_packages = ["libssl-dev", "pkg-config"]
```

Also settable per-run with the repeatable `--apt-packages` flag (CLI overrides the config value).

### `cargo_tools` — extra cargo tools in the executor

Extra cargo tools to install into the executor image, for orbs whose executor **orchestrates other
cargo commands** (e.g. a security gate that runs `cargo-audit` and `cargo-deny`). Each entry is
either a crate name, when the installed binary shares the crate's name, or `"crate:binary"` when it
doesn't (e.g. crate `rsign2` installs a binary named `rsign`). Either form takes an optional
`"@version"` suffix to pin an exact version instead of floating to whatever's latest on crates.io at
container-build time. The generated Dockerfile installs `cargo-binstall` in the builder stage (from
crates.io, not a `curl | bash` installer), `cargo binstall`s the crate half of each entry (as
`crate@version` when pinned), and copies the binary half onto `PATH` in the runtime — so the runtime
needs no Rust toolchain to invoke them.

```toml
[orb]
cargo_tools = ["cargo-audit", "cargo-deny@0.14.0", "rsign2:rsign@2.1.0"]
```

Also settable with the repeatable `--cargo-tool` flag (CLI overrides the config value). Supported
with the **binstall** install method only — it relies on the Dockerfile's Rust builder stage; using
it with `apt`/`local` is an error. Rejected at generate time: a malformed `crate:binary` entry
(empty half, more than one colon, or whitespace in either half), a malformed `@version` suffix (empty,
more than one `@`, or not starting with a digit — this is an exact pin, not a comparator range like
`<=1.3.3`), and a binary name that collides with another entry's, with the orb's own binary, or with
`circleci` (reserved — the CLI-installer stage always writes there when enabled) — two tools landing
at the same runtime path would silently drop one of them.

### `rustup_components` — rustup components baked into the executor

Rustup components to pre-install in the executor image. Use it when the wrapped tool would otherwise
download a component on every job run — e.g. `cargo-llvm-cov` fetching `llvm-tools-preview` the
first time it runs under `CI`. The generated Dockerfile adds them with `rustup component add` in the
runtime stage, as root and before `USER`, so they land in the image's `RUSTUP_HOME` and stay readable
to the `circleci` user.

```toml
[orb]
rustup_components = ["llvm-tools-preview"]
```

Config only (no CLI flag). Supported with the **binstall** and **local** install methods; using it
with `apt` is an error. The runtime `base_image` must provide `rustup` (the official `rust:` images
do): leaving `base_image` at the generator's default `debian:13-slim`, which has none, is rejected at
generate time, and any other image without `rustup` fails the container build. The component is installed for that image's default toolchain
only: a consumer whose `rust-toolchain.toml` selects another toolchain still downloads the component
for it, exactly as before. Entries are validated (letters, digits, `-`, `_`, `.`, and the first character must be a letter or
digit so an entry can never read as a `rustup` option), then sorted and de-duplicated so
regeneration is stable. The Dockerfile lists one component per line, like `cargo_tools`.

### `crate_wait_attempts` / `crate_wait_seconds` / `crate_wait_max_seconds` — the crates.io propagation gate

```toml
[orb]
crate_wait_attempts = 16      # default: 16 tries
crate_wait_seconds = 15       # default: 15 — the first wait; each later wait doubles
crate_wait_max_seconds = 300  # default: 300 — the longest single wait
```

Unlike the other `[orb]` keys these are always written out, so a saved config states the window in
force and hands you the knobs rather than leaving you to discover them. Deleting a line does not
disable anything — it restores the default, which is then written back on the next save.

The orb's container is built from the crate that was **just** published, so the build races the
crates.io sparse index. The generated Dockerfile retries `cargo install <binary> --version
"${CRATE_VERSION}"` on a bounded loop. The bound and the loud failure are deliberate: without the
pinned version the install would silently resolve the *previous* release and ship a container whose
binary does not match its own tag.

**The waits back off.** The first wait is `crate_wait_seconds`; every later wait doubles, up to
`crate_wait_max_seconds`. With the defaults the 15 waits are 15, 30, 60, 120, 240 and then 300
seconds apiece — 57m45s in all, plus up to 20% random jitter on each wait so runs started together
do not poll in step. A normal release, where the index lags by seconds, is noticed within a wait or
two; an index outage is outlasted with 16 requests rather than the hundreds a fixed short interval
would make, so the gate does not add load to a crates.io that is already struggling. (A fixed
10-minute window, 40 tries 15 seconds apart, was exhausted by the crates.io incident of 2026-10-26,
when the index entry for a release landed about 45 minutes after it was published.)

Only an index delay is waited out. A **build** failure — `cargo install` reporting `failed to
compile` — stops the loop immediately, because it is deterministic: retrying it recompiles the whole
crate every attempt and buries the compiler error N repetitions deep.

Between attempts the loop drops cargo's *local* sparse-index cache, turning the next lookup into a
full request rather than a conditional one. Cargo revalidates per invocation anyway, and this cannot
clear staleness at the CDN edge — it is cheap insurance on the one layer the build controls, not the
mechanism that makes waiting work.

**If the gate expires** the release stalls **half-published**: the crate is on crates.io, the
container was never built, and the orb was never published. The log says so, in place of a bare
"never served":

```
crates.io index never served 0.0.13 after 16 tries (~57m)
polled: https://index.crates.io/jc/i-/jci-coverage
The crate is published, but this container was not built
and the orb was not published.
Once the index serves it, re-run the tag's workflow from the failed job.
The wait is capped at an hour in total; the waits are set by [orb] crate_wait_*.
```

The defaults already use nearly the whole hour the gate may wait, so raising `crate_wait_attempts` on
its own would be trimmed back; if the index is still behind, re-run once it has caught up. Re-running
is safe and idempotent. crates.io's "new version published" email to the publisher is sent
only after the index update is confirmed, so receiving it is a good cue to re-run.

Limits, so that a setting cannot turn the gate into a hang:

- `crate_wait_attempts` and the waits are floored at 1.
- `crate_wait_seconds` and `crate_wait_max_seconds` are capped at 450 seconds: a wait prints nothing,
  CircleCI ends a step that prints nothing for ten minutes, and the jitter can add 20%.
  `crate_wait_max_seconds` is never below `crate_wait_seconds`.
- The total of the waits is capped at one hour (about what the defaults use). If `crate_wait_attempts`
  would wait longer, `generate` warns and uses the most attempts that fit.

**Upgrading.** Configs saved by earlier releases carry `crate_wait_attempts = 40` and
`crate_wait_seconds = 15`, which were the old defaults for a fixed 15-second interval. With backoff
that is over the one-hour cap, so `generate` warns and trims it to 16 attempts — exactly the new
default. Set `crate_wait_attempts = 16` to silence the warning.

### `git_push_subcommands` — subcommands that push to git

Some tools have a subcommand that pushes to git (committing generated artifacts back, say). List
each such subcommand here:

```toml
[orb]
git_push_subcommands = ["save"]    # every subcommand of this tool that pushes to git
```

This is a **per-subcommand** setting, not an on/off flag, and it has two effects:

1. Each subcommand you list gets a `set_https_remote` step inserted into *its own* generated job
   (checkout → attach_workspace → `set_https_remote` → the command). `set_https_remote` strips the
   `insteadOf` ssh→https rewrite that CircleCI's `checkout` injects and points `origin` at HTTPS,
   so that job's push authenticates by token instead of being rewritten back to SSH.
2. As a byproduct, the shared `set_https_remote` **command** is generated. A composed job can
   reference it too — see the [Advanced Configuration Guide](advanced-configuration.md).

It is a list because a tool may have more than one push subcommand; list them all. `set_https_remote`
is generated whenever the list is non-empty, independently of whether the listed subcommand's job
is later suppressed (see `generate_job`).

### `custom_files`

Authorises hand-authored orb files the generator does not produce so they survive the prune step.
Covered in the [Advanced Configuration Guide](advanced-configuration.md#escape-hatches-extra_job-and-custom_files).

### `short_param` — name a short-only option

```toml
[subcommand.check.short_param]
f = "force"          # the CLI's `-f`, exposed to the orb as the `force` parameter
n = "repeat_count"
```

An option with a long form names its orb parameter after it (`--advisory-db` → `advisory_db`).
An option with **only** a short form (`-f`) has nothing to name after, so the generator takes the
first word of its description (`-f  Force the operation` → `force`). Where that word names nothing
useful — `-n  How many times` → `how` — generation fails and asks for a name here. Set an entry to
override a derived name too.

Like every other `[subcommand.<name>]` setting, the section is named for the leaf's effective
name: its bare name, or — when another subcommand shares that bare name — its full path joined with
underscores (a nested `ci release` alongside a root `release` is `[subcommand.ci_release.short_param]`;
the root keeps `[subcommand.release.short_param]`). An entry found under a different section than
its leaf's own fails generation and names the section it belongs in.

> **Upgrading:** earlier versions applied a bare `[subcommand.release.short_param]` section to
> every leaf named `release`, including a nested `ci release`. That entry now applies to the root
> `release` only; move the nested leaf's entry to `[subcommand.ci_release.short_param]`.
> `generate` fails and says so if it finds one under the wrong section.

The option is still passed to the CLI by its short flag; only the orb parameter is named.

### `merge_verbosity` — opt a subcommand out of the verbose/quiet merge

A subcommand's repeatable `-v/--verbose`/`-q/--quiet` pair (clap-verbosity-flag's own two Count
args, used org-wide) is merged by default into one `log_level` enum parameter
(`quiet`/`default`/`verbose`/`verbose2`/`verbose3`/`verbose4`) rather than two independent counters
a consumer could set simultaneously to a self-canceling combination. This is a name-based heuristic
— a CLI whose `--verbose`/`--quiet` mean something other than clap-verbosity-flag's linked pair can
opt out per subcommand:

```toml
[subcommand.check]
merge_verbosity = false
```

### `allow_unparsed_help` — generate despite a gap in the parse

```toml
[orb]
allow_unparsed_help = true   # default: false
```

Generation **fails** when the binary's `--help` declares an option or argument that produced no
orb parameter. The alternative — the behaviour before this guard existed — is a generated job that
silently cannot supply an input the CLI requires, with `generate` reporting success and
`update --check` reporting the wiring up to date, because the wiring *is* fine and it is the orb
content that is wrong.

The error names the declaration it could not turn into a parameter. Prefer fixing the CLI's help
shape (or reporting the shape so the generator can learn it). Set this to `true` only to keep
shipping while that happens: the missing input is then logged as a warning instead, and the orb
goes out with the gap.

## `[ci]` — release-pipeline wiring

```toml
[ci]
build_workflow = "validation"      # validation workflow to patch
release_workflow = "release"       # release workflow to patch
requires_job = "common-tests"      # job regenerate-orb should require
crate_tag_prefix = "my-tool-v"     # tags that trigger the orb-release workflow
docker_namespace = "my-docker-org"
docker_context = "docker-credentials"   # context holding Docker Hub creds
orb_context = "orb-publishing"          # context holding orb publish creds
build_executor = "toolkit/rust_env_rolling"   # executor the build-binary job compiles in
test_generation = true             # run the full generation self-test chain in CI (default)
release_gate_before = "approve-release"   # optional: gate this release-workflow job on the orb
```

`release_gate_before` names a job in `release_workflow` (in `release.yml`), normally the release
approval. When set, `update` adds a release gate — build the binary, `generate --check`, pack and
review. You add `release-gate-review-orb` to that job's `requires:` yourself (`update` never edits
your jobs, and `update --check` fails until it's there), so a release can't be approved while the
committed orb is out of sync or fails pack or review. Unset leaves `release.yml` alone. See the
[Post-merge check guide](post-merge-regeneration.md#release-gate).

`build_executor` sets the CircleCI executor the `build-binary` job compiles in — a named
executor reference (e.g. an executor exposed by an orb you already depend on), not a raw image
string. Unset falls back to this orb's own bundled `rust_builder` executor (`rust:latest`) —
sufficient for most consumers; set it when a crate needs extra build tooling (e.g. libclang, for
a bindgen-based `-sys` crate) the default doesn't carry. Recommended to match whatever executor
your other test jobs (`[ci].requires_job`) already run in — since it's a named reference to an
executor some orb already defines and pins, there's no second copy for a pin-management tool to
keep in step (unlike `[orb].base_image` / `builder_image`, see
[Container image pins](user-guide.md#container-image-pins)).

`test_generation` (default `true`) gates `pack-orb`/`review-orb` in the validation workflow —
the pack/review re-validation of freshly-generated content. Set it to `false` once you're ready
to validate CI only against the already-committed, released orb source: generator regressions
are instead caught by this crate's own test suite rather than by production CI re-validating
already-proven output on every PR.

`build-binary`/`regenerate-orb` also keep running whenever `[record]` is enabled, regardless of
`test_generation` — that's the mechanism keeping the orb source in sync and reviewable
pre-merge, not a test. Only a consumer with neither `[record]` nor `test_generation` enabled
sees the whole chain drop to `check-ci-wiring` alone.

MCP integration (`--mcp`) adds `mcp`, `mcp_context`, `mcp_earliest_version`, and
`gen_orb_mcp_orb_version` here.

## `[record]` — auto-record the regenerated orb

Optional. When enabled, the `regenerate-orb` job commits the freshly regenerated orb source back
(GPG-signed) so the published orb stays in sync with the CLI. It stores only the **names** of the
env vars holding the signing material — the secret values live in the CI contexts:

```toml
[record]
enabled = true
gpg_key_env = "MY_GPG_KEY"         # names, not secrets
gpg_trust_env = "MY_GPG_TRUST"
user_name_env = "MY_USER_NAME"
user_email_env = "MY_USER_EMAIL"
signing_key_env = "MY_SIGN_KEY"
push_ssh_fingerprint = "SHA256:…"  # a public key hash, not a secret
contexts = ["my-release-context"]
```

## `[post_merge_check]` — check each qualifying merged PR once

Optional. After a qualifying PR merges, a CI-managed workflow builds the binary, runs
`generate --check` against `main`, then packs and reviews the committed orb. It never records or
pushes: CI doesn't commit to `main`, and a failure means the orb needs a reviewed regeneration
PR. PR branches matching the skip patterns (by default the same patterns) skip the validation
workflow's *testing* jobs (`pack-orb`, `review-orb`), which the post-merge check covers. Generation
always runs: the post-merge check can't commit to `main`, so a dependency bump that changes the
orb has its regeneration recorded on the PR. For Renovate, list the record bot's commit email in
Renovate's `gitIgnoredAuthors`, or Renovate stops updating the PR (see
[Renovate and the recorded commit](post-merge-regeneration.md#renovate-and-the-recorded-commit)):

```toml
[post_merge_check]
branch_patterns = ["renovate/*"]     # merged PR branches to check (["*"] = every merge)
workflow = "update_prlog"            # workflow (within `file`) to add the check jobs to
file = "update_prlog.yml"            # CI file containing that workflow; defaults to config.yml
# skip_branch_patterns = [...]       # PR branches whose pack/review are skipped; defaults to branch_patterns
```

**You must configure the CircleCI "PR merged" trigger yourself** — it's a CircleCI project
setting, not something this tool can commit for you. See the
[Post-merge check guide](post-merge-regeneration.md#prerequisite-you-must-configure-the-circleci-trigger-yourself)
for the mechanism, job ordering, the release gate and migrating from the deprecated
`[post_merge_regen]` (still read, with a warning, as `[post_merge_check]`).

## Checking the file: `config validate`

A key the generator does not read has no effect, and nothing else says so. `gen-circleci-orb
config validate` parses `gen-circleci-orb.toml` and lists, in one report, every key that does
nothing:

- **Retired keys** — ones an earlier version read. The message names what replaced it:

  | Retired key | Now |
  |-------------|-----|
  | `[ci].rust_image` | `[ci].build_executor` (an orb executor reference, not an image string) |
  | `[ci].live_regenerate` | `[ci].test_generation`, which gates the whole generation self-test chain |
  | `[ci].release_after_job` | nothing: no longer read. The field is still accepted for now, so `init`/`update` warn and `config validate` fails until you delete it |
  | `[record].write_token_env` | nothing: the record step uses ambient authorization, so delete it |

- **Unknown keys**, in any table, with the nearest known key when one is close (a typo).
- **Unsupported `[[job_group]]` keys**, as described in the
  [Advanced Configuration Guide](advanced-configuration.md#composed-jobs-job_group).
- **An unusable [`[orb] name`](#name--the-orb-and-image-name)**, which `generate` and `update`
  also refuse.

It exits non-zero when it finds any, so it can run in CI. `generate` and `update` print the
retired and unknown keys as warnings and carry on (an older config keeps working); only
unsupported `[[job_group]]` keys stop them.

## How CLI inputs become orb parameters

Every option and argument in the binary's `--help` becomes an orb parameter:

| In `--help` | Orb parameter | Passed to the CLI as |
|---|---|---|
| `--advisory-db <PATH>` | `advisory_db` | `--advisory-db "$ADVISORY_DB"` |
| `-p, --orb-path <PATH>` | `orb_path` | `--orb-path "$ORB_PATH"` |
| `-f` (no long form) | named by [`short_param`](#short_param--name-a-short-only-option) or the description | `-f` |
| `<VERSION>` under `Arguments:` | `version` | appended bare, after every option |
| `[TARGET]` under `Arguments:` | `target` | appended only when set |

Positionals are appended **after** all options, in the order clap lists them — a positional emitted
between an option and its value would be read as that value. A variadic positional (`<PATHS>...`)
becomes a single string parameter; pass multiple values as one space-separated string.

A required input (one the `Usage:` line lists outside `[...]`) generates a parameter with no
default, so CircleCI rejects a workflow that omits it.

## Tuning what gets generated

### Suppress a standalone job — keep the command

`generate_job = false` drops a subcommand's standalone **job** but keeps its **command** and
script. Use it for subcommands that only make sense inside a composed job, or that you simply do
not want to expose:

```toml
[subcommand.save]
generate_job = false
```

`gen-circleci-orb config suppress-job save` writes this for you (`unsuppress-job` reverts it).

### Exclude a subcommand entirely

`interactive = true` is stronger: it drops the command, job, **and** script (and, for a parent, its
whole subtree). Use it for interactive/CLI-only subcommands that have no place in CI. `init` and
`config` are interactive by default; set `interactive = false` to expose them.

```toml
[subcommand.login]
interactive = true
```

### Rename a run step

By default a command's run step is named after its short `--help` line, then its bare name. Set a
`label` for a readable name:

```toml
[subcommand.generate]
label = "Generate and compile the server"
```

### Override a parameter default

```toml
[subcommand.generate.param.output]
default = "./dist"
```

`gen-circleci-orb config set-parameter-default --subcommand generate --parameter output --value ./dist`
writes the same thing.

The override also applies wherever that subcommand is a step of a simple-mode
[`[[job_group]]`](advanced-configuration.md#composed-jobs-job_group), so a required option
(which the group otherwise exposes as a required parameter) can be given a default there too.
If two steps feed the same group parameter, the first step's override wins.

The subcommand key matches the CLI's own subcommand name exactly, including hyphens (a
multi-word subcommand like `release-prep` is `[subcommand.release-prep.param.<name>]`, not
`release_prep`). The override value is validated against the target parameter's declared type at
generate time — `"true"`/`"false"` for a boolean parameter, a parseable integer for an integer one
— and generation fails with a clear error naming the subcommand, parameter, and reason rather than
silently emitting an invalid orb.yml. An override naming a parameter the CLI no longer has is not
an error; it's simply not applied.

### Rename a parameter's orb-facing key

A restricted CLI flag name (currently just `name`) is automatically renamed to
`{subcommand}_{param}` (e.g. `generate` + `--name` → `generate_name`) so it survives CircleCI's own
restricted-parameter-name rejection. This is not a conflict clap or the CLI author would ever see —
`--name` and, say, a genuinely distinct `--generate-name` flag on the same subcommand are two
perfectly valid, individually-unambiguous options. The collision is purely an artifact of
gen-circleci-orb's own rename: if the subcommand happens to also have a flag whose own normalized
name (`--generate-name` → `generate_name`) already equals what `--name` gets renamed TO, generation
fails loudly rather than letting one silently clobber the other.

Since `--name`'s rename is what introduced the conflict, resolve it by giving the RESTRICTED
parameter an explicit key instead of touching the unrelated flag — that changes only the one thing
CircleCI actually forced to change, and leaves `--generate-name`'s own natural derived key
(`generate_name`) alone:

```toml
[subcommand.generate.param.name]
orb_name = "output_name"
```

This works even when you don't control the underlying CLI (so renaming the flag itself isn't an
option) — `orb_name` always wins over both the bare CLI flag name and the automatic restricted-name
rename.

#### Worked example

`fixture-cli-param-collision` (`crates/gen-circleci-orb/src/bin/fixture-cli-param-collision.rs`) is
a small clap CLI built exactly for this scenario: its `generate` subcommand has both a restricted
`--name` and a genuinely distinct `--generate-name` flag. Running `gen-circleci-orb generate`
against it with the `orb_name` override above produces this real, unmodified output (kept in sync
with the actual generator by an integration test — see
`configuration_guide_worked_example_matches_real_generated_output` in
`crates/gen-circleci-orb/tests/integration_test.rs`, which fails if this ever drifts from what
`generate` really produces):

<!-- worked-example:command -->
```yaml
description: Generate the output
parameters:
  output_name:
    type: string
    description: Name for the output
    default: ''
  generate_name:
    type: boolean
    description: Whether to generate a name
    default: false
steps:
- when:
    condition: << parameters.generate_name >>
    steps:
    - run:
        name: Set GCO_GENERATE_NAME flag
        command: echo 'export GCO_GENERATE_NAME=true' >> "$BASH_ENV"
- run:
    name: Generate the output
    command: <<include(scripts/generate.sh)>>
    environment:
      GCO_OUTPUT_NAME: << parameters.output_name >>
```
<!-- /worked-example:command -->

Note `output_name` (the restricted `--name`, under its override) and `generate_name` (the
genuinely-named `--generate-name` flag, at its own natural key) coexist cleanly — neither clobbers
the other. The job invoking this command forwards the same two keys:

<!-- worked-example:job-invoke -->
```yaml
- generate:
    output_name: << parameters.output_name >>
    generate_name: << parameters.generate_name >>
```
<!-- /worked-example:job-invoke -->

Try it yourself:

```console
$ cargo build --features test-fixtures --bin fixture-cli-param-collision
$ echo -e '[subcommand.generate.param.name]\norb_name = "output_name"' > gen-circleci-orb.toml
$ PATH="$PWD/target/debug:$PATH" cargo run --bin gen-circleci-orb -- generate \
    --binary fixture-cli-param-collision --orb-namespace jerus-org
```

### Bake in a check-only flag

If a subcommand has its own genuine `--check` boolean flag (e.g. a `wire-ci` command that patches a
consumer's CI config, gated behind a dry-run check), `hardcode_check = true` bakes `--check` into
the generated script as a literal, unconditional flag — never a forwarded orb parameter on the
command or the job:

```toml
[subcommand.wire-ci]
hardcode_check = true
```

This mirrors the safety property every orb-producing job's own `check_ci_wiring` toggle already has
for `gen-circleci-orb update --check` (a hardcoded step, not a consumer-forwardable one): the flag
can never be silently dropped by a param-override bug, coerced to the wrong type, or left unset by a
consumer who forgot to pass it — because it isn't consumer-controlled at all. Use this for a
subcommand where accidentally running the write path in CI (instead of the intended check-only
path) would be unsafe.

### Pin extra orbs

```toml
[orbs]
"some-org/helper" = "1.2.3"
```

### Compose a simple job

`[[job_group]]` in simple mode combines a few commands into one job. A parameter the tool declares
once, high in its command tree (a clap `global` option such as `--verbose`), is the same input in
every command and becomes one job parameter wired through to each step. Two commands that each
declare their own same-named option (say `generate --output` and `release --output`) are **not**
sharing it: they may mean different things, so they are never combined into one job parameter.
Required options of that kind get their own `{step}_{name}` parameters automatically, and optional
ones can be exposed the same way by listing them in `params`:

```toml
[[job_group]]
name = "check_and_report"
steps = ["validate", "report"]
```

`gen-circleci-orb config add-job-group --name check_and_report --steps validate,report` writes it.
For goal-oriented jobs with explicit parameters, built-ins, custom scripts, and third-party-orb
steps, see the [Advanced Configuration Guide](advanced-configuration.md).

## See Also

- [Advanced Configuration Guide](advanced-configuration.md) — composing a single complex job
- [Getting Started](getting-started.md) — install to running pipeline
- [Post-merge check and release gate](post-merge-regeneration.md) — checking each qualifying
  merged PR once (`[post_merge_check]`), and gating the release approval on the orb
