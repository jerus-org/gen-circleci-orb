# gen-circleci-orb User Guide

## Overview

`gen-circleci-orb` has four subcommands:

| Subcommand | What it does |
|-----------|-------------|
| `init` | Interactively captures config into `gen-circleci-orb.toml`, runs `generate`, and patches the repo's CircleCI configs to keep the orb in sync |
| `generate` | Introspects a binary's `--help` output and writes orb source files (reads `gen-circleci-orb.toml` when present) |
| `update` | Re-syncs the managed CI blocks to the current generator flow from the committed config |
| `config` | Inspects and edits orb-content generation settings in `gen-circleci-orb.toml` |

Run `init` once per project to wire everything into CI. Use `generate` on its own for a one-off
or to inspect the output before committing; use `update` to re-sync the wiring after a generator
upgrade.

Both commands are run from the project root. Orb source is always written into a dedicated
subdirectory (`orb/` by default) so it cannot be confused with existing project source.

## How the help parser works

`generate` runs `<binary> --help` to find the top-level description and subcommand list,
then runs `<binary> <subcommand> --help` for each subcommand. It targets clap-generated
help text but works on any tool that follows the same conventions:

- A `Commands:` section listing subcommands with two-space indentation
- An `Options:` section listing flags as `  -f, --flag-name <VALUE>   Description`
- Boolean flags have no `<VALUE>` metavar
- Enum flags are followed by an indented `Possible values:` block
- Defaults appear as `[default: value]` in the description text
- Required vs optional is read from the `Usage:` line: a flag listed **outside** any
  `[...]` bracket group is required; a flag inside `[OPTIONS]` or another `[...]` group
  is optional, even if it carries no default value

Two built-in flags are automatically excluded from the generated output:

- The `help` subcommand and `-h/--help` flag
- The `-V/--version` flag **when it has no `<VALUE>` metavar** — this is the clap
  built-in that prints the binary version and exits

An application flag that happens to be named `--version` but carries a `<VALUE>` metavar
(e.g. `--version <VERSION>`) is **not** excluded — it is treated as a regular string
parameter.

### Best practice: avoid reusing reserved flag names

The flags `-h/--help` and `-V/--version` have widely-understood, tool-agnostic meanings
established by POSIX convention and reinforced by clap's defaults. Using them for
application-level purposes creates ambiguity:

- Tools and scripts that parse `--help` output (including `gen-circleci-orb`) must
  special-case the flag to distinguish built-in from application use.
- Users who type `--version` expecting a version string are surprised when the flag
  instead accepts a value.
- Third-party documentation generators, shell completions, and other tooling may
  misinterpret the flag.

If a subcommand needs to accept a version string, prefer an explicit name that describes
what the version is for — for example `--crate-version`, `--server-version`, or
`--output-version`.

CircleCI also restricts the parameter name `name` within orb command definitions. When
a CLI flag with a restricted name is encountered, `gen-circleci-orb` renames the orb
parameter to `{subcommand}_{param}` rather than dropping it — see the note under
[Parameter rendering](#parameter-rendering) below. The underlying CLI flag is unchanged.
For clearest generated output, prefer descriptive flag names from the outset
(e.g. `--server-name` rather than `--name`).

## Generated file structure

Orb source is always placed under `<output>/<orb-dir>/` (defaults: `.` and `orb`).
If `<output>/<orb-dir>/` already exists but does not contain `src/@orb.yml`, `generate`
refuses to write and exits with an error — this prevents accidentally overwriting an existing
`src/` directory or other project source.

```
<output>/
└── <orb-dir>/          # default: orb/
    ├── src/
    │   ├── @orb.yml                  # Orb metadata only (version: 2.1, description, display)
    │   ├── executors/
    │   │   └── default.yml           # Docker executor with << parameters.tag >>
    │   ├── commands/
    │   │   └── <subcommand>.yml      # One per leaf subcommand
    │   └── jobs/
    │       └── <subcommand>.yml      # One per leaf subcommand
    └── Dockerfile
```

### @orb.yml

Contains only `version: 2.1`, `description`, and an optional `display:` block.
`circleci orb pack` discovers commands, jobs, and executors from the subdirectories
automatically — no explicit listing is needed or valid here.

### Commands

Each command file contains:
- `description` — from the binary's `--help` for that subcommand
- `parameters` — one per CLI flag (mapped to orb parameter types)
- `steps` — a single `run:` step invoking `<binary> <subcommand> [flags]`

Parameter types map as follows:

| CLI pattern | Orb parameter type |
|-------------|-------------------|
| `--flag` (no `<VALUE>`) | `boolean` |
| `--name <VALUE>` | `string` |
| `--count <VALUE>` (integer context) | `integer` |
| `--fmt <VALUE>` with `Possible values:` | `enum` |

### Required vs optional parameters

Whether a parameter is required in the generated orb mirrors whether it is required by
the CLI itself — determined by reading the `Usage:` line, not by whether a default is present.

| Usage line | Has CLI default | Orb `default:` | Run step | Consumer must supply? |
|-----------|----------------|----------------|----------|-----------------------|
| Outside `[...]` | no | _(none)_ | unconditional | **yes** |
| Inside `[OPTIONS]` | yes (`[default: x]`) | `x` | mustache conditional | no |
| Inside `[OPTIONS]` | no | `""` (string) or `false` (boolean) | mustache conditional | no |

**Required parameters** appear on the `Usage:` line outside any bracket group (e.g.
`Usage: tool cmd [OPTIONS] --binary <BINARY>`). The orb parameter has no `default:` key,
CircleCI enforces that the consumer supplies a value, and the run step passes the flag
unconditionally:
```
--binary "<< parameters.binary >>"
```

**Optional parameters with a CLI default** have a `default:` in the orb matching the
CLI default. The run step uses a mustache conditional so an empty value does not forward
a blank flag to the binary:
```
<<# parameters.output >>--output "<< parameters.output >>"<</ parameters.output >>
```

**Optional parameters without a CLI default** (inside `[OPTIONS]` but no `[default: …]`
annotation) receive `default: ""` (strings) or `default: false` (booleans) in the orb.
This makes the parameter optional for orb consumers — they can omit it. The mustache
conditional in the run step ensures the flag is not forwarded when the value is empty or false:
```
<<# parameters.server_name >>--name "<< parameters.server_name >>"<</ parameters.server_name >>
```
```
<<# parameters.force >>--force<</ parameters.force >>
```

> **Note:** CircleCI restricts certain parameter names in command definitions (currently
> `name`). When a CLI flag uses a restricted name, the generator renames the orb parameter
> to `{subcommand}_{param}` — for example, a `--name` flag on the `generate` subcommand
> becomes the orb parameter `generate_name`. The original CLI flag is still emitted
> unchanged in the script, so the underlying binary call is unaffected.

### Jobs

Each job file contains the same parameters as the corresponding command, plus:
- `executor: default` — uses the generated executor
- `steps: [checkout, <command-name>: {parameters}]` — checkout then delegate

### Executor

`src/executors/default.yml` defines a Docker executor with a `tag` parameter
(default: `latest`) pointing to `<docker-namespace>/<binary>:<< parameters.tag >>`,
where `<docker-namespace>` is the value passed to `--docker-namespace` at `init` time
(or `--orb-namespace` at `generate` time, which defaults to the first namespace value passed to `init`).

### Dockerfile

```dockerfile
FROM debian:13-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl git \
    && rm -rf /var/lib/apt/lists/* \
    && curl -L --proto '=https' --tlsv1.2 -sSf \
       https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
    && cargo-binstall --no-confirm <binary> \
    && rm -rf /root/.cargo/registry /root/.cargo/git
```

`debian:13-slim` provides glibc and TLS roots without unnecessary tooling. `git` is
included because CircleCI's `checkout` step requires it. The
cargo-binstall bootstrap script downloads a pre-built binstall binary — no Rust toolchain
is installed in the image. The cargo cache directories are removed after install to
keep the image small.

With `--install-method apt`:

```dockerfile
FROM debian:13-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends git <binary> \
    && rm -rf /var/lib/apt/lists/*
```

## Diff-aware writes

`generate` reads existing files before writing. If the content is identical, the file is
left untouched. The final line reports `created`, `updated`, and `unchanged` counts.
Re-running after no changes produces `0 created, 0 updated, N unchanged`.

## CI patching (init)

`init` calls `generate` first, then patches `.circleci/config.yml` additively. It leaves
`release.yml` alone unless the optional release gate is configured (see
[release.yml changes](#releaseyml-changes)).

### Orb visibility: public vs private

Each namespace has independent visibility. Use `--public-orb-namespace <NS>` and
`--private-orb-namespace <NS>` (both repeatable) to declare each namespace explicitly.
At least one of the two flags must be provided; the total set of namespaces is the union.

```bash
# Single public namespace
gen-circleci-orb init --binary mytool \
  --public-orb-namespace my-org ...

# Single private namespace
gen-circleci-orb init --binary mytool \
  --private-orb-namespace my-org ...

# Mixed: production namespace public, preprod namespace private
gen-circleci-orb init --binary mytool \
  --public-orb-namespace my-org \
  --private-orb-namespace my-org-preprod ...

# All namespaces private
gen-circleci-orb init --binary mytool \
  --private-orb-namespace my-org \
  --private-orb-namespace my-org-preprod ...
```

`--private-orb-namespace` controls whether `--private` is passed to `circleci orb create`
in that namespace's `orb-release-ensure-registered-<ns>` job. The other namespace's job is
unaffected.

**This must be decided before running `init` for the first time.** CircleCI sets orb
visibility at creation time and it cannot be changed afterwards. Running `init` again
with different visibility flags has no effect if the orb already exists —
the `orb-release-ensure-registered-<ns>` job silently skips `circleci orb create` when the orb
is already registered.

### config.yml changes

Everything `init` and `update` write into `config.yml` sits between a pair of markers, so
`update` can find and rewrite it and leave your own jobs alone:

```yaml
# >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
...
# <<< gen-circleci-orb
```

Edits inside a marked region are overwritten. Put your own changes outside it.

**Orb pins**, added to `orbs:`:

```yaml
orbs:
  orb-tools: circleci/orb-tools@<version>
  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
  gen-circleci-orb: jerus-org/gen-circleci-orb@<version>
  # <<< gen-circleci-orb
```

**Validation workflow.** The jobs are the orb's own, so there are no inline job definitions to
maintain. Added to the build workflow (`build_workflow`), after your own jobs:

```yaml
      # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
      - gen-circleci-orb/build_rust_binary:
          name: build-binary
          package: <binary>
      - gen-circleci-orb/generate:
          name: regenerate-orb
          binary: <binary>
          orb_namespace: <ns>
          orb_dir: <orb-dir>
          attach_workspace: true
          no_record: true        # written when [record] is off
          persist_orb_workspace: true
          requires: [build-binary, <requires-job>]
          filters:
            branches:
              ignore:
                - main
      - gen-circleci-orb/update:
          name: check-ci-wiring
          check: true
          filters:
            branches:
              ignore:
                - main
      - orb-tools/pack:
          name: pack-orb
          checkout: false
          source_dir: <orb-dir>/src
          pre-steps:
            - attach_workspace:
                at: .
          requires: [regenerate-orb]
          filters:
            branches:
              ignore:
                - main
      - orb-tools/review:
          name: review-orb
          checkout: false
          source_dir: <orb-dir>/src
          pre-steps:
            - attach_workspace:
                at: .
          requires: [pack-orb]
          filters:
            branches:
              ignore:
                - main
      # <<< gen-circleci-orb
```

- `build_rust_binary` compiles the binary from the current commit and persists it to the
  workspace, so `generate` always introspects the binary that matches the source rather than a
  published release.
- `generate` attaches that workspace, runs `gen-circleci-orb generate` and persists the orb
  source for the next jobs. With `[record]` enabled it also records the regenerated source onto
  the PR branch, and the generated block carries its signing settings instead of `no_record`.
- `update` with `check: true` (`check-ci-wiring`) fails the build when the managed regions are out
  of date relative to `gen-circleci-orb.toml`. It writes nothing.
- `orb-tools/pack` validates the orb and `orb-tools/review` checks it against orb best
  practice. `requires_job` (for example `toolkit/common_tests`) holds the generation back until
  your own tests pass.

**Tag-triggered orb release.** A whole workflow, `orb-release:`, is added to `config.yml`. It runs
only for tags that match `crate_tag_prefix` (shown here with `<prefix>`), never for branches:

```yaml
  # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
  orb-release:
    jobs:
      - orb-tools/pack:
          name: orb-release-pack
          checkout: false
          source_dir: <orb-dir>/src
          pre-steps:
            - checkout
            - run:
                name: Inject release version into executor default tag
                command: |
                  VERSION=${CIRCLE_TAG#<prefix>}
                  ...
          filters:
            tags:
              only: /^<prefix>.*/
            branches:
              ignore: /.*/

      - gen-circleci-orb/build_container:
          name: orb-release-container
          binary: <binary>
          docker_namespace: <docker-namespace>
          orb_dir: <orb-dir>
          crate_tag_prefix: <prefix>
          context: [<docker-context>]
          filters: ...

      # one per namespace
      - gen-circleci-orb/ensure_orb_registered:
          name: orb-release-ensure-registered-<ns>
          orb_name: <ns>/<binary>
          context: [<orb-context>]
          filters: ...

      # one per namespace
      - orb-tools/publish:
          name: publish-orb-<ns>
          pre-steps:
            - run:
                name: Normalize CIRCLE_TAG for orb version
                command: |
                  VERSION=${CIRCLE_TAG#<prefix>}
                  echo "export CIRCLE_TAG=v${VERSION}" >> "$BASH_ENV"
          orb_name: <ns>/<binary>
          pub_type: production
          vcs_type: github
          enable_pr_comment: false
          requires: [orb-release-container, orb-release-pack, orb-release-ensure-registered-<ns>]
          context: [<orb-context>]
          filters: ...
  # <<< gen-circleci-orb
```

Every job carries the same `filters:` (tag matches `/^<prefix>.*/`, no branches); it is elided
above after the first. With `--mcp`, a `gen-orb-mcp/build_mcp_server` job is added after the
publish jobs. The `publish` pre-step converts the crate tag (`<prefix>1.2.3`) into the
`v1.2.3` form `orb-tools/publish` requires for `pub_type: production`. `build_container` builds
the image from the crate version in the tag, so the crate must already be on crates.io.

### release.yml changes

By default `init` and `update` **do not edit `release.yml`**, apart from the optional release
gate below. The release workflow only releases the crate: when `toolkit/release_crate` pushes the
`<prefix>` tag, that tag triggers `orb-release:` in `config.yml`, which builds, registers and
publishes the orb. Nothing in `release.yml` needs to know about the orb.

`[ci] release_after_job` is retired and ignored. See the
[configuration guide](configuration-guide.md) for removing it.

#### Optional: the release gate

Set `[ci] release_workflow` and `release_gate_before` to check the orb *before* a release can be
approved:

```toml
[ci]
release_workflow = "release"
release_gate_before = "approve-release"
```

`update` then adds a managed block to the release workflow, plus the orb pins it needs:

```yaml
      # >>> gen-circleci-orb (managed — edits overwritten by 'gen-circleci-orb update')
      - gen-circleci-orb/build_rust_binary:
          name: release-gate-build-binary
          package: <binary>
      - gen-circleci-orb/generate:
          name: release-gate-check-orb
          binary: <binary>
          orb_namespace: <ns>
          orb_dir: <orb-dir>
          attach_workspace: true
          check: true
          requires: [release-gate-build-binary]
      - orb-tools/pack:
          name: release-gate-pack-orb
          source_dir: <orb-dir>/src
          requires: [release-gate-check-orb]
      - orb-tools/review:
          name: release-gate-review-orb
          source_dir: <orb-dir>/src
          requires: [release-gate-pack-orb]
      # <<< gen-circleci-orb
```

`update` never edits your own jobs, so you add `release-gate-review-orb` to the `requires:` of
the job named by `release_gate_before` (normally the approval) once. See
[post-merge-regeneration.md](post-merge-regeneration.md#release-gate) for the gate in full.

### Release ordering

Ordering follows from the tag. `toolkit/release_crate` publishes the crate to crates.io and
pushes the `<prefix>` tag; the tag starts `orb-release:`, whose `build_container` job installs
that crate version, and the orb is published once the container, the packed orb and the
registration are done. So the crate is on crates.io **before** the orb and image are built, not
after, and `init` does not edit `release_crate`'s `requires:`.

### Idempotency

`update` rewrites the contents of each marked region, so running `init` or `update` twice
produces identical output. Entries you declare yourself **outside** a managed region are left
alone and not inserted a second time:

- an existing `orb-tools:` or `gen-circleci-orb:` entry under `orbs:` (and `gen-orb-mcp:` with
  `--mcp`)
- an existing `orb-release:` workflow

Pin versions inside a managed region are changed by `update`, or by a Renovate bump of the
`gen-circleci-orb:` pin followed by `update` (see [Keeping CI up to date](#keeping-ci-up-to-date)).

### Design principle

The generated wiring calls jobs from public orbs only:

- `circleci/orb-tools`: pack, review and publish
- `jerus-org/gen-circleci-orb`: binary build, orb generation and wiring check, container build and
  orb registration

The container build, orb registration and generation logic live in the gen-circleci-orb orb, not
in your CI file. Bug fixes and improvements to those steps reach every consumer through a bump of
the `gen-circleci-orb:` pin followed by `update`, without re-running `init`.

There is no circular dependency at `init` time: the validation workflow builds your binary from
source and generates with the orb's pinned image, so the orb being generated need not exist yet.

## Bootstrapping sequence

The first release after running `init` triggers this sequence automatically:

1. `toolkit/release_crate` publishes the crate to crates.io and pushes the `<crate-tag-prefix>*`
   tag. That tag triggers the `orb-release:` workflow in `config.yml`.
2. These three run in parallel:
   - `orb-tools/pack` injects the release version into the executor `default.yml` and packs the
     orb source.
   - `gen-circleci-orb/build_container` builds the Docker image from that crate version, tags it
     `:<version>` and `:latest`, and pushes it.
   - `gen-circleci-orb/ensure_orb_registered` creates the orb in each namespace if it does not
     already exist.
3. `orb-tools/publish` publishes the packed orb to each namespace once the container, the pack
   and that namespace's registration have all succeeded.
4. With `--mcp`, `gen-orb-mcp/build_mcp_server` runs after publish.

## Keeping CI up to date

There are three independent kinds of drift to keep on top of: **orb version pins** (the
`@<version>` in `orbs:`), the **generated wiring shape** (the jobs and workflow structure
gen-circleci-orb emits, which can change as the generator itself evolves), and **container
image pins** (the tag or digest on images pinned in `gen-circleci-orb.toml`).

### Re-syncing the wiring: `update`

`update` handles the second kind. It reads the committed `gen-circleci-orb.toml` (never
overwriting it) and rewrites only the gen-circleci-orb-managed blocks in `config.yml`,
preserving your own jobs:

```bash
gen-circleci-orb update --check   # in CI: exit non-zero + show a diff when out of date
gen-circleci-orb update           # apply the re-sync
```

Wire `update --check` into your validation workflow so a generator upgrade shows up as a
failing check with guidance, rather than as silent drift. Because `update` is
non-interactive, it relies entirely on `gen-circleci-orb.toml`: it fails (pointing you at
`init`) on a missing required section and warns on present-but-empty fields, rather than
guessing. To change the wiring, edit `gen-circleci-orb.toml` and re-run `update` (or re-run
`init` to be re-prompted for the values).

### Orb version pins

`init` writes current orb versions on the first run. After that, **three orb entries in
`config.yml` can become stale** as new versions are released:

```yaml
orbs:
  gen-circleci-orb: jerus-org/gen-circleci-orb@<version>  # set to running binary version
  orb-tools: circleci/orb-tools@<version>                 # set via --orb-tools-version
  gen-orb-mcp: jerus-org/gen-orb-mcp@<version>            # if --mcp, set via --gen-orb-mcp-version
```

### Recommended: Renovate

Renovate's default configuration includes the CircleCI orb datasource and will
automatically track and bump all three entries. Once the PR is raised you get a diff
showing exactly what changed in each orb before merging.

```json
{
  "extends": ["config:base"]
}
```

This is the recommended approach because it handles all orb versions uniformly — not just
the ones `gen-circleci-orb` introduced — and requires no manual tracking.

### Alternative: MCP-assisted updates

If Renovate is not in use, the gen-circleci-orb MCP server can assist. Once your orb is
published, install the MCP server (`gen-orb-mcp generate --orb-path orb/src/@orb.yml`)
and connect it to your AI coding assistant. The MCP server exposes the orb's jobs,
commands, and conformance rules as resources, enabling the assistant to:

- Identify which orb versions are pinned in your CI config
- Suggest or apply version bumps with awareness of breaking changes
- Walk you through any required migration steps if a new orb version introduces renamed
  or restructured jobs

This path suits teams that prefer AI-assisted, on-demand maintenance over automated
dependency bots, or that need guidance through a migration alongside the version bump.

**Worth using `--mcp` even without an AI assistant.** When `gen-circleci-orb init` is run
with `--mcp`, it wires a `gen-orb-mcp/build_mcp_server` step into the release pipeline. Each
release of the orb then generates a `migrations/<version>.json` file in the repository,
recording any renamed or restructured jobs in a structured, human-readable format. This
file can be consulted directly — without an AI tool — when manually upgrading consumers
from one orb version to another. Passing `--mcp` now means the migration trail exists if
it is ever needed, regardless of whether AI tooling is in use at the time.

### Container image pins

The images you pin in `gen-circleci-orb.toml` — `[orb].base_image` / `builder_image` —
go stale: a newer tag supersedes the one you pinned, or the tag you pinned is rebuilt
under a new digest. Either way the pin should move on its own, without a gen-circleci-orb
release: it lives in your repo and is yours to control. A rebuild of the same tag
routinely carries security fixes you want in promptly.

The toml is the single source of truth for every pin, but the two generated artifacts it
feeds behave differently, and that difference is what a pin-management tool must account
for:

| Artifact | Regenerated at run time? | Pin tracked where |
|---|---|---|
| `orb/Dockerfile` | Yes — rebuilt from the toml on every run | Toml only; a pin written into the Dockerfile is stripped on the next regeneration |
| `.circleci/config.yml` | No — CircleCI reads it from the commit | Toml **and** the committed config, which must agree |

`base_image`/`builder_image` only feed `orb/Dockerfile`, which is fully rebuilt from the
toml on every run — a single source of truth, no second copy to keep in step. The
dual-copy problem in the table's second row only bites a pin that also feeds
`.circleci/config.yml`; none of `[orb]`'s image fields do that today, so this section is
forward-looking guidance for any future pin that does.

**`[ci].build_executor` is not an image pin and does not need this treatment.** It's a
named CircleCI executor reference (e.g. `toolkit/rust_env_rolling`), not an image string —
whichever orb defines that executor (e.g. `circleci-toolkit`) owns its own digest pinning.
Setting `build_executor` just tells `build-binary` which already-pinned executor to run
in; there is no second copy for a pin-management tool to keep in step.

#### Example: Renovate

For a pin that *does* feed `.circleci/config.yml` (hypothetically — none of this orb's
config currently does), any pin-management tool works, provided it updates both the toml
copy and the CI-config copy in the same change. Renovate needs a custom manager per pin,
because an image inside a toml value or a CircleCI job parameter is not something its
built-in managers recognise. Shape (digest pin; drop the `currentDigest` group for a
tag-only pin):

```json
{
  "customManagers": [
    {
      "customType": "regex",
      "description": "Pinned image digest in gen-circleci-orb.toml",
      "managerFilePatterns": ["/^gen-circleci-orb\\.toml$/"],
      "matchStrings": [
        "some_field\\s*=\\s*\"(?<depName>[^:\"]+):(?<currentValue>[^@\"]+)@(?<currentDigest>sha256:[a-f0-9]+)\""
      ],
      "datasourceTemplate": "docker"
    },
    {
      "customType": "regex",
      "description": "The same digest, as emitted into the CircleCI config",
      "managerFilePatterns": ["/^\\.circleci/.+\\.ya?ml$/"],
      "matchStrings": [
        "some_field:\\s*(?<depName>[^:\\s]+):(?<currentValue>[^@\\s]+)@(?<currentDigest>sha256:[a-f0-9]+)"
      ],
      "datasourceTemplate": "docker"
    }
  ],
  "packageRules": [
    {
      "description": "Keep both copies in one PR so update --check stays green",
      "matchDatasources": ["docker"],
      "matchPackageNames": ["my-org/ci-rust"],
      "groupName": "pinned containers"
    }
  ]
}
```

Both managers resolve to the same image, so the shared `groupName` puts them in a single
PR that moves the toml and the config together. Grouping is the load-bearing part: without
it the two copies can land in separate PRs, and whichever merges first breaks the check.

A matching rule should disable the `dockerfile` manager on `orb/Dockerfile`, so the bot
does not write a digest into a file that is regenerated out from under it:

```json
{
  "matchManagers": ["dockerfile"],
  "matchFileNames": ["orb/Dockerfile"],
  "enabled": false
}
```
