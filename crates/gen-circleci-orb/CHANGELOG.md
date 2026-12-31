<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.9] - 2026-12-31

Summary: Dependencies[6], Fixed[1]

### Fixed

 - fix: skip excluded jobs in example.yml

### Dependencies

 - Updated dependencies: uuid 1.30.1, tokio 1.55.1, thiserror 2.0.28, serde 1.0.230, toolkit 8.1.4, pcu 0.7.1

## [0.2.8] - 2026-12-17

Summary: Added[1], Dependencies[21]

### Added

 - feat: add [orb] package for multi-binary crates

### Dependencies

 - Updated dependencies: similar 3.3.0, toml_edit 0.25.22, toml 1.2.3, tokio 1.54.2, rstest 0.29.1, indexmap 2.15.0, dialoguer 0.12.1, console 0.16.8, clap 4.6.10, pcu 0.7.0, toolkit 8.1.1, uuid 1.29.3, regex 1.13.2, anyhow 1.0.105

## [0.2.7] - 2026-11-04

Summary: Added[2], Dependencies[3], Fixed[2]

### Added

 - feat(orb): back off the crates.io propagation wait and explain a timeout
 - feat(job_group): arguments and a condition on built-in steps

### Fixed

 - fix(orb): report whether the checkout key was dropped, and why not
 - fix(orb): a fork build checks the committed orb and keeps its checkout key

### Dependencies

 - Updated dependencies: similar 3.2.1, uuid 1.29.0, pcu 0.6.40

## [0.2.6] - 2026-10-22

Summary: Added[5], Changed[1], Dependencies[3], Fixed[6]

### Added

 - feat(config): retire the unused [ci] release_after_job
 - feat(config): let a custom run step set when
 - feat(config): require every option of a rich job_group command to be addressed
 - feat(config): flag retired and unknown config keys
 - feat(config): reject unknown keys in rich-mode job_group tables

### Fixed

 - fix(update): settle the orbs block spacing for any post-merge file
 - fix(update): create post-merge file already in its resynced form
 - fix(config): apply review of the step when check
 - fix(config): apply review of the option-coverage check
 - fix(config): report a load failure with the key problems in config validate
 - fix(config): apply review of strict job_group key check

### Changed

 - refactor(config): derive the known job_group keys from the structs

### Dependencies

 - Updated dependencies: rstest 0.28.0, tokio 1.54.0, pcu 0.6.39

## [0.2.5] - 2026-10-11

Summary: Added[1], Dependencies[4], Fixed[3]

### Added

 - feat(config): add rustup_components

### Fixed

 - fix(ci): address review of always-generate change
 - fix(ci): always generate on skip-pattern branches
 - fix(config): harden rustup_components

### Dependencies

 - Updated dependencies: uuid 1.28.0, toml_edit 0.25.17, toml 1.1.8, tokio 1.53.2

## [0.2.4] - 2026-10-03

Summary: Dependencies[5]

### Dependencies

 - Updated dependencies: toolkit 8.0.3, uuid 1.27.0, pcu 0.6.38

## [0.2.3] - 2026-10-02

Summary: Fixed[1]

### Fixed

 - fix: release and post-merge re-syncs strip only their own jobs

## [0.2.2] - 2026-10-02

Summary: Fixed[1]

### Fixed

 - fix: include the target_branch switch from a script

## [0.2.1] - 2026-10-02

Summary: Fixed[1]

### Fixed

 - fix: pin the orb in release.yml; no guard when every branch qualifies

## [0.2.0] - 2026-09-30

Summary: Breaking Changes[1], Dependencies[2], Fixed[1]

### Breaking Changes

 - feat!: check-only post-merge chain, release gate
   the post-merge chain no longer regenerates, records or
   pushes to main; it only checks. Its `post-merge-regenerate-orb` job is
   replaced by `post-merge-check-orb`, and hand-added jobs that require it
   must be updated. On skip-pattern PR branches (e.g. Renovate) the
   validation workflow's orb jobs are filtered out rather than halted, so
   they no longer appear. `[post_merge_regen]` is deprecated in favour of
   `[post_merge_check]`, and having both is an error. `init` writes
   `[post_merge_check]`, and its flags are renamed from
   `--post-merge-regen*` to `--post-merge-check*`; the old names remain as
   aliases. `generate --allow-main-record` (the orb's `allow_main_record`
   parameter) is deprecated.

### Fixed

 - fix: release gate verifies, never edits approval

### Dependencies

 - Updated dependencies: pcu 0.6.37, config 0.15.27

## [0.1.28] - 2026-09-29

Summary: Added[2], Fixed[2]

### Added

 - feat: apply param default overrides in job groups
 - feat: enum job_group params and type check

### Fixed

 - fix: make first update stable under re-sync
 - fix: pin generated example to binary major.minor

## [0.1.27] - 2026-09-25

Summary: Fixed[2]

### Fixed

 - fix: share blank check with optional params
 - fix: harden workspace_sourced blank/leak handling

## [0.1.26] - 2026-09-25

Summary: Added[1], Dependencies[2]

### Added

 - feat: workspace-sourced job parameters

### Dependencies

 - Updated dependencies: pcu 0.6.36, thiserror 2.0.21

## [0.1.25] - 2026-09-22

Summary: Added[2], Dependencies[1]

### Added

 - feat: highlight the file name in update reports
 - feat: give --check argument errors remedy detail

### Dependencies

 - fix(deps): update rust crate config to 0.15.26

## [0.1.24] - 2026-09-21

Summary: Added[1], Changed[1]

### Added

 - feat: report all update --check problems at once

### Changed

 - refactor: use method reference for to_str

## [0.1.23] - 2026-09-21

Summary: Added[1]

### Added

 - feat: validate orb job arguments in all CI files

## [0.1.22] - 2026-09-20

Summary: Added[3], Changed[1], Dependencies[1], Fixed[13]

### Added

 - feat: init interactively sets up post_merge_regen
 - feat: differentiate short/long CLI help
 - feat: generalize hardcoded check-only step

### Fixed

 - fix: key short_param by the effective name
 - fix: never share same-named job group options
 - fix: key orb_name lookups by effective name
 - fix: resolve restricted params in job groups
 - fix: don't misread a wrapped Commands: entry
 - fix: enable wrap_help so -h/--help actually wrap
 - fix: make every flag's short help one sentence
 - fix: key hardcode_check lookup by effective name
 - fix: don't match an excluded leaf by bare name
 - fix: qualify param-override lookups (#418)
 - fix: rename restricted params in job groups
 - fix: address #421 review comments
 - fix: resolve renamed param-key collisions

### Changed

 - refactor: bind job group keys in one table

### Dependencies

 - fix(deps): update dependency toolkit to v8

## [0.1.21] - 2026-09-16

Summary: Dependencies[1], Fixed[9]

### Fixed

 - fix: qualify, don't reject, subcommand collisions
 - fix: skip non-rendered subcommands in #358 check
 - fix: reject ambiguous subcommand names (#358)
 - fix: name the full path in naming/coverage errors
 - fix: nested subcommand support beyond depth 1
 - fix: prefix generated env vars with GCO_ (#370)
 - fix: apply #369 review findings
 - fix: rename restricted params in jobs (#369)
 - fix: use a real diff for drift summary

### Dependencies

 - fix(deps): update rust crate rstest to 0.27.0

## [0.1.20] - 2026-09-15

Summary: Fixed[1]

### Fixed

 - fix: insert post-merge-regen block after requires

## [0.1.19] - 2026-09-15

Summary: Added[1], Dependencies[1]

### Added

 - feat: explicit [post_merge_regen].requires config

### Dependencies

 - fix(deps): update rust crate clap to 4.6.7

## [0.1.18] - 2026-09-14

Summary: Changed[1], Fixed[1]

### Fixed

 - fix: skip validation regen on relocated branches

### Changed

 - refactor: dedupe pack/review pre-steps selection

## [0.1.17] - 2026-09-14

Summary: Fixed[5]

### Fixed

 - fix: strip comments, drop flow-mapping parsing
 - fix: correct effective-name detection edge cases
 - fix: run relocated chain last, not customer jobs
 - fix: guard requires-wiring against bad YAML
 - fix: wire requires for post-merge-regen push race

## [0.1.16] - 2026-09-13

Summary: Added[1]

### Added

 - feat: post-merge regen for bot PRs (#328)

## [0.1.15] - 2026-09-12

No notable changes.

## [0.1.14] - 2026-09-12

Summary: Changed[1], Fixed[1]

### Fixed

 - fix: decouple regen from pack/review (#382)

### Changed

 - refactor: trim redundant comment

## [0.1.13] - 2026-09-11

Summary: Added[1], Dependencies[4]

### Added

 - feat: test_generation replaces live_regenerate

### Dependencies

 - Updated dependencies: uuid 1.26.1, toml 1.1.6, console 0.16.6, toml_edit 0.25.15

## [0.1.12] - 2026-09-11

Summary: Added[1], Changed[1], Fixed[5]

### Added

 - feat: toggle-gated live-regenerate validation

### Fixed

 - fix: rename verbose2-4 enum values to vv-vvvv
 - fix: simplify log_level description per review
 - fix: assert clap-verbosity-flag, not hedge it
 - fix: isolate wiring check from the fresh binary
 - fix: explain each log_level enum value's effect

### Changed

 - refactor: split pack_validate_steps helpers

## [0.1.11] - 2026-09-09

Summary: Added[2], Dependencies[2], Fixed[8]

### Added

 - feat: merge -v/-q into one log_level enum param
 - feat: add version pin syntax to cargo_tools

### Fixed

 - fix: also validate enum overrides against values
 - fix: reject unparseable param override values
 - fix: add merge_verbosity opt-out, struct-update
 - fix: coerce integer default, share job_group path
 - fix: coerce param override default by type
 - fix: always exclude --version incl. w/ metavar
 - fix: cover underscore-named flags, tidy comments
 - fix: anchor is_builtin_decl match

### Dependencies

 - Updated dependencies: toml 1.1.5, indexmap 2.14.2

## [0.1.10] - 2026-09-02

Summary: Added[1], Dependencies[4], Fixed[9]

### Added

 - feat: guard job_group order vs https remote

### Fixed

 - fix: adapt orb registration to circleci-cli 1.0
 - fix: extract circleci-cli by name, not --strip
 - fix: capture short_about at parse time
 - fix: remove stale doc comment
 - fix: cap generated step name to a short label
 - fix: fmt error
 - fix: integration tests\n\nIntegration tests need to use binaries that are installed. Previously they\nused gen-orb-mcp which is not longer installed in the ci container.\n Replace with kdeets and gen-changelog which should be more durable.
 - fix: reduce cognitive complexity of step check
 - fix: trim requires_git_auth doc comment

### Dependencies

 - Updated dependencies: uuid 1.26.0, pcu 0.6.34, indexmap 2.14.1

## [0.1.9] - 2026-08-22

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate pcu to 0.6.33

## [0.1.8] - 2026-08-20

Summary: Fixed[2]

### Fixed

 - fix: collect cargo_tools errors, trim comments
 - fix: support crate:binary syntax in cargo_tools

## [0.1.7] - 2026-08-17

Summary: Changed[1], Dependencies[2], Fixed[1]

### Fixed

 - fix: join description with single space (#312)

### Changed

 - refactor: don't push blank into collect_block

### Dependencies

 - Updated dependencies: uuid 1.24.1, pcu 0.6.32

## [0.1.6] - 2026-08-11

No notable changes.

## [0.1.5] - 2026-08-11

Summary: Added[2], Changed[11], Dependencies[4], Fixed[20], Security[1]

### Added

 - feat: record the [orb] settings in the config
 - feat: generate parameters for positionals and short-only options

### Fixed

 - fix: prune orphans at any depth
 - fix: stop update reformatting blank lines it does not own
 - fix: give the staging path a uuid rather than a clock reading
 - fix: write the config atomically
 - fix: stop a colon in a description ending it
 - fix: let joined_commands see a missing line continuation
 - fix: introspect the locally built binary, not the released one
 - fix: stop after-help prose being read as subcommands
 - fix: stop a colon-terminated description ending the Commands: block
 - fix: close four gaps in the gathered [orb] settings
 - fix: keep comments with their own entry and fail loudly on a stale read
 - fix: keep comments when writing gen-circleci-orb.toml
 - fix: split the over-long RUN instructions in the Dockerfile
 - fix: treat an empty config value as missing
 - fix: keep the propagation gate within the Dockerfile line limit
 - fix: stop the propagation gate retrying a build failure
 - fix: reject parameter names a shell cannot use
 - fix: let init gather its required values interactively
 - fix: widen the crates.io propagation gate to ten minutes
 - fix: stop option blocks swallowing later options

### Changed

 - refactor: give apply_patches a WriteMode instead of dry_run
 - refactor: replace write_tree's dry_run bool with WriteMode
 - refactor: extract run_instruction_lines test helper
 - refactor: split render_dockerfile by install method
 - refactor: share the atomic write with the config.yml writers
 - refactor: read the Commands: block as an iterator
 - refactor: split write_tree's decision from its action
 - refactor: split strip_managed's walk from its rules
 - refactor: resolve init's gathered values through shared helpers
 - refactor: split merge_table into dispatch, cleanup and removal
 - refactor: give the crate-wait settings real defaults, not None

### Security

 - chore: depend on pcu without its attest feature

### Dependencies

 - Updated dependencies: toml 1.1.4, thiserror 2.0.20, clap 4.6.6, pcu 0.6.30

## [0.1.4] - 2026-07-27

Summary: Fixed[1]

### Fixed

 - fix: emit unmarked orb pins before managed block

## [0.1.3] - 2026-07-27

Summary: Added[1], Dependencies[4]

### Added

 - feat: add cargo_tools to install tools into executor

### Dependencies

 - Updated dependencies: trycmd 1.2.1, tokio 1.53.1, pcu 0.6.29, clap 4.6.4

## [0.1.2] - 2026-07-20

No notable changes.

## [0.1.1] - 2026-07-19

Summary: Changed[2], Dependencies[3], Fixed[1]

### Fixed

 - fix: pin container version + gate on index lag

### Changed

 - refactor: emit apt-get install one pkg per line
 - refactor: drop orb-release-binary + verify-orb

### Dependencies

 - Updated dependencies: thiserror 2.0.19, serde 1.0.229, anyhow 1.0.104

## [0.1.0] - 2026-07-17

Summary: Dependencies[5]

### Dependencies

 - Updated dependencies: tokio 1.53.0, regex 1.13.1, toml 1.1.3, clap 4.6.2

## [0.0.62] - 2026-07-09

No notable changes.

## [0.0.61] - 2026-07-08

Summary: Added[1]

### Added

 - feat: rust_image override for build binary jobs

## [0.0.60] - 2026-07-06

No notable changes.

## [0.0.59] - 2026-07-06

No notable changes.

## [0.0.58] - 2026-07-06

Summary: Added[1], Fixed[2]

### Added

 - feat: restore the validation wiring check

### Fixed

 - fix: correct orb existence check (exit 255 = not found)
 - fix: install circleci CLI intrinsically, not via a deletable flag

## [0.0.57] - 2026-07-03

Summary: Fixed[1]

### Fixed

 - fix: self-sufficient container builder stage

## [0.0.56] - 2026-07-03

Summary: Fixed[1]

### Fixed

 - fix: never run the wiring check at release

## [0.0.55] - 2026-07-02

Summary: Added[1], Dependencies[4], Fixed[3]

### Added

 - feat: interactive subcommand reservation

### Fixed

 - fix: require [orb], warn on missing [record]
 - fix: config completeness + round-trip stability
 - fix: bump gen-orb-mcp orb default to 0.1.48

### Dependencies

 - Updated dependencies: pcu 0.6.28, console 0.16.4, config 0.15.25, anyhow 1.0.103

## [0.0.54] - 2026-06-30

Summary: Added[1]

### Added

 - feat: cede build_mcp_server to gen-orb-mcp orb

## [0.0.53] - 2026-06-25

Summary: Added[5]

### Added

 - feat: content-matched managed-block strip
 - feat: orb generate job runs update --check (drift alert)
 - feat: add 'update' command to re-sync CI wiring
 - feat: ci_patcher resync mode (replace managed blocks)
 - feat: wrap orb-managed config blocks in markers

## [0.0.52] - 2026-06-24

Summary: Added[1], Changed[1], Fixed[1]

### Added

 - feat: generate --check + orb-release verify gate

### Fixed

 - fix: drop ci-skip marker from regenerate-orb commit

### Changed

 - refactor: push regen early, cancel redundant run

## [0.0.51] - 2026-06-23

Summary: Fixed[1]

### Fixed

 - fix: forward orb boolean flags via when+BASH_ENV

## [0.0.50] - 2026-06-23

Summary: Added[3], Changed[1], Dependencies[1], Fixed[1]

### Added

 - feat: end-of-workflow push job with optional SSH key
 - feat: Model B workspace carrying for auto-record
 - feat: ambient-auth record, drop write_token_env

### Fixed

 - fix: stage repo-relative orb pathspec for auto-record

### Changed

 - refactor: collapse own regenerate/push to one job; image gets ssh tooling

### Dependencies

 - fix(deps): update rust crate pcu to 0.6.27

## [0.0.49] - 2026-06-19

Summary: Added[1], Fixed[1]

### Added

 - feat: config-driven builder image preserves digest

### Fixed

 - fix: persist workspace PATH via BASH_ENV

## [0.0.48] - 2026-06-18

Summary: Added[2], Dependencies[11], Fixed[3], Security[1]

### Added

 - feat: config-driven auto-record
 - feat: suppress config subcommands from orb job generation

### Fixed

 - fix: prune orphaned orb files (#120)
 - fix: RC010 param keys + run sonarcloud on main
 - fix: enum orb param defaults to first value, not empty

### Security

 - feat: generate --record auto-commits regenerated orb

### Dependencies

 - Updated dependencies: pcu 0.6.25, config 0.15.24, toml 1, dialoguer 0.12.0, console 0.16.3, tempfile 3.27.0, regex 1.12.4, indexmap 2.14.0, clap 4.6.1

## [0.0.47] - 2026-06-12

Summary: Added[1]

### Added

 - feat: descriptive command run-step names

## [0.0.46] - 2026-06-11

Summary: Fixed[1]

### Fixed

 - fix: externalize job_group run scripts to includes

## [0.0.45] - 2026-06-05

Summary: Added[1]

### Added

 - feat: composite job_group builder

## [0.0.44] - 2026-06-04

Summary: Added[1]

### Added

 - feat(generate): MCP feature auto-provisions executor build toolchain

## [0.0.43] - 2026-06-04

Summary: Added[1]

### Added

 - feat(generate): persist apt_packages in [orb] config

## [0.0.42] - 2026-06-03

No notable changes.

## [0.0.41] - 2026-06-03

No notable changes.

## [0.0.40] - 2026-06-03

No notable changes.

## [0.0.39] - 2026-06-03

Summary: Added[1]

### Added

 - feat(generate): add InstallMethod::Local for pre-built binary in Docker context

## [0.0.38] - 2026-06-02

Summary: Added[5], Fixed[5]

### Added

 - feat(init): pre-populate dialogue from existing config on re-run
 - feat(generate): read install_method and base_image from [orb] config
 - feat(init): auto-populate orb_path defaults in bootstrap config (closes #83)
 - feat(init): auto-detect push-capable subcommands (closes #81)
 - feat(generate): read binary, namespaces, orb_dir from [orb] config

### Fixed

 - fix(init): skip dialogue prompt when field is explicitly set via CLI flag
 - fix(clippy): use or_default() instead of or_insert_with(Default::default)
 - fix(test): make TTY test conditional on actual terminal state
 - fix(init): skip dialogue when stderr is not a TTY (closes #82)
 - fix(ci): support multiple contexts for build_mcp_server

## [0.0.37] - 2026-05-29

Summary: Added[1], Fixed[2]

### Added

 - feat(config): add [ci] section to persist CI patching values

### Fixed

 - fix(config): persist git_push_subcommands in [orb] section
 - fix(render): generate add-workspace-to-path.sh alongside every orb

## [0.0.36] - 2026-05-29

Summary: Added[1], Fixed[1]

### Added

 - feat(init): interactive dialogue for CI context names

### Fixed

 - fix: orb generation gaps found during regeneration test

## [0.0.35] - 2026-05-29

Summary: Fixed[1]

### Fixed

 - fix: parser, validation workflow, and init flags

## [0.0.34] - 2026-05-28

Summary: Added[7], Changed[1], Fixed[2]

### Added

 - feat(config): add config subcommand for TOML file management
 - feat(init): write bootstrap gen-circleci-orb.toml after generation
 - feat(generate): add --config flag and auto-discover config file
 - feat(generator): add extra_job verbatim YAML generation
 - feat(generator): add job_group composed job generation
 - feat(generator): add config-driven suppression, param overrides, orbs
 - feat(config): add orb_config module with load/save and TOML types

### Fixed

 - fix(config): remove unused SubcommandConfig import
 - fix(config): use or_default() instead of or_insert_with(T::default)

### Changed

 - refactor(render): extract helpers to reduce cognitive complexity

## [0.0.33] - 2026-05-28

No notable changes.

## [0.0.32] - 2026-05-28

Summary: Added[1]

### Added

 - feat: add attach_workspace/workspace_root to generated jobs

## [0.0.31] - 2026-05-27

Summary: Added[1]

### Added

 - feat: add --apt-packages flag to generate

## [0.0.30] - 2026-05-27

Summary: Added[1], Fixed[6]

### Added

 - feat(generate): add --circleci-cli-version flag

### Fixed

 - fix(orb): snake_case all component filenames (RC010)
 - fix(orb): include required params in generated example
 - fix: enforce HTTPS-only for curl in cli-installer
 - fix(generator): use [[ ]] and regenerate orb scripts
 - fix: use orb-tools executor for ensure-orb-registered job
 - fix: replace circleci CLI with GraphQL API in ensure-orb-registered

## [0.0.29] - 2026-05-26

Summary: Added[1]

### Added

 - feat: add ensure-orb-registered CLI subcommand

## [0.0.28] - 2026-05-26

Summary: Fixed[1]

### Fixed

 - fix(ci_patcher): step2 idempotency + replace mcp with build_mcp_server

## [0.0.27] - 2026-05-25

No notable changes.

## [0.0.26] - 2026-05-25

No notable changes.

## [0.0.25] - 2026-05-23

No notable changes.

## [0.0.24] - 2026-05-22

Summary: Added[1]

### Added

 - feat: add git-push-subcommand flag to generate

## [0.0.23] - 2026-05-15

Summary: Added[3], Changed[2], Fixed[1]

### Added

 - feat: move orb-release jobs into the orb (#51)
 - feat: implement --mcp flag in init command
 - feat: tag-triggered orb-release workflow in config.yml

### Fixed

 - fix: use set +e pattern for circleci CLI calls

### Changed

 - refactor: reduce patch_build cognitive complexity
 - refactor: extract push_tag_filters helper

## [0.0.22] - 2026-05-13

Summary: Fixed[1]

### Fixed

 - fix: handle circleci setup exit 255 without burying genuine errors

## [0.0.21] - 2026-05-13

Summary: Fixed[1]

### Fixed

 - fix: correct default docker orb version to 3.0.1

## [0.0.19] - 2026-05-13

Summary: Added[1], Changed[1]

### Added

 - feat: make --release-after-job required in init

### Changed

 - refactor: remove hardcoded release_crate rewire from patch_release

## [0.0.18] - 2026-05-12

Summary: Fixed[1]

### Fixed

 - fix: make ensure-orb-registered idempotent on already-exists error

## [0.0.17] - 2026-05-12

Summary: Fixed[2]

### Fixed

 - fix: normalise binary path to stem in CliDefinition
 - fix(generator): emit env var patterns in generated scripts

## [0.0.16] - 2026-05-07

No notable changes.

## [0.0.15] - 2026-05-07

No notable changes.

## [0.0.14] - 2026-05-07

No notable changes.

## [0.0.13] - 2026-05-06

No notable changes.

## [0.0.12] - 2026-05-06

Summary: Fixed[2]

### Fixed

 - fix: rename restricted command params with subcommand prefix
 - fix: skip restricted command params; sort apt packages

## [0.0.11] - 2026-05-05

Summary: Added[1], Fixed[2]

### Added

 - feat(generate): auto-detect source_url from git remote origin

### Fixed

 - fix(dockerfile): add circleci user and project workdir
 - fix(dockerfile): use multi-stage build to eliminate curl|bash and GLIBC mismatch

## [0.0.10] - 2026-05-05

Summary: Added[4], Changed[2], Fixed[1]

### Added

 - feat(init): per-namespace orb visibility control
 - feat(init): add --private flag for orb visibility
 - feat(ci_patcher): support multiple orb namespaces
 - feat: rewire release_crate to require orb publish

### Fixed

 - fix(ci): update regenerate-orb to use --orb-namespace; genericise docs

### Changed

 - refactor(generate): rename --namespace to --orb-namespace
 - refactor(init): replace --namespace/--private-namespace with explicit --public-orb-namespace / --private-orb-namespace flags

## [0.0.9] - 2026-05-05

Summary: Fixed[12]

### Fixed

 - fix: run circleci setup before orb info/create
 - fix: use CIRCLE_TOKEN not CIRCLECI_TOKEN for CLI auth
 - fix: export CIRCLECI_CLI_TOKEN from CIRCLECI_TOKEN
 - fix: drop CIRCLECI_API_TOKEN export in ensure-orb job
 - fix: use separate job for orb registration
 - fix: ensure orb is registered before publishing
 - fix: add v prefix to CIRCLE_TAG for orb-tools/publish
 - fix(ci_patcher): correct release chain ordering
 - fix: use docker context (not docker-hub)
 - fix: use docker-hub context for Docker push
 - fix: use DOCKERHUB_USERNAME/PASSWORD with --password-stdin
 - fix: derive Docker version from git tags, not CIRCLE_TAG

## [0.0.8] - 2026-05-01

Summary: Added[1], Fixed[7]

### Added

 - feat: self-generate orb and fix help parser bugs

### Fixed

 - fix: add vcs_type: github to orb-tools/publish
 - fix: correct circleci/docker orb version to 3.0.1
 - fix: orb-tools review compliance (RC001/003/006/009)
 - fix: add git to Dockerfile; use rust:latest for bootstrap
 - fix: create jobs section in release.yml when missing; wire own CI
 - fix: use rust:latest and gen-circleci-orb image in generated CI
 - fix: bootstrap cargo-binstall before installing gen-circleci-orb

## [0.0.7] - 2026-05-01

Summary: Fixed[1]

### Fixed

 - fix: use cargo-binstall binary in regenerate-orb job

## [0.0.6] - 2026-05-01

Summary: Changed[1], Fixed[4]

### Fixed

 - fix: skip reserved CircleCI job parameter names
 - fix: use debian:12-slim for regenerate-orb job
 - fix: export cargo bin to PATH after binstall bootstrap
 - fix: use cimg/base:stable + binstall bootstrap in regenerate-orb

### Changed

 - refactor: build binary from source for orb regeneration

## [0.0.5] - 2026-04-30

Summary: Fixed[1]

### Fixed

 - fix(parser): don't exclude --version flags with a <VALUE> metavar

## [0.0.4] - 2026-04-29

Summary: Fixed[2]

### Fixed

 - fix(render): supply defaults for optional params without CLI default
 - fix(parser): use Usage line to detect required params

## [0.0.3] - 2026-04-29

Summary: Changed[1], Fixed[1]

### Fixed

 - fix(dockerfile): use debian:12-slim and bootstrap cargo-binstall correctly

### Changed

 - refactor: extract DEFAULT_BASE_IMAGE constant to single definition

## [0.0.2] - 2026-04-28

Summary: Added[1]

### Added

 - feat(init): add --docker-namespace for container image registry org

## [0.0.1] - 2026-04-28

Summary: Added[2], Fixed[2]

### Added

 - feat: isolate orb source in dedicated subdirectory
 - feat: implement gen-circleci-orb MVP (generate + init)

### Fixed

 - fix(ci_patcher): use correct orb-tools@12 API (snake_case params, review job)
 - fix(test): update integration test paths for orb subdirectory

## [0.0.0] - 2026-04-16

No notable changes.

[0.2.9]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.8...gen-circleci-orb-v0.2.9
[0.2.8]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.7...gen-circleci-orb-v0.2.8
[0.2.7]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.6...gen-circleci-orb-v0.2.7
[0.2.6]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.5...gen-circleci-orb-v0.2.6
[0.2.5]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.4...gen-circleci-orb-v0.2.5
[0.2.4]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.3...gen-circleci-orb-v0.2.4
[0.2.3]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.2...gen-circleci-orb-v0.2.3
[0.2.2]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.1...gen-circleci-orb-v0.2.2
[0.2.1]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.2.0...gen-circleci-orb-v0.2.1
[0.2.0]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.28...gen-circleci-orb-v0.2.0
[0.1.28]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.27...gen-circleci-orb-v0.1.28
[0.1.27]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.26...gen-circleci-orb-v0.1.27
[0.1.26]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.25...gen-circleci-orb-v0.1.26
[0.1.25]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.24...gen-circleci-orb-v0.1.25
[0.1.24]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.23...gen-circleci-orb-v0.1.24
[0.1.23]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.22...gen-circleci-orb-v0.1.23
[0.1.22]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.21...gen-circleci-orb-v0.1.22
[0.1.21]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.20...gen-circleci-orb-v0.1.21
[0.1.20]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.19...gen-circleci-orb-v0.1.20
[0.1.19]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.18...gen-circleci-orb-v0.1.19
[0.1.18]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.17...gen-circleci-orb-v0.1.18
[0.1.17]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.16...gen-circleci-orb-v0.1.17
[0.1.16]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.15...gen-circleci-orb-v0.1.16
[0.1.15]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.14...gen-circleci-orb-v0.1.15
[0.1.14]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.13...gen-circleci-orb-v0.1.14
[0.1.13]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.12...gen-circleci-orb-v0.1.13
[0.1.12]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.11...gen-circleci-orb-v0.1.12
[0.1.11]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.10...gen-circleci-orb-v0.1.11
[0.1.10]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.9...gen-circleci-orb-v0.1.10
[0.1.9]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.8...gen-circleci-orb-v0.1.9
[0.1.8]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.7...gen-circleci-orb-v0.1.8
[0.1.7]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.6...gen-circleci-orb-v0.1.7
[0.1.6]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.5...gen-circleci-orb-v0.1.6
[0.1.5]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.4...gen-circleci-orb-v0.1.5
[0.1.4]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.3...gen-circleci-orb-v0.1.4
[0.1.3]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.2...gen-circleci-orb-v0.1.3
[0.1.2]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.1...gen-circleci-orb-v0.1.2
[0.1.1]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.1.0...gen-circleci-orb-v0.1.1
[0.1.0]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.62...gen-circleci-orb-v0.1.0
[0.0.62]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.61...gen-circleci-orb-v0.0.62
[0.0.61]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.60...gen-circleci-orb-v0.0.61
[0.0.60]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.59...gen-circleci-orb-v0.0.60
[0.0.59]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.58...gen-circleci-orb-v0.0.59
[0.0.58]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.57...gen-circleci-orb-v0.0.58
[0.0.57]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.56...gen-circleci-orb-v0.0.57
[0.0.56]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.55...gen-circleci-orb-v0.0.56
[0.0.55]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.54...gen-circleci-orb-v0.0.55
[0.0.54]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.53...gen-circleci-orb-v0.0.54
[0.0.53]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.52...gen-circleci-orb-v0.0.53
[0.0.52]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.51...gen-circleci-orb-v0.0.52
[0.0.51]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.50...gen-circleci-orb-v0.0.51
[0.0.50]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.49...gen-circleci-orb-v0.0.50
[0.0.49]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.48...gen-circleci-orb-v0.0.49
[0.0.48]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.47...gen-circleci-orb-v0.0.48
[0.0.47]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.46...gen-circleci-orb-v0.0.47
[0.0.46]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.45...gen-circleci-orb-v0.0.46
[0.0.45]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.44...gen-circleci-orb-v0.0.45
[0.0.44]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.43...gen-circleci-orb-v0.0.44
[0.0.43]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.42...gen-circleci-orb-v0.0.43
[0.0.42]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.41...gen-circleci-orb-v0.0.42
[0.0.41]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.40...gen-circleci-orb-v0.0.41
[0.0.40]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.39...gen-circleci-orb-v0.0.40
[0.0.39]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.38...gen-circleci-orb-v0.0.39
[0.0.38]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.37...gen-circleci-orb-v0.0.38
[0.0.37]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.36...gen-circleci-orb-v0.0.37
[0.0.36]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.35...gen-circleci-orb-v0.0.36
[0.0.35]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.34...gen-circleci-orb-v0.0.35
[0.0.34]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.33...gen-circleci-orb-v0.0.34
[0.0.33]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.32...gen-circleci-orb-v0.0.33
[0.0.32]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.31...gen-circleci-orb-v0.0.32
[0.0.31]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.30...gen-circleci-orb-v0.0.31
[0.0.30]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.29...gen-circleci-orb-v0.0.30
[0.0.29]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.28...gen-circleci-orb-v0.0.29
[0.0.28]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.27...gen-circleci-orb-v0.0.28
[0.0.27]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.26...gen-circleci-orb-v0.0.27
[0.0.26]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.25...gen-circleci-orb-v0.0.26
[0.0.25]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.24...gen-circleci-orb-v0.0.25
[0.0.24]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.23...gen-circleci-orb-v0.0.24
[0.0.23]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.22...gen-circleci-orb-v0.0.23
[0.0.22]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.21...gen-circleci-orb-v0.0.22
[0.0.21]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.19...gen-circleci-orb-v0.0.21
[0.0.19]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.18...gen-circleci-orb-v0.0.19
[0.0.18]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.17...gen-circleci-orb-v0.0.18
[0.0.17]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.16...gen-circleci-orb-v0.0.17
[0.0.16]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.15...gen-circleci-orb-v0.0.16
[0.0.15]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.14...gen-circleci-orb-v0.0.15
[0.0.14]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.13...gen-circleci-orb-v0.0.14
[0.0.13]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.12...gen-circleci-orb-v0.0.13
[0.0.12]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.11...gen-circleci-orb-v0.0.12
[0.0.11]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.10...gen-circleci-orb-v0.0.11
[0.0.10]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.9...gen-circleci-orb-v0.0.10
[0.0.9]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.8...gen-circleci-orb-v0.0.9
[0.0.8]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.7...gen-circleci-orb-v0.0.8
[0.0.7]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.6...gen-circleci-orb-v0.0.7
[0.0.6]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.5...gen-circleci-orb-v0.0.6
[0.0.5]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.4...gen-circleci-orb-v0.0.5
[0.0.4]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.3...gen-circleci-orb-v0.0.4
[0.0.3]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.2...gen-circleci-orb-v0.0.3
[0.0.2]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.1...gen-circleci-orb-v0.0.2
[0.0.1]: https://github.com/jerus-org/gen-circleci-orb/compare/gen-circleci-orb-v0.0.0...gen-circleci-orb-v0.0.1
[0.0.0]: https://github.com/jerus-org/gen-circleci-orb/releases/tag/gen-circleci-orb-v0.0.0

