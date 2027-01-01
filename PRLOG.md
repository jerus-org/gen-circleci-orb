# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- name the orb apart from the binary(pr [#602])

## [0.2.9] - 2026-12-31

### Changed

- docs-rewrite user-guide release wiring(pr [#583])
- docs-fix dead link in crate_wait_attempts doc(pr [#588])

### Fixed

- skip excluded jobs in example.yml(pr [#584])
- deps: update rust crate pcu to 0.7.1(pr [#600])
- deps: update rust:1-slim-trixie docker digest to 80ef3a3(pr [#590])
- deps: update dependency gen-circleci-orb to v0.2.8(pr [#591])
- deps: update dependency toolkit to v8.1.4(pr [#592])
- deps: update rust crate serde to 1.0.230(pr [#593])
- deps: update rust crate thiserror to 2.0.28(pr [#594])
- deps: update rust crate tokio to 1.55.1(pr [#595])
- deps: update rust crate uuid to 1.30.1(pr [#596])

## [0.2.8] - 2026-12-17

### Added

- add [orb] package for multi-binary crates(pr [#577])

### Changed

- docs-add CLAUDE.md with commit and PR rules(pr [#555])
- chore-allow-list Renovate in pcu.toml(pr [#556])
- docs-replace CLAUDE.md with thin template(pr [#559])
- chore-update the pcu.toml comment(pr [#560])

### Fixed

- deps: lock file maintenance(pr [#541])
- deps: pass the security audit again(pr [#554])
- deps: update dependency toolkit to v8.1.0(pr [#552])
- deps: update rust:1-slim-trixie docker digest to 3b199fd(pr [#542])
- deps: update dependency gen-circleci-orb to v0.2.7(pr [#543])
- deps: update rust crate anyhow to 1.0.105(pr [#544])
- deps: update rust crate clap to 4.6.9(pr [#545])
- deps: update rust crate pcu to 0.6.42(pr [#546])
- deps: update rust crate regex to 1.13.2(pr [#547])
- deps: update rust crate toml to 1.2.2(pr [#548])
- deps: update rust crate toml_edit to 0.25.20(pr [#549])
- deps: update rust crate uuid to 1.29.3(pr [#550])
- deps: update dependency circleci-public/circleci-cli to v1.18.0(pr [#551])
- deps: update rust crate rstest to 0.29.0(pr [#553])
- deps: lock file maintenance(pr [#557])
- deps: lock file maintenance(pr [#561])
- deps: update dependency toolkit to v8.1.1(pr [#558])
- deps: update rust crate pcu to 0.7.0(pr [#572])
- deps: update rust:1-slim-trixie docker digest to 391b75c(pr [#562])
- deps: update rust crate clap to 4.6.10(pr [#563])
- deps: update rust crate console to 0.16.8(pr [#564])
- deps: update rust crate dialoguer to 0.12.1(pr [#565])
- deps: update rust crate indexmap to 2.15.0(pr [#566])
- deps: update rust crate rstest to 0.29.1(pr [#567])
- deps: update rust crate tokio to 1.54.2(pr [#568])
- deps: update rust crate toml to 1.2.3(pr [#569])
- deps: update rust crate toml_edit to 0.25.21(pr [#570])
- deps: update dependency circleci-public/circleci-cli to v1.23.0(pr [#571])
- deps: lock file maintenance(pr [#581])
- deps: update rust crate toml_edit to 0.25.22(pr [#578])
- deps: update tracing packages(pr [#579])
- deps: update rust crate similar to 3.3.0(pr [#580])

## [0.2.7] - 2026-11-04

### Added

- arguments and a condition on built-in steps(pr [#534])
- back off the crates.io propagation wait and explain a timeout(pr [#535])

### Fixed

- deps: update dependency circleci-public/circleci-cli to v1.11.0(pr [#524])
- deps: update rust:1-slim-trixie docker digest to aab4239(pr [#521])
- deps: update dependency gen-circleci-orb to v0.2.6(pr [#522])
- deps: update rust crate pcu to 0.6.40(pr [#523])
- deps: update rust crate uuid to 1.29.0(pr [#525])
- deps: lock file maintenance(pr [#532])
- deps: update rust:1-slim-trixie docker digest to b8e062b(pr [#528])
- deps: update dependency gen-orb-mcp to v0.2.6(pr [#529])
- deps: update rust crate similar to 3.2.1(pr [#530])
- deps: update dependency circleci-public/circleci-cli to v1.13.0(pr [#531])
- orb: a fork build checks the committed orb and keeps its checkout key(pr [#538])

## [0.2.6] - 2026-10-22

### Added

- reject unknown keys in rich-mode job_group tables(pr [#505])
- flag retired and unknown config keys(pr [#514])
- require every option of a rich job_group command to be addressed(pr [#515])
- let a custom run step set when(pr [#516])
- retire the unused [ci] release_after_job(pr [#517])

### Fixed

- deps: lock file maintenance(pr [#500])
- deps: update dependency gen-circleci-orb to v0.2.5(pr [#499])
- deps: bump rustls and ignore unmaintained unsafe-libyaml(pr [#508])
- deps: lock file maintenance(pr [#506])
- msrv: raise declared rust-version to 1.91 and verify it in CI(pr [#504])
- deps: update rust:1-slim-trixie docker digest to 4df2ae8(pr [#509])
- deps: update rust crate pcu to 0.6.39(pr [#510])
- deps: update rust crate tokio to 1.54.0(pr [#511])
- deps: update dependency circleci-public/circleci-cli to v1.7.0(pr [#512])
- deps: update rust crate rstest to 0.28.0(pr [#513])
- deps: lock file maintenance(pr [#519])
- update: create the post-merge file already in its resynced form(pr [#518])

## [0.2.5] - 2026-10-11

### Added

- add rustup_components to bake rustup components into the executor(pr [#491])

### Changed

- docs-update roadmap status to 0.2.x(pr [#488])

### Fixed

- deps: update dependency gen-circleci-orb to v0.2.4(pr [#477])
- deps: update rust crate tokio to 1.53.2(pr [#486])
- deps: lock file maintenance(pr [#487])
- deps: lock file maintenance(pr [#489])
- deps: lock file maintenance(pr [#497])
- deps: update rust:1-slim-trixie docker digest to 2752b33(pr [#492])
- deps: update rust crate toml to 1.1.8(pr [#493])
- deps: update rust crate toml_edit to 0.25.17(pr [#494])
- deps: update dependency circleci-public/circleci-cli to v1.5.0(pr [#495])
- deps: update rust crate uuid to 1.28.0(pr [#496])
- ci: always generate on skip-pattern branches; defer only testing(pr [#498])

## [0.2.4] - 2026-10-03

### Changed

- docs-add #473 binary-build reuse to the roadmap(pr [#482])
- ci-use the container's pcu for releases; pin gen-circleci-orb 0.2.3(pr [#483])

### Fixed

- deps: update dependency toolkit to v8.0.2(pr [#478])
- deps: update rust:1-slim-trixie docker digest to 70d3b1a(pr [#475])
- deps: update dependency circleci-public/circleci-cli to v1.0.51932(pr [#476])
- deps: update rust crate pcu to 0.6.38(pr [#479])
- deps: update dependency orb-tools to v12.5.0(pr [#480])
- deps: lock file maintenance(pr [#481])
- deps: update rust crate uuid to 1.27.0(pr [#484])
- deps: update dependency toolkit to v8.0.3(pr [#485])

## [0.2.3] - 2026-10-02

### Fixed

- release and post-merge re-syncs strip only their own jobs(pr [#474])

## [0.2.2] - 2026-10-02

### Changed

- ci-adopt the check-only post-merge chain and release gate(pr [#471])

### Fixed

- include the target_branch switch from a script(pr [#472])

## [0.2.1] - 2026-10-02

### Fixed

- pin the orb in release.yml; no guard when every branch qualifies(pr [#470])

## [0.2.0] - 2026-10-01

### Added

- BREAKING: check-only post-merge chain, release gate(pr [#465])

### Changed

- chore-regenerate orb source missed post-merge(pr [#464])
- ci-install latest pcu for the crate release(pr [#469])

### Fixed

- deps: update rust:1-slim-trixie docker digest to 4cd8294(pr [#459])
- deps: update dependency circleci-public/circleci-cli to v1.0.51648(pr [#460])
- deps: update dependency gen-circleci-orb to v0.1.28(pr [#461])
- release gate verifies, never edits approval(pr [#468])
- deps: update rust crate config to 0.15.27(pr [#466])
- deps: update rust crate pcu to 0.6.37(pr [#467])

## [0.1.28] - 2026-09-29

### Fixed

- example pin, enum job_group params, group defaults, first-update stability(pr [#458])

## [0.1.27] - 2026-09-25

### Fixed

- harden workspace_sourced blank/leak handling(pr [#455])

## [0.1.26] - 2026-09-25

### Added

- workspace-sourced job parameters(pr [#454])

### Fixed

- deps: update rust crate thiserror to 2.0.21(pr [#453])
- deps: update dependency circleci-public/circleci-cli to v1.0.51305(pr [#450])
- deps: update dependency gen-circleci-orb to v0.1.25(pr [#451])
- deps: update rust crate pcu to 0.6.36(pr [#452])

## [0.1.25] - 2026-09-22

### Added

- give --check argument errors remedy detail(pr [#442])

### Fixed

- deps: lock file maintenance(pr [#441])
- deps: update rust:1-slim-trixie docker digest to f47a8de(pr [#444])
- deps: update dependency circleci-public/circleci-cli to v1.0.50849(pr [#445])
- deps: update dependency gen-circleci-orb to v0.1.24(pr [#446])
- deps: update dependency gen-orb-mcp to v0.2.5(pr [#447])
- deps: update rust crate config to 0.15.26(pr [#448])

## [0.1.24] - 2026-09-21

### Added

- report all update --check problems at once(pr [#439])

## [0.1.23] - 2026-09-21

### Added

- validate orb job arguments in all CI files(pr [#438])

## [0.1.22] - 2026-09-20

### Added

- generalize the hardcoded check-only step pattern(pr [#427])
- differentiate short/long CLI help(pr [#428])
- init interactively sets up [post_merge_regen](pr [#430])

### Changed

- refactor-bind job group keys in one table(pr [#434])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.21(pr [#406])
- deps: update dependency circleci-public/circleci-cli to v1.0.50624(pr [#420])
- resolve renamed param-key collisions (#412)(pr [#421])
- rename restricted params in job groups (#413)(pr [#424])
- qualify param-override lookups for colliding subcommands(pr [#426])
- deps: update dependency toolkit to v8(pr [#429])
- resolve restricted params in job groups(pr [#431])
- key orb_name lookups by effective name(pr [#432])
- never share same-named job group options(pr [#433])
- key short_param by the effective name(pr [#436])

## [0.1.21] - 2026-09-16

### Changed

- chore-resync CI wiring to 0.1.20(pr [#408])

### Fixed

- use a real diff for drift summary(pr [#409])
- rename restricted params in jobs (#369)(pr [#411])
- deps: update rust crate rstest to 0.27.0(pr [#407])
- prefix generated env vars with GCO_ (#370)(pr [#415])
- nested subcommand support beyond depth 1(pr [#417])
- reject ambiguous subcommand names (#358)(pr [#416])

## [0.1.20] - 2026-09-15

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.19(pr [#404])
- defer rebase-label until after regen push(pr [#405])

## [0.1.19] - 2026-09-15

### Added

- cut over to post-merge regen (#328)(pr [#396])
- explicit [post_merge_regen].requires config(pr [#403])

### Changed

- test-sweep in pretty_assertions for test diffs(pr [#401])
- test-address remaining test-quality findings(pr [#402])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.18(pr [#398])
- deps: update rust crate clap to 4.6.7(pr [#399])
- deps: lock file maintenance(pr [#400])

## [0.1.18] - 2026-09-14

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.17(pr [#395])
- skip validation regen on relocated branches(pr [#397])

## [0.1.17] - 2026-09-14

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.16(pr [#393])
- post-merge-regen push race(pr [#394])

## [0.1.16] - 2026-09-13

### Added

- post-merge regen for bot PRs (#328)(pr [#392])

### Changed

- chore-cut over to test_generation false (#382)(pr [#390])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.15(pr [#389])

## [0.1.15] - 2026-09-12

### Changed

- chore-add ci-skip marker to release commit(pr [#388])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.14(pr [#387])

## [0.1.14] - 2026-09-12

### Changed

- chore-cut over own CI to test_generation = false (#367 4/4)(pr [#381])
- revert-test_generation=true stopgap (#382)(pr [#383])
- perf-build-binary uses debug profile (#384)(pr [#386])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.13(pr [#380])
- decouple regen from pack/review (#382)(pr [#385])

## [0.1.13] - 2026-09-11

### Added

- test_generation replaces live_regenerate (#367 PR 3/4)(pr [#379])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.12(pr [#373])
- deps: update rust crate toml_edit to 0.25.15(pr [#376])
- deps: update rust crate console to 0.16.6(pr [#374])
- deps: update rust crate toml to 1.1.6(pr [#375])
- deps: update rust crate uuid to 1.26.1(pr [#377])

## [0.1.12] - 2026-09-11

### Added

- toggle-gated live-regenerate validation (#367 PR 2/3)(pr [#372])

### Changed

- test-trycmd fixture for update wiring resync (#367)(pr [#368])
- test-fixture-cli generate coverage (#367 PR 1/3)(pr [#371])

### Fixed

- log_level enum description + isolate CI wiring check(pr [#365])

## [0.1.11] - 2026-09-09

### Added

- add version pin syntax to cargo_tools(pr [#352])
- merge -v/-q into one log_level enum param(pr [#357])

### Changed

- chore-address 4 open SonarQube findings(pr [#360])

### Fixed

- deps: lock file maintenance(pr [#351])
- run idiomatic_rust on main for sonarcloud(pr [#353])
- anchor is_builtin_decl match(pr [#354])
- coerce param override default by type(pr [#356])
- reject unparseable param override values(pr [#359])
- deps: update rust:1-slim-trixie docker digest to bce1476(pr [#361])
- deps: update rust crate indexmap to 2.14.2(pr [#362])
- deps: update rust crate toml to 1.1.5(pr [#363])
- deps: lock file maintenance(pr [#364])

## [0.1.10] - 2026-09-02

### Added

- guard job_group step order vs https remote(pr [#329])

### Fixed

- deps: update jerusdp/ci-rust:rolling-6mo docker digest to b48a099(pr [#330])
- deps: update dependency gen-orb-mcp to v0.2.3(pr [#332])
- deps: update dependency toolkit to v7.3.0(pr [#333])
- deps: update rust crate uuid to 1.25.0(pr [#334])
- deps: lock file maintenance(pr [#335])
- cap generated step name to a short label(pr [#338])
- deps: lock file maintenance(pr [#344])
- deps: update pinned containers(pr [#339])
- deps: update rust crate indexmap to 2.14.1(pr [#340])
- deps: update rust crate pcu to 0.6.34(pr [#341])
- deps: update rust crate uuid to 1.26.0(pr [#342])
- deps: update dependency toolkit to v7.4.0(pr [#343])
- adapt to circleci-cli 1.0 install and command surface(pr [#345])

## [0.1.9] - 2026-08-22

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.8(pr [#323])
- deps: update pinned containers(pr [#322])
- deps: update rust crate pcu to 0.6.33(pr [#324])
- deps: update dependency toolkit to v7.2.0(pr [#325])
- deps: lock file maintenance(pr [#327])

## [0.1.8] - 2026-08-20

### Fixed

- deps: lock file maintenance(pr [#318])
- support crate:binary syntax in cargo_tools(pr [#320])

## [0.1.7] - 2026-08-17

### Fixed

- deps: update rust crate pcu to 0.6.32(pr [#315])
- deps: update rust:1-slim-trixie docker digest to 8e8cf8f(pr [#316])
- deps: update rust crate uuid to 1.24.1(pr [#317])
- doubled space when joining a parameter's blank-line-split description(pr [#313])

## [0.1.6] - 2026-08-11

### Changed

- Revert "fix(deps): update dependency circleci-public/circleci-cli to v1"(pr [#309])

## [0.1.5] - 2026-08-11

### Added

- generate parameters for positionals and short-only options(pr [#244])
- record the [orb] settings in the config(pr [#272])

### Changed

- docs-escape [orb] and metavars in doc comments(pr [#259])
- chore-depend on pcu without its attest feature(pr [#261])
- refactor-resolve init's gathered values through shared helpers(pr [#270])
- refactor-split strip_managed's walk from its rules(pr [#274])
- refactor-split write_tree's decision from its action(pr [#277])
- chore-idiomatic rust result to sonarcloud(pr [#303])
- refactor-split render_dockerfile by install method(pr [#302])
- refactor-extract run_instruction_lines test helper(pr [#304])
- refactor-replace write_tree's dry_run bool with WriteMode(pr [#306])
- refactor-give apply_patches a WriteMode instead of dry_run(pr [#308])

### Fixed

- deps: update dependency gen-circleci-orb to v0.1.4(pr [#238])
- deps: lock file maintenance(pr [#237])
- deps: update rust crate pcu to 0.6.30(pr [#239])
- stop option blocks swallowing later options(pr [#243])
- deps: lock file maintenance(pr [#247])
- widen the crates.io propagation gate to ten minutes(pr [#245])
- let init gather its required values interactively(pr [#246])
- split the over-long RUN instructions in the Dockerfile(pr [#263])
- keep comments when writing gen-circleci-orb.toml(pr [#264])
- stop a colon-terminated description truncating the Commands: block(pr [#279])
- introspect the locally built binary, not the released one(pr [#283])
- let joined_commands see a missing line continuation(pr [#285])
- stop a colon in a description ending it(pr [#286])
- write the config atomically(pr [#288])
- stop sonar clippy sensor OOM on audit_env(pr [#289])
- stop update reformatting blank lines it does not own(pr [#291])
- prune orphans at any depth(pr [#293])
- deps: update rust crate clap to 4.6.6(pr [#295])
- deps: update pinned containers(pr [#294])
- deps: update rust crate thiserror to 2.0.20(pr [#296])
- deps: update rust crate toml to 1.1.4(pr [#297])
- deps: update dependency orb-tools to v12.5.0(pr [#298])
- deps: update dependency circleci-public/circleci-cli to v1(pr [#299])
- deps: lock file maintenance(pr [#300])
- deps: update dependency toolkit to v7.1.0(pr [#301])
- deps: lock file maintenance(pr [#307])

## [0.1.4] - 2026-07-27

### Changed

- chore-bump self-pin to gen-circleci-orb 0.1.3(pr [#235])

### Fixed

- emit unmarked orb pins before the managed block(pr [#234])

## [0.1.3] - 2026-07-27

### Added

- add cargo_tools to install tools into the executor(pr [#229])

### Changed

- ci-re-sync orb self-pin to 0.1.2(pr [#212])
- docs-add contributing, governance & templates(pr [#211])
- docs-add security policy & assurance case(pr [#213])
- docs-add CHANGELOG.md and activate generation(pr [#214])
- docs-add roadmap, architecture & root readme(pr [#215])
- chore-strengthen clippy, llvm-cov, cargo-deny(pr [#216])
- chore-add third-party license notices(pr [#217])
- docs-document release signing & fix binstall pubkey(pr [#218])
- docs-add LICENSES dir for badge license detection(pr [#220])
- docs-add OpenSSF criterion-to-evidence answer sheet(pr [#219])

### Fixed

- deps: update pinned containers(pr [#221])
- deps: update rust crate clap to 4.6.4(pr [#222])
- deps: update rust crate pcu to 0.6.29(pr [#223])
- deps: update rust crate tokio to 1.53.1(pr [#224])
- deps: update rust crate trycmd to 1.2.1(pr [#225])
- deps: update dependency gen-orb-mcp to v0.2.2(pr [#230])
- deps: update dependency toolkit to v7(pr [#231])
- deps: lock file maintenance(pr [#232])

## [0.1.2] - 2026-07-20

### Fixed

- remove orphaned cp + bump self orb pin to 0.1.1(pr [#210])

## [0.1.1] - 2026-07-19

### Changed

- refactor-drop redundant orb-release-binary + verify-orb jobs(pr [#203])
- refactor-emit apt-get install list one package per line (S7020)(pr [#204])

### Fixed

- deps: update rust crate anyhow to 1.0.104(pr [#205])
- deps: update dependency toolkit to v6.6.2(pr [#209])
- deps: update rust crate serde to 1.0.229(pr [#206])
- deps: update rust crate thiserror to 2.0.19(pr [#207])
- deps: update dependency gen-orb-mcp to v0.2.0(pr [#208])
- pin container version + gate on crates.io index lag(pr [#202])

## [0.1.0] - 2026-07-17

### Added

- explicit resource_class on custom orb build jobs(pr [#188])

### Changed

- chore-inherit renovate pin managers from shared config(pr [#197])
- docs-user documentation for v0.1.0(pr [#199])

### Fixed

- unblock CI — yanked spin + stale orb self-pin(pr [#190])
- deps: update dependency toolkit to v6.6.1(pr [#191])
- deps: lock file maintenance(pr [#189])
- deps: update rust crate clap to 4.6.2(pr [#193])
- deps: update rust crate regex to 1.13.1(pr [#196])
- deps: update rust crate tokio to 1.52.4(pr [#194])
- deps: update rust crate toml to 1.1.3(pr [#195])
- deps: update pinned containers(pr [#192])
- deps: update rust crate tokio to 1.53.0(pr [#198])

## [0.0.62] - 2026-07-09

### Fixed

- deps: update dependency gen-circleci-orb to v0.0.61(pr [#185])
- deps: lock file maintenance(pr [#186])
- deps: update dependency gen-orb-mcp to v0.1.51(pr [#187])

## [0.0.61] - 2026-07-08

### Added

- rust_image override for build binary jobs(pr [#184])

### Changed

- chore-bump self-orb pin to 0.0.60 (activates CLI smoke gate)(pr [#180])

### Fixed

- deps: bump crossbeam-epoch to 0.9.20 (RUSTSEC-2026-0204)(pr [#181])
- deps: update dependency toolkit to v6.5.1(pr [#183])
- deps: lock file maintenance(pr [#182])

## [0.0.60] - 2026-07-06

### Fixed

- bump self-orb pin to 0.0.59 (CLI-equipped container)(pr [#178])
- fail release if built container's circleci CLI is broken(pr [#179])

## [0.0.58] - 2026-07-06

### Added

- restore the validation wiring check(pr [#173])

### Fixed

- deps: pin rust docker tag to 31ee7fc(pr [#169])
- deps: update dependency gen-circleci-orb to v0.0.57(pr [#170])
- deps: pin rust docker tag to 31ee7fc(pr [#171])
- pin runtime base image digest in config(pr [#174])
- install circleci CLI intrinsically, not via a deletable flag(pr [#175])
- correct orb existence check (exit 255 = not found)(pr [#176])

## [0.0.57] - 2026-07-03

### Fixed

- self-sufficient container builder stage (deps + --locked)(pr [#168])

## [0.0.56] - 2026-07-03

### Fixed

- never run the wiring check at release (unblock orb publish)(pr [#167])

## [0.0.55] - 2026-07-02

### Added

- interactive subcommand reservation (full exclusion)(pr [#159])

### Changed

- chore-retire build_mcp_server wrapper(pr [#152])
- chore-self-host CI via orb-release workflow(pr [#154])
- chore-suppress the interactive init CI job(pr [#158])

### Fixed

- bump gen-orb-mcp orb default to 0.1.48(pr [#151])
- gen-circleci-orb.toml completeness + orb-release round-trip stability (#155)(pr [#156])
- require [orb] section, warn on missing [record] (config-completeness, #155)(pr [#157])
- deps: update dependency toolkit to v6.5.0(pr [#160])
- deps: update rust:1-slim-trixie docker digest to 31ee7fc(pr [#161])
- deps: update dependency gen-orb-mcp to v0.1.49(pr [#162])
- deps: update rust crate anyhow to 1.0.103(pr [#163])
- deps: update rust crate config to 0.15.25(pr [#164])
- deps: update rust crate console to 0.16.4(pr [#165])
- deps: update rust crate pcu to 0.6.28(pr [#166])

## [0.0.54] - 2026-06-30

### Added

- cede build_mcp_server to gen-orb-mcp orb (Stage 3)(pr [#150])

### Fixed

- deps: bump anyhow to 1.0.103 (RUSTSEC-2026-0190)(pr [#149])

## [0.0.53] - 2026-06-25

### Added

- add 'update' command to re-sync consumer CI wiring(pr [#146])

## [0.0.52] - 2026-06-24

### Added

- generate --check + orb-release verify gate(pr [#145])

### Fixed

- deps: update dependency gen-circleci-orb to v0.0.51(pr [#144])

## [0.0.51] - 2026-06-23

### Changed

- revert-roll back partial 0.0.51 release(pr [#143])

### Fixed

- forward orb boolean flags via when+BASH_ENV(pr [#142])

## [0.0.50] - 2026-06-23

### Added

- ambient-auth record, drop write_token_env(pr [#135])
- Model B workspace carrying for auto-record(pr [#136])
- end-of-workflow push job with optional SSH key(pr [#137])

### Fixed

- stage repo-relative orb pathspec for auto-record(pr [#134])
- deps: bump quinn-proto for RUSTSEC-2026-0185(pr [#141])
- deps: update pinned containers(pr [#138])
- deps: update dependency gen-circleci-orb to v0.0.49(pr [#139])
- deps: update rust crate pcu to 0.6.27(pr [#140])

## [0.0.49] - 2026-06-19

### Added

- config-driven builder image preserves digest(pr [#133])

### Fixed

- persist workspace PATH via BASH_ENV(pr [#132])

## [0.0.48] - 2026-06-18

### Added

- config-driven auto-record ([record] section)(pr [#121])

### Changed

- chore-regenerate orb to released CLI baseline(pr [#119])
- docs-backfill missing PRLOG entries(pr [#129])

### Fixed

- deps: pin dependencies(pr [#107])
- deps: update dependency gen-circleci-orb to v0.0.47(pr [#108])
- deps: update rust crate clap to 4.6.1(pr [#109])
- deps: update rust crate indexmap to 2.14.0(pr [#110])
- deps: update rust crate regex to 1.12.4(pr [#111])
- deps: update rust crate tempfile to 3.27.0(pr [#112])
- deps: update dependency orb-tools to v12.4.0(pr [#113])
- deps: update rust crate console to 0.16.3(pr [#114])
- deps: update rust crate dialoguer to 0.12.0(pr [#115])
- deps: update rust crate toml to v1(pr [#118])
- deps: update dependency docker to v4(pr [#117])
- prune orphaned orb files (#120)(pr [#122])
- deps: pin dependencies(pr [#124])
- deps: update dependency toolkit to v6.4.1(pr [#128])
- deps: update rust crate pcu to 0.6.24(pr [#127])
- sonar UTF-8 encoding + bump toolkit to 6.4.0(pr [#123])
- deps: update rust crate config to 0.15.24(pr [#125])
- deps: update rust crate pcu to 0.6.23(pr [#126])
- deps: update dependency toolkit to v6.4.2(pr [#130])
- deps: update rust crate pcu to 0.6.25(pr [#131])

## [0.0.47] - 2026-06-12

### Added

- descriptive command run-step names(pr [#106])

## [0.0.46] - 2026-06-11

### Fixed

- deps: update dependency toolkit to v6.3.0(pr [#105])
- externalize job_group run scripts to includes(pr [#104])

## [0.0.45] - 2026-06-05

### Added

- composite job_group builder(pr [#103])

## [0.0.44] - 2026-06-04

### Added

- MCP feature auto-provisions executor build toolchain(pr [#102])

## [0.0.43] - 2026-06-04

### Added

- persist apt_packages in [orb] config(pr [#101])

## [0.0.42] - 2026-06-03

### Fixed

- orb: run set_https_remote before git fetch in build_mcp_server(pr [#100])

## [0.0.41] - 2026-06-03

### Changed

- chore-revert errored release prlog marking(pr [#99])

### Fixed

- release: persist binary for build-mcp-server via build_rust_binary(pr [#98])

## [0.0.40] - 2026-06-03

### Fixed

- release: publish crate before building Docker image(pr [#97])

## [0.0.39] - 2026-06-03

### Fixed

- docker: use pre-built binary instead of cargo install in executor image(pr [#95])

## [0.0.38] - 2026-06-02

### Added

- read binary, namespaces, orb_dir from [orb] config(pr [#84])
- auto-detect push-capable subcommands(pr [#85])
- auto-populate orb_path defaults in bootstrap config(pr [#90])
- read install_method and base_image from [orb] config(pr [#92])
- pre-populate dialogue from existing config on re-run(pr [#93])

### Fixed

- ci: support multiple contexts for build_mcp_server(pr [#79])
- init: skip dialogue when stderr is not a TTY(pr [#86])
- init: skip dialogue prompt when field is explicitly set via CLI flag(pr [#91])

## [0.0.37] - 2026-05-29

### Added

- add [ci] section to persist CI patching values(pr [#78])

### Fixed

- render: generate add-workspace-to-path.sh alongside every orb(pr [#76])
- config: persist git_push_subcommands in [orb] section(pr [#77])

## [0.0.36] - 2026-05-29

### Added

- interactive dialogue for CI context names(pr [#75])

### Fixed

- orb generation gaps from regeneration test(pr [#74])

## [0.0.35] - 2026-05-29

### Changed

- chore(ci)-remove redundant toolkit/label from post-merge workflow(pr [#72])

### Fixed

- parser, validation workflow, and init flags(pr [#71])

## [0.0.34] - 2026-05-28

### Added

- add gen-circleci-orb.toml config module (closes #42, #12)(pr [#70])

## [0.0.33] - 2026-05-28

### Changed

- chore(ci)-bump gen-circleci-orb orb pin to 0.0.32 in release.yml(pr [#69])

## [0.0.32] - 2026-05-28

### Added

- add attach_workspace/workspace_root to generated jobs(pr [#68])

## [0.0.31] - 2026-05-27

### Added

- add --apt-packages flag to generate(pr [#67])

## [0.0.30] - 2026-05-27

### Fixed

- replace circleci CLI with GraphQL API in ensure-orb-registered(pr [#65])

## [0.0.29] - 2026-05-26

### Fixed

- orb: authenticate circleci CLI via CIRCLECI_CLI_TOKEN(pr [#64])

## [0.0.28] - 2026-05-26

### Fixed

- ci_patcher: step2 idempotency + replace mcp with build_mcp_server(pr [#63])

## [0.0.27] - 2026-05-25

### Changed

- chore(ci)-bump self-referencing orb pin to 0.0.26(pr [#62])

## [0.0.26] - 2026-05-25

### Fixed

- orb: use --crate-version in build_mcp_server_generate.sh(pr [#61])

## [0.0.25] - 2026-05-23

### Fixed

- use gen-circleci-orb orb for MCP server build(pr [#60])

## [0.0.24] - 2026-05-22

### Added

- add set_https_remote command(pr [#59])

## [0.0.23] - 2026-05-15

### Added

- tag-triggered orb-release workflow in config.yml(pr [#53])
- tag-triggered orb release + --mcp flag(pr [#54])
- move orb-release jobs into the orb (closes #51, #48, #49)(pr [#56])

### Changed

- chore-bump DEFAULT_GEN_ORB_MCP_ORB_VERSION to 0.1.14(pr [#55])
- docs-add version management philosophy(pr [#57])
- docs-update README and getting-started for current architecture(pr [#58])

### Fixed

- use set +e pattern for circleci CLI calls(pr [#52])

## [0.0.22] - 2026-05-13

### Fixed

- handle circleci setup exit 255 without burying genuine errors(pr [#50])

## [0.0.21] - 2026-05-13

### Fixed

- correct default docker orb version to 3.0.1(pr [#46])

## [0.0.19] - 2026-05-13

### Changed

- refactor-remove hardcoded release_crate rewire from patch_release(pr [#45])

## [0.0.18] - 2026-05-12

### Fixed

- make ensure-orb-registered idempotent on already-exists error(pr [#44])

## [0.0.17] - 2026-05-12

### Fixed

- generator: emit env var patterns in generated scripts(pr [#41])
- normalise binary path to stem in CliDefinition(pr [#43])

## [0.0.16] - 2026-05-07

### Fixed

- orb: use env vars in generate and init scripts(pr [#40])

## [0.0.15] - 2026-05-07

### Fixed

- orb: pass parameters to scripts via environment vars(pr [#39])

## [0.0.14] - 2026-05-07

### Added

- add build_rust_binary job and workspace support for generate job(pr [#38])

## [0.0.13] - 2026-05-06

### Added

- add build_mcp_server to release pipeline(pr [#37])

## [0.0.12] - 2026-05-06

### Fixed

- skip restricted command params; sort apt packages(pr [#36])

## [0.0.11] - 2026-05-05

### Fixed

- dockerfile: multi-stage build eliminates curl|bash and GLIBC mismatch(pr [#35])

## [0.0.10] - 2026-05-05

### Added

- rewire release_crate to require orb publish(pr [#33])
- add --private flag for orb visibility(pr [#34])

## [0.0.9] - 2026-05-05

### Fixed

- derive Docker version from git tags, not CIRCLE_TAG(pr [#21])
- Docker image and orb before crates.io(pr [#22])
- use DOCKERHUB_USERNAME/PASSWORD with --password-stdin(pr [#23])
- use docker-hub context for Docker push(pr [#24])
- inject CIRCLE_TAG for orb-tools/publish in merge pipeline(pr [#25])
- ci_patcher: correct release chain ordering(pr [#27])
- add v prefix to CIRCLE_TAG for orb-tools/publish(pr [#28])
- ensure orb is registered before publishing(pr [#29])
- use separate job for orb registration(pr [#30])
- drop CIRCLECI_API_TOKEN export in ensure-orb job(pr [#31])
- export CIRCLECI_CLI_TOKEN from CIRCLECI_TOKEN(pr [#32])

## [0.0.8] - 2026-05-01

### Fixed

- bootstrap cargo-binstall before installing gen-circleci-orb(pr [#18])
- correct circleci/docker orb version to 3.0.1(pr [#19])
- add vcs_type: github to orb-tools/publish(pr [#20])

## [0.0.7] - 2026-05-01

### Fixed

- use cargo-binstall binary in regenerate-orb job(pr [#17])

## [0.0.6] - 2026-05-01

### Fixed

- use cimg/base:stable + binstall bootstrap in regenerate-orb(pr [#13])
- export ~/.cargo/bin to PATH after binstall bootstrap(pr [#14])
- use ubuntu:24.04 for regenerate-orb (GLIBC 2.39)(pr [#15])
- skip reserved CircleCI job parameter names(pr [#16])

## [0.0.5] - 2026-04-30

### Fixed

- parser: don't exclude --version flags with a <VALUE> metavar(pr [#11])

## [0.0.4] - 2026-04-29

### Fixed

- parser: use Usage line to detect required params(pr [#10])

## [0.0.3] - 2026-04-29

### Fixed

- dockerfile: use debian:12-slim and bootstrap cargo-binstall correctly(pr [#9])

## [0.0.2] - 2026-04-28

### Added

- add --docker-namespace for container image registry org(pr [#8])

## [0.0.1] - 2026-04-28

### Added

- implement gen-circleci-orb MVP (generate + init)(pr [#7])

### Changed

- chore-init standard Rust workspace framework(pr [#2])
- chore-set initial crate version to 0.0.0(pr [#5])
- docs-add initial design document(pr [#4])

[#2]: https://github.com/jerus-org/gen-circleci-orb/pull/2
[#5]: https://github.com/jerus-org/gen-circleci-orb/pull/5
[#4]: https://github.com/jerus-org/gen-circleci-orb/pull/4
[#7]: https://github.com/jerus-org/gen-circleci-orb/pull/7
[#8]: https://github.com/jerus-org/gen-circleci-orb/pull/8
[#9]: https://github.com/jerus-org/gen-circleci-orb/pull/9
[#10]: https://github.com/jerus-org/gen-circleci-orb/pull/10
[#11]: https://github.com/jerus-org/gen-circleci-orb/pull/11
[#13]: https://github.com/jerus-org/gen-circleci-orb/pull/13
[#14]: https://github.com/jerus-org/gen-circleci-orb/pull/14
[#15]: https://github.com/jerus-org/gen-circleci-orb/pull/15
[#16]: https://github.com/jerus-org/gen-circleci-orb/pull/16
[#17]: https://github.com/jerus-org/gen-circleci-orb/pull/17
[#18]: https://github.com/jerus-org/gen-circleci-orb/pull/18
[#19]: https://github.com/jerus-org/gen-circleci-orb/pull/19
[#20]: https://github.com/jerus-org/gen-circleci-orb/pull/20
[#21]: https://github.com/jerus-org/gen-circleci-orb/pull/21
[#22]: https://github.com/jerus-org/gen-circleci-orb/pull/22
[#23]: https://github.com/jerus-org/gen-circleci-orb/pull/23
[#24]: https://github.com/jerus-org/gen-circleci-orb/pull/24
[#25]: https://github.com/jerus-org/gen-circleci-orb/pull/25
[#27]: https://github.com/jerus-org/gen-circleci-orb/pull/27
[#28]: https://github.com/jerus-org/gen-circleci-orb/pull/28
[#29]: https://github.com/jerus-org/gen-circleci-orb/pull/29
[#30]: https://github.com/jerus-org/gen-circleci-orb/pull/30
[#31]: https://github.com/jerus-org/gen-circleci-orb/pull/31
[#32]: https://github.com/jerus-org/gen-circleci-orb/pull/32
[#33]: https://github.com/jerus-org/gen-circleci-orb/pull/33
[#34]: https://github.com/jerus-org/gen-circleci-orb/pull/34
[#35]: https://github.com/jerus-org/gen-circleci-orb/pull/35
[#36]: https://github.com/jerus-org/gen-circleci-orb/pull/36
[#37]: https://github.com/jerus-org/gen-circleci-orb/pull/37
[#38]: https://github.com/jerus-org/gen-circleci-orb/pull/38
[#39]: https://github.com/jerus-org/gen-circleci-orb/pull/39
[#40]: https://github.com/jerus-org/gen-circleci-orb/pull/40
[#41]: https://github.com/jerus-org/gen-circleci-orb/pull/41
[#43]: https://github.com/jerus-org/gen-circleci-orb/pull/43
[#44]: https://github.com/jerus-org/gen-circleci-orb/pull/44
[#45]: https://github.com/jerus-org/gen-circleci-orb/pull/45
[#46]: https://github.com/jerus-org/gen-circleci-orb/pull/46
[#50]: https://github.com/jerus-org/gen-circleci-orb/pull/50
[#52]: https://github.com/jerus-org/gen-circleci-orb/pull/52
[#53]: https://github.com/jerus-org/gen-circleci-orb/pull/53
[#54]: https://github.com/jerus-org/gen-circleci-orb/pull/54
[#55]: https://github.com/jerus-org/gen-circleci-orb/pull/55
[#56]: https://github.com/jerus-org/gen-circleci-orb/pull/56
[#57]: https://github.com/jerus-org/gen-circleci-orb/pull/57
[#58]: https://github.com/jerus-org/gen-circleci-orb/pull/58
[#59]: https://github.com/jerus-org/gen-circleci-orb/pull/59
[#60]: https://github.com/jerus-org/gen-circleci-orb/pull/60
[#61]: https://github.com/jerus-org/gen-circleci-orb/pull/61
[#62]: https://github.com/jerus-org/gen-circleci-orb/pull/62
[#63]: https://github.com/jerus-org/gen-circleci-orb/pull/63
[#64]: https://github.com/jerus-org/gen-circleci-orb/pull/64
[#65]: https://github.com/jerus-org/gen-circleci-orb/pull/65
[#67]: https://github.com/jerus-org/gen-circleci-orb/pull/67
[#68]: https://github.com/jerus-org/gen-circleci-orb/pull/68
[#69]: https://github.com/jerus-org/gen-circleci-orb/pull/69
[#70]: https://github.com/jerus-org/gen-circleci-orb/pull/70
[#71]: https://github.com/jerus-org/gen-circleci-orb/pull/71
[#72]: https://github.com/jerus-org/gen-circleci-orb/pull/72
[#74]: https://github.com/jerus-org/gen-circleci-orb/pull/74
[#75]: https://github.com/jerus-org/gen-circleci-orb/pull/75
[#76]: https://github.com/jerus-org/gen-circleci-orb/pull/76
[#77]: https://github.com/jerus-org/gen-circleci-orb/pull/77
[#78]: https://github.com/jerus-org/gen-circleci-orb/pull/78
[#79]: https://github.com/jerus-org/gen-circleci-orb/pull/79
[#84]: https://github.com/jerus-org/gen-circleci-orb/pull/84
[#85]: https://github.com/jerus-org/gen-circleci-orb/pull/85
[#86]: https://github.com/jerus-org/gen-circleci-orb/pull/86
[#90]: https://github.com/jerus-org/gen-circleci-orb/pull/90
[#91]: https://github.com/jerus-org/gen-circleci-orb/pull/91
[#92]: https://github.com/jerus-org/gen-circleci-orb/pull/92
[#93]: https://github.com/jerus-org/gen-circleci-orb/pull/93
[#95]: https://github.com/jerus-org/gen-circleci-orb/pull/95
[#97]: https://github.com/jerus-org/gen-circleci-orb/pull/97
[#98]: https://github.com/jerus-org/gen-circleci-orb/pull/98
[#99]: https://github.com/jerus-org/gen-circleci-orb/pull/99
[#100]: https://github.com/jerus-org/gen-circleci-orb/pull/100
[#101]: https://github.com/jerus-org/gen-circleci-orb/pull/101
[#102]: https://github.com/jerus-org/gen-circleci-orb/pull/102
[#103]: https://github.com/jerus-org/gen-circleci-orb/pull/103
[#105]: https://github.com/jerus-org/gen-circleci-orb/pull/105
[#104]: https://github.com/jerus-org/gen-circleci-orb/pull/104
[#106]: https://github.com/jerus-org/gen-circleci-orb/pull/106
[#107]: https://github.com/jerus-org/gen-circleci-orb/pull/107
[#108]: https://github.com/jerus-org/gen-circleci-orb/pull/108
[#109]: https://github.com/jerus-org/gen-circleci-orb/pull/109
[#110]: https://github.com/jerus-org/gen-circleci-orb/pull/110
[#111]: https://github.com/jerus-org/gen-circleci-orb/pull/111
[#112]: https://github.com/jerus-org/gen-circleci-orb/pull/112
[#113]: https://github.com/jerus-org/gen-circleci-orb/pull/113
[#114]: https://github.com/jerus-org/gen-circleci-orb/pull/114
[#115]: https://github.com/jerus-org/gen-circleci-orb/pull/115
[#118]: https://github.com/jerus-org/gen-circleci-orb/pull/118
[#117]: https://github.com/jerus-org/gen-circleci-orb/pull/117
[#119]: https://github.com/jerus-org/gen-circleci-orb/pull/119
[#121]: https://github.com/jerus-org/gen-circleci-orb/pull/121
[#122]: https://github.com/jerus-org/gen-circleci-orb/pull/122
[#124]: https://github.com/jerus-org/gen-circleci-orb/pull/124
[#128]: https://github.com/jerus-org/gen-circleci-orb/pull/128
[#127]: https://github.com/jerus-org/gen-circleci-orb/pull/127
[#123]: https://github.com/jerus-org/gen-circleci-orb/pull/123
[#125]: https://github.com/jerus-org/gen-circleci-orb/pull/125
[#126]: https://github.com/jerus-org/gen-circleci-orb/pull/126
[#129]: https://github.com/jerus-org/gen-circleci-orb/pull/129
[#130]: https://github.com/jerus-org/gen-circleci-orb/pull/130
[#131]: https://github.com/jerus-org/gen-circleci-orb/pull/131
[#132]: https://github.com/jerus-org/gen-circleci-orb/pull/132
[#133]: https://github.com/jerus-org/gen-circleci-orb/pull/133
[#134]: https://github.com/jerus-org/gen-circleci-orb/pull/134
[#135]: https://github.com/jerus-org/gen-circleci-orb/pull/135
[#136]: https://github.com/jerus-org/gen-circleci-orb/pull/136
[#137]: https://github.com/jerus-org/gen-circleci-orb/pull/137
[#141]: https://github.com/jerus-org/gen-circleci-orb/pull/141
[#138]: https://github.com/jerus-org/gen-circleci-orb/pull/138
[#139]: https://github.com/jerus-org/gen-circleci-orb/pull/139
[#140]: https://github.com/jerus-org/gen-circleci-orb/pull/140
[#142]: https://github.com/jerus-org/gen-circleci-orb/pull/142
[#143]: https://github.com/jerus-org/gen-circleci-orb/pull/143
[#144]: https://github.com/jerus-org/gen-circleci-orb/pull/144
[#145]: https://github.com/jerus-org/gen-circleci-orb/pull/145
[#146]: https://github.com/jerus-org/gen-circleci-orb/pull/146
[#149]: https://github.com/jerus-org/gen-circleci-orb/pull/149
[#150]: https://github.com/jerus-org/gen-circleci-orb/pull/150
[#151]: https://github.com/jerus-org/gen-circleci-orb/pull/151
[#152]: https://github.com/jerus-org/gen-circleci-orb/pull/152
[#154]: https://github.com/jerus-org/gen-circleci-orb/pull/154
[#156]: https://github.com/jerus-org/gen-circleci-orb/pull/156
[#157]: https://github.com/jerus-org/gen-circleci-orb/pull/157
[#158]: https://github.com/jerus-org/gen-circleci-orb/pull/158
[#159]: https://github.com/jerus-org/gen-circleci-orb/pull/159
[#160]: https://github.com/jerus-org/gen-circleci-orb/pull/160
[#161]: https://github.com/jerus-org/gen-circleci-orb/pull/161
[#162]: https://github.com/jerus-org/gen-circleci-orb/pull/162
[#163]: https://github.com/jerus-org/gen-circleci-orb/pull/163
[#164]: https://github.com/jerus-org/gen-circleci-orb/pull/164
[#165]: https://github.com/jerus-org/gen-circleci-orb/pull/165
[#166]: https://github.com/jerus-org/gen-circleci-orb/pull/166
[#167]: https://github.com/jerus-org/gen-circleci-orb/pull/167
[#168]: https://github.com/jerus-org/gen-circleci-orb/pull/168
[#169]: https://github.com/jerus-org/gen-circleci-orb/pull/169
[#170]: https://github.com/jerus-org/gen-circleci-orb/pull/170
[#171]: https://github.com/jerus-org/gen-circleci-orb/pull/171
[#173]: https://github.com/jerus-org/gen-circleci-orb/pull/173
[#174]: https://github.com/jerus-org/gen-circleci-orb/pull/174
[#175]: https://github.com/jerus-org/gen-circleci-orb/pull/175
[#176]: https://github.com/jerus-org/gen-circleci-orb/pull/176
[#178]: https://github.com/jerus-org/gen-circleci-orb/pull/178
[#179]: https://github.com/jerus-org/gen-circleci-orb/pull/179
[#180]: https://github.com/jerus-org/gen-circleci-orb/pull/180
[#181]: https://github.com/jerus-org/gen-circleci-orb/pull/181
[#183]: https://github.com/jerus-org/gen-circleci-orb/pull/183
[#184]: https://github.com/jerus-org/gen-circleci-orb/pull/184
[#182]: https://github.com/jerus-org/gen-circleci-orb/pull/182
[#185]: https://github.com/jerus-org/gen-circleci-orb/pull/185
[#186]: https://github.com/jerus-org/gen-circleci-orb/pull/186
[#187]: https://github.com/jerus-org/gen-circleci-orb/pull/187
[#190]: https://github.com/jerus-org/gen-circleci-orb/pull/190
[#191]: https://github.com/jerus-org/gen-circleci-orb/pull/191
[#189]: https://github.com/jerus-org/gen-circleci-orb/pull/189
[#193]: https://github.com/jerus-org/gen-circleci-orb/pull/193
[#196]: https://github.com/jerus-org/gen-circleci-orb/pull/196
[#194]: https://github.com/jerus-org/gen-circleci-orb/pull/194
[#195]: https://github.com/jerus-org/gen-circleci-orb/pull/195
[#188]: https://github.com/jerus-org/gen-circleci-orb/pull/188
[#197]: https://github.com/jerus-org/gen-circleci-orb/pull/197
[#192]: https://github.com/jerus-org/gen-circleci-orb/pull/192
[#198]: https://github.com/jerus-org/gen-circleci-orb/pull/198
[#199]: https://github.com/jerus-org/gen-circleci-orb/pull/199
[#203]: https://github.com/jerus-org/gen-circleci-orb/pull/203
[#205]: https://github.com/jerus-org/gen-circleci-orb/pull/205
[#209]: https://github.com/jerus-org/gen-circleci-orb/pull/209
[#206]: https://github.com/jerus-org/gen-circleci-orb/pull/206
[#207]: https://github.com/jerus-org/gen-circleci-orb/pull/207
[#208]: https://github.com/jerus-org/gen-circleci-orb/pull/208
[#202]: https://github.com/jerus-org/gen-circleci-orb/pull/202
[#204]: https://github.com/jerus-org/gen-circleci-orb/pull/204
[#210]: https://github.com/jerus-org/gen-circleci-orb/pull/210
[#212]: https://github.com/jerus-org/gen-circleci-orb/pull/212
[#211]: https://github.com/jerus-org/gen-circleci-orb/pull/211
[#213]: https://github.com/jerus-org/gen-circleci-orb/pull/213
[#214]: https://github.com/jerus-org/gen-circleci-orb/pull/214
[#215]: https://github.com/jerus-org/gen-circleci-orb/pull/215
[#216]: https://github.com/jerus-org/gen-circleci-orb/pull/216
[#217]: https://github.com/jerus-org/gen-circleci-orb/pull/217
[#218]: https://github.com/jerus-org/gen-circleci-orb/pull/218
[#220]: https://github.com/jerus-org/gen-circleci-orb/pull/220
[#219]: https://github.com/jerus-org/gen-circleci-orb/pull/219
[#229]: https://github.com/jerus-org/gen-circleci-orb/pull/229
[#221]: https://github.com/jerus-org/gen-circleci-orb/pull/221
[#222]: https://github.com/jerus-org/gen-circleci-orb/pull/222
[#223]: https://github.com/jerus-org/gen-circleci-orb/pull/223
[#224]: https://github.com/jerus-org/gen-circleci-orb/pull/224
[#225]: https://github.com/jerus-org/gen-circleci-orb/pull/225
[#230]: https://github.com/jerus-org/gen-circleci-orb/pull/230
[#231]: https://github.com/jerus-org/gen-circleci-orb/pull/231
[#232]: https://github.com/jerus-org/gen-circleci-orb/pull/232
[#235]: https://github.com/jerus-org/gen-circleci-orb/pull/235
[#234]: https://github.com/jerus-org/gen-circleci-orb/pull/234
[#238]: https://github.com/jerus-org/gen-circleci-orb/pull/238
[#237]: https://github.com/jerus-org/gen-circleci-orb/pull/237
[#239]: https://github.com/jerus-org/gen-circleci-orb/pull/239
[#243]: https://github.com/jerus-org/gen-circleci-orb/pull/243
[#244]: https://github.com/jerus-org/gen-circleci-orb/pull/244
[#247]: https://github.com/jerus-org/gen-circleci-orb/pull/247
[#245]: https://github.com/jerus-org/gen-circleci-orb/pull/245
[#246]: https://github.com/jerus-org/gen-circleci-orb/pull/246
[#259]: https://github.com/jerus-org/gen-circleci-orb/pull/259
[#261]: https://github.com/jerus-org/gen-circleci-orb/pull/261
[#263]: https://github.com/jerus-org/gen-circleci-orb/pull/263
[#264]: https://github.com/jerus-org/gen-circleci-orb/pull/264
[#270]: https://github.com/jerus-org/gen-circleci-orb/pull/270
[#272]: https://github.com/jerus-org/gen-circleci-orb/pull/272
[#274]: https://github.com/jerus-org/gen-circleci-orb/pull/274
[#277]: https://github.com/jerus-org/gen-circleci-orb/pull/277
[#279]: https://github.com/jerus-org/gen-circleci-orb/pull/279
[#283]: https://github.com/jerus-org/gen-circleci-orb/pull/283
[#285]: https://github.com/jerus-org/gen-circleci-orb/pull/285
[#286]: https://github.com/jerus-org/gen-circleci-orb/pull/286
[#288]: https://github.com/jerus-org/gen-circleci-orb/pull/288
[#289]: https://github.com/jerus-org/gen-circleci-orb/pull/289
[#291]: https://github.com/jerus-org/gen-circleci-orb/pull/291
[#293]: https://github.com/jerus-org/gen-circleci-orb/pull/293
[#295]: https://github.com/jerus-org/gen-circleci-orb/pull/295
[#294]: https://github.com/jerus-org/gen-circleci-orb/pull/294
[#296]: https://github.com/jerus-org/gen-circleci-orb/pull/296
[#297]: https://github.com/jerus-org/gen-circleci-orb/pull/297
[#298]: https://github.com/jerus-org/gen-circleci-orb/pull/298
[#299]: https://github.com/jerus-org/gen-circleci-orb/pull/299
[#300]: https://github.com/jerus-org/gen-circleci-orb/pull/300
[#301]: https://github.com/jerus-org/gen-circleci-orb/pull/301
[#303]: https://github.com/jerus-org/gen-circleci-orb/pull/303
[#302]: https://github.com/jerus-org/gen-circleci-orb/pull/302
[#304]: https://github.com/jerus-org/gen-circleci-orb/pull/304
[#306]: https://github.com/jerus-org/gen-circleci-orb/pull/306
[#308]: https://github.com/jerus-org/gen-circleci-orb/pull/308
[#307]: https://github.com/jerus-org/gen-circleci-orb/pull/307
[#309]: https://github.com/jerus-org/gen-circleci-orb/pull/309
[#315]: https://github.com/jerus-org/gen-circleci-orb/pull/315
[#316]: https://github.com/jerus-org/gen-circleci-orb/pull/316
[#317]: https://github.com/jerus-org/gen-circleci-orb/pull/317
[#313]: https://github.com/jerus-org/gen-circleci-orb/pull/313
[#318]: https://github.com/jerus-org/gen-circleci-orb/pull/318
[#320]: https://github.com/jerus-org/gen-circleci-orb/pull/320
[#323]: https://github.com/jerus-org/gen-circleci-orb/pull/323
[#322]: https://github.com/jerus-org/gen-circleci-orb/pull/322
[#324]: https://github.com/jerus-org/gen-circleci-orb/pull/324
[#325]: https://github.com/jerus-org/gen-circleci-orb/pull/325
[#327]: https://github.com/jerus-org/gen-circleci-orb/pull/327
[#329]: https://github.com/jerus-org/gen-circleci-orb/pull/329
[#330]: https://github.com/jerus-org/gen-circleci-orb/pull/330
[#332]: https://github.com/jerus-org/gen-circleci-orb/pull/332
[#333]: https://github.com/jerus-org/gen-circleci-orb/pull/333
[#334]: https://github.com/jerus-org/gen-circleci-orb/pull/334
[#335]: https://github.com/jerus-org/gen-circleci-orb/pull/335
[#338]: https://github.com/jerus-org/gen-circleci-orb/pull/338
[#344]: https://github.com/jerus-org/gen-circleci-orb/pull/344
[#339]: https://github.com/jerus-org/gen-circleci-orb/pull/339
[#340]: https://github.com/jerus-org/gen-circleci-orb/pull/340
[#341]: https://github.com/jerus-org/gen-circleci-orb/pull/341
[#342]: https://github.com/jerus-org/gen-circleci-orb/pull/342
[#343]: https://github.com/jerus-org/gen-circleci-orb/pull/343
[#345]: https://github.com/jerus-org/gen-circleci-orb/pull/345
[#351]: https://github.com/jerus-org/gen-circleci-orb/pull/351
[#352]: https://github.com/jerus-org/gen-circleci-orb/pull/352
[#353]: https://github.com/jerus-org/gen-circleci-orb/pull/353
[#354]: https://github.com/jerus-org/gen-circleci-orb/pull/354
[#356]: https://github.com/jerus-org/gen-circleci-orb/pull/356
[#357]: https://github.com/jerus-org/gen-circleci-orb/pull/357
[#359]: https://github.com/jerus-org/gen-circleci-orb/pull/359
[#360]: https://github.com/jerus-org/gen-circleci-orb/pull/360
[#361]: https://github.com/jerus-org/gen-circleci-orb/pull/361
[#362]: https://github.com/jerus-org/gen-circleci-orb/pull/362
[#363]: https://github.com/jerus-org/gen-circleci-orb/pull/363
[#364]: https://github.com/jerus-org/gen-circleci-orb/pull/364
[#365]: https://github.com/jerus-org/gen-circleci-orb/pull/365
[#368]: https://github.com/jerus-org/gen-circleci-orb/pull/368
[#371]: https://github.com/jerus-org/gen-circleci-orb/pull/371
[#372]: https://github.com/jerus-org/gen-circleci-orb/pull/372
[#373]: https://github.com/jerus-org/gen-circleci-orb/pull/373
[#376]: https://github.com/jerus-org/gen-circleci-orb/pull/376
[#374]: https://github.com/jerus-org/gen-circleci-orb/pull/374
[#375]: https://github.com/jerus-org/gen-circleci-orb/pull/375
[#377]: https://github.com/jerus-org/gen-circleci-orb/pull/377
[#379]: https://github.com/jerus-org/gen-circleci-orb/pull/379
[#380]: https://github.com/jerus-org/gen-circleci-orb/pull/380
[#381]: https://github.com/jerus-org/gen-circleci-orb/pull/381
[#383]: https://github.com/jerus-org/gen-circleci-orb/pull/383
[#385]: https://github.com/jerus-org/gen-circleci-orb/pull/385
[#386]: https://github.com/jerus-org/gen-circleci-orb/pull/386
[#387]: https://github.com/jerus-org/gen-circleci-orb/pull/387
[#388]: https://github.com/jerus-org/gen-circleci-orb/pull/388
[#389]: https://github.com/jerus-org/gen-circleci-orb/pull/389
[#390]: https://github.com/jerus-org/gen-circleci-orb/pull/390
[#392]: https://github.com/jerus-org/gen-circleci-orb/pull/392
[#393]: https://github.com/jerus-org/gen-circleci-orb/pull/393
[#394]: https://github.com/jerus-org/gen-circleci-orb/pull/394
[#395]: https://github.com/jerus-org/gen-circleci-orb/pull/395
[#397]: https://github.com/jerus-org/gen-circleci-orb/pull/397
[#398]: https://github.com/jerus-org/gen-circleci-orb/pull/398
[#396]: https://github.com/jerus-org/gen-circleci-orb/pull/396
[#399]: https://github.com/jerus-org/gen-circleci-orb/pull/399
[#400]: https://github.com/jerus-org/gen-circleci-orb/pull/400
[#401]: https://github.com/jerus-org/gen-circleci-orb/pull/401
[#402]: https://github.com/jerus-org/gen-circleci-orb/pull/402
[#403]: https://github.com/jerus-org/gen-circleci-orb/pull/403
[#404]: https://github.com/jerus-org/gen-circleci-orb/pull/404
[#405]: https://github.com/jerus-org/gen-circleci-orb/pull/405
[#408]: https://github.com/jerus-org/gen-circleci-orb/pull/408
[#409]: https://github.com/jerus-org/gen-circleci-orb/pull/409
[#411]: https://github.com/jerus-org/gen-circleci-orb/pull/411
[#407]: https://github.com/jerus-org/gen-circleci-orb/pull/407
[#415]: https://github.com/jerus-org/gen-circleci-orb/pull/415
[#417]: https://github.com/jerus-org/gen-circleci-orb/pull/417
[#416]: https://github.com/jerus-org/gen-circleci-orb/pull/416
[#406]: https://github.com/jerus-org/gen-circleci-orb/pull/406
[#420]: https://github.com/jerus-org/gen-circleci-orb/pull/420
[#421]: https://github.com/jerus-org/gen-circleci-orb/pull/421
[#424]: https://github.com/jerus-org/gen-circleci-orb/pull/424
[#426]: https://github.com/jerus-org/gen-circleci-orb/pull/426
[#427]: https://github.com/jerus-org/gen-circleci-orb/pull/427
[#428]: https://github.com/jerus-org/gen-circleci-orb/pull/428
[#429]: https://github.com/jerus-org/gen-circleci-orb/pull/429
[#430]: https://github.com/jerus-org/gen-circleci-orb/pull/430
[#431]: https://github.com/jerus-org/gen-circleci-orb/pull/431
[#432]: https://github.com/jerus-org/gen-circleci-orb/pull/432
[#433]: https://github.com/jerus-org/gen-circleci-orb/pull/433
[#434]: https://github.com/jerus-org/gen-circleci-orb/pull/434
[#436]: https://github.com/jerus-org/gen-circleci-orb/pull/436
[#438]: https://github.com/jerus-org/gen-circleci-orb/pull/438
[#439]: https://github.com/jerus-org/gen-circleci-orb/pull/439
[#442]: https://github.com/jerus-org/gen-circleci-orb/pull/442
[#441]: https://github.com/jerus-org/gen-circleci-orb/pull/441
[#444]: https://github.com/jerus-org/gen-circleci-orb/pull/444
[#445]: https://github.com/jerus-org/gen-circleci-orb/pull/445
[#446]: https://github.com/jerus-org/gen-circleci-orb/pull/446
[#447]: https://github.com/jerus-org/gen-circleci-orb/pull/447
[#448]: https://github.com/jerus-org/gen-circleci-orb/pull/448
[#453]: https://github.com/jerus-org/gen-circleci-orb/pull/453
[#450]: https://github.com/jerus-org/gen-circleci-orb/pull/450
[#451]: https://github.com/jerus-org/gen-circleci-orb/pull/451
[#452]: https://github.com/jerus-org/gen-circleci-orb/pull/452
[#454]: https://github.com/jerus-org/gen-circleci-orb/pull/454
[#455]: https://github.com/jerus-org/gen-circleci-orb/pull/455
[#458]: https://github.com/jerus-org/gen-circleci-orb/pull/458
[#459]: https://github.com/jerus-org/gen-circleci-orb/pull/459
[#460]: https://github.com/jerus-org/gen-circleci-orb/pull/460
[#461]: https://github.com/jerus-org/gen-circleci-orb/pull/461
[#464]: https://github.com/jerus-org/gen-circleci-orb/pull/464
[#465]: https://github.com/jerus-org/gen-circleci-orb/pull/465
[#468]: https://github.com/jerus-org/gen-circleci-orb/pull/468
[#466]: https://github.com/jerus-org/gen-circleci-orb/pull/466
[#467]: https://github.com/jerus-org/gen-circleci-orb/pull/467
[#469]: https://github.com/jerus-org/gen-circleci-orb/pull/469
[#470]: https://github.com/jerus-org/gen-circleci-orb/pull/470
[#471]: https://github.com/jerus-org/gen-circleci-orb/pull/471
[#472]: https://github.com/jerus-org/gen-circleci-orb/pull/472
[#474]: https://github.com/jerus-org/gen-circleci-orb/pull/474
[#478]: https://github.com/jerus-org/gen-circleci-orb/pull/478
[#475]: https://github.com/jerus-org/gen-circleci-orb/pull/475
[#482]: https://github.com/jerus-org/gen-circleci-orb/pull/482
[#476]: https://github.com/jerus-org/gen-circleci-orb/pull/476
[#483]: https://github.com/jerus-org/gen-circleci-orb/pull/483
[#479]: https://github.com/jerus-org/gen-circleci-orb/pull/479
[#480]: https://github.com/jerus-org/gen-circleci-orb/pull/480
[#481]: https://github.com/jerus-org/gen-circleci-orb/pull/481
[#484]: https://github.com/jerus-org/gen-circleci-orb/pull/484
[#485]: https://github.com/jerus-org/gen-circleci-orb/pull/485
[#477]: https://github.com/jerus-org/gen-circleci-orb/pull/477
[#486]: https://github.com/jerus-org/gen-circleci-orb/pull/486
[#487]: https://github.com/jerus-org/gen-circleci-orb/pull/487
[#488]: https://github.com/jerus-org/gen-circleci-orb/pull/488
[#489]: https://github.com/jerus-org/gen-circleci-orb/pull/489
[#491]: https://github.com/jerus-org/gen-circleci-orb/pull/491
[#497]: https://github.com/jerus-org/gen-circleci-orb/pull/497
[#492]: https://github.com/jerus-org/gen-circleci-orb/pull/492
[#493]: https://github.com/jerus-org/gen-circleci-orb/pull/493
[#494]: https://github.com/jerus-org/gen-circleci-orb/pull/494
[#495]: https://github.com/jerus-org/gen-circleci-orb/pull/495
[#496]: https://github.com/jerus-org/gen-circleci-orb/pull/496
[#498]: https://github.com/jerus-org/gen-circleci-orb/pull/498
[#500]: https://github.com/jerus-org/gen-circleci-orb/pull/500
[#499]: https://github.com/jerus-org/gen-circleci-orb/pull/499
[#508]: https://github.com/jerus-org/gen-circleci-orb/pull/508
[#506]: https://github.com/jerus-org/gen-circleci-orb/pull/506
[#504]: https://github.com/jerus-org/gen-circleci-orb/pull/504
[#505]: https://github.com/jerus-org/gen-circleci-orb/pull/505
[#509]: https://github.com/jerus-org/gen-circleci-orb/pull/509
[#510]: https://github.com/jerus-org/gen-circleci-orb/pull/510
[#511]: https://github.com/jerus-org/gen-circleci-orb/pull/511
[#512]: https://github.com/jerus-org/gen-circleci-orb/pull/512
[#513]: https://github.com/jerus-org/gen-circleci-orb/pull/513
[#514]: https://github.com/jerus-org/gen-circleci-orb/pull/514
[#515]: https://github.com/jerus-org/gen-circleci-orb/pull/515
[#516]: https://github.com/jerus-org/gen-circleci-orb/pull/516
[#517]: https://github.com/jerus-org/gen-circleci-orb/pull/517
[#519]: https://github.com/jerus-org/gen-circleci-orb/pull/519
[#518]: https://github.com/jerus-org/gen-circleci-orb/pull/518
[#524]: https://github.com/jerus-org/gen-circleci-orb/pull/524
[#521]: https://github.com/jerus-org/gen-circleci-orb/pull/521
[#522]: https://github.com/jerus-org/gen-circleci-orb/pull/522
[#523]: https://github.com/jerus-org/gen-circleci-orb/pull/523
[#525]: https://github.com/jerus-org/gen-circleci-orb/pull/525
[#532]: https://github.com/jerus-org/gen-circleci-orb/pull/532
[#528]: https://github.com/jerus-org/gen-circleci-orb/pull/528
[#529]: https://github.com/jerus-org/gen-circleci-orb/pull/529
[#530]: https://github.com/jerus-org/gen-circleci-orb/pull/530
[#531]: https://github.com/jerus-org/gen-circleci-orb/pull/531
[#534]: https://github.com/jerus-org/gen-circleci-orb/pull/534
[#535]: https://github.com/jerus-org/gen-circleci-orb/pull/535
[#538]: https://github.com/jerus-org/gen-circleci-orb/pull/538
[#541]: https://github.com/jerus-org/gen-circleci-orb/pull/541
[#554]: https://github.com/jerus-org/gen-circleci-orb/pull/554
[#555]: https://github.com/jerus-org/gen-circleci-orb/pull/555
[#552]: https://github.com/jerus-org/gen-circleci-orb/pull/552
[#556]: https://github.com/jerus-org/gen-circleci-orb/pull/556
[#542]: https://github.com/jerus-org/gen-circleci-orb/pull/542
[#543]: https://github.com/jerus-org/gen-circleci-orb/pull/543
[#544]: https://github.com/jerus-org/gen-circleci-orb/pull/544
[#545]: https://github.com/jerus-org/gen-circleci-orb/pull/545
[#546]: https://github.com/jerus-org/gen-circleci-orb/pull/546
[#547]: https://github.com/jerus-org/gen-circleci-orb/pull/547
[#548]: https://github.com/jerus-org/gen-circleci-orb/pull/548
[#549]: https://github.com/jerus-org/gen-circleci-orb/pull/549
[#550]: https://github.com/jerus-org/gen-circleci-orb/pull/550
[#551]: https://github.com/jerus-org/gen-circleci-orb/pull/551
[#553]: https://github.com/jerus-org/gen-circleci-orb/pull/553
[#557]: https://github.com/jerus-org/gen-circleci-orb/pull/557
[#561]: https://github.com/jerus-org/gen-circleci-orb/pull/561
[#558]: https://github.com/jerus-org/gen-circleci-orb/pull/558
[#559]: https://github.com/jerus-org/gen-circleci-orb/pull/559
[#560]: https://github.com/jerus-org/gen-circleci-orb/pull/560
[#572]: https://github.com/jerus-org/gen-circleci-orb/pull/572
[#562]: https://github.com/jerus-org/gen-circleci-orb/pull/562
[#563]: https://github.com/jerus-org/gen-circleci-orb/pull/563
[#564]: https://github.com/jerus-org/gen-circleci-orb/pull/564
[#565]: https://github.com/jerus-org/gen-circleci-orb/pull/565
[#566]: https://github.com/jerus-org/gen-circleci-orb/pull/566
[#567]: https://github.com/jerus-org/gen-circleci-orb/pull/567
[#568]: https://github.com/jerus-org/gen-circleci-orb/pull/568
[#569]: https://github.com/jerus-org/gen-circleci-orb/pull/569
[#570]: https://github.com/jerus-org/gen-circleci-orb/pull/570
[#571]: https://github.com/jerus-org/gen-circleci-orb/pull/571
[#577]: https://github.com/jerus-org/gen-circleci-orb/pull/577
[#581]: https://github.com/jerus-org/gen-circleci-orb/pull/581
[#578]: https://github.com/jerus-org/gen-circleci-orb/pull/578
[#579]: https://github.com/jerus-org/gen-circleci-orb/pull/579
[#580]: https://github.com/jerus-org/gen-circleci-orb/pull/580
[#583]: https://github.com/jerus-org/gen-circleci-orb/pull/583
[#584]: https://github.com/jerus-org/gen-circleci-orb/pull/584
[#588]: https://github.com/jerus-org/gen-circleci-orb/pull/588
[#600]: https://github.com/jerus-org/gen-circleci-orb/pull/600
[#590]: https://github.com/jerus-org/gen-circleci-orb/pull/590
[#591]: https://github.com/jerus-org/gen-circleci-orb/pull/591
[#592]: https://github.com/jerus-org/gen-circleci-orb/pull/592
[#593]: https://github.com/jerus-org/gen-circleci-orb/pull/593
[#594]: https://github.com/jerus-org/gen-circleci-orb/pull/594
[#595]: https://github.com/jerus-org/gen-circleci-orb/pull/595
[#596]: https://github.com/jerus-org/gen-circleci-orb/pull/596
[#602]: https://github.com/jerus-org/gen-circleci-orb/pull/602
[Unreleased]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.9...HEAD
[0.2.9]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.28...v0.2.0
[0.1.28]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.27...v0.1.28
[0.1.27]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.26...v0.1.27
[0.1.26]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.25...v0.1.26
[0.1.25]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.24...v0.1.25
[0.1.24]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.23...v0.1.24
[0.1.23]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.22...v0.1.23
[0.1.22]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.21...v0.1.22
[0.1.21]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.20...v0.1.21
[0.1.20]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.19...v0.1.20
[0.1.19]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.18...v0.1.19
[0.1.18]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.17...v0.1.18
[0.1.17]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.16...v0.1.17
[0.1.16]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.15...v0.1.16
[0.1.15]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.14...v0.1.15
[0.1.14]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.62...v0.1.0
[0.0.62]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.61...v0.0.62
[0.0.61]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.60...v0.0.61
[0.0.60]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.58...v0.0.60
[0.0.58]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.57...v0.0.58
[0.0.57]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.56...v0.0.57
[0.0.56]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.55...v0.0.56
[0.0.55]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.54...v0.0.55
[0.0.54]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.53...v0.0.54
[0.0.53]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.52...v0.0.53
[0.0.52]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.51...v0.0.52
[0.0.51]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.50...v0.0.51
[0.0.50]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.49...v0.0.50
[0.0.49]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.48...v0.0.49
[0.0.48]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.47...v0.0.48
[0.0.47]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.46...v0.0.47
[0.0.46]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.45...v0.0.46
[0.0.45]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.44...v0.0.45
[0.0.44]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.43...v0.0.44
[0.0.43]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.42...v0.0.43
[0.0.42]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.41...v0.0.42
[0.0.41]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.40...v0.0.41
[0.0.40]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.39...v0.0.40
[0.0.39]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.38...v0.0.39
[0.0.38]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.37...v0.0.38
[0.0.37]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.36...v0.0.37
[0.0.36]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.35...v0.0.36
[0.0.35]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.34...v0.0.35
[0.0.34]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.33...v0.0.34
[0.0.33]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.32...v0.0.33
[0.0.32]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.31...v0.0.32
[0.0.31]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.30...v0.0.31
[0.0.30]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.29...v0.0.30
[0.0.29]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.28...v0.0.29
[0.0.28]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.27...v0.0.28
[0.0.27]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.26...v0.0.27
[0.0.26]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.25...v0.0.26
[0.0.25]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.24...v0.0.25
[0.0.24]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.23...v0.0.24
[0.0.23]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.22...v0.0.23
[0.0.22]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.21...v0.0.22
[0.0.21]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.19...v0.0.21
[0.0.19]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.18...v0.0.19
[0.0.18]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.17...v0.0.18
[0.0.17]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.16...v0.0.17
[0.0.16]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.15...v0.0.16
[0.0.15]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.14...v0.0.15
[0.0.14]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.13...v0.0.14
[0.0.13]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.12...v0.0.13
[0.0.12]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.11...v0.0.12
[0.0.11]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.10...v0.0.11
[0.0.10]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.9...v0.0.10
[0.0.9]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.8...v0.0.9
[0.0.8]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/jerus-org/gen-circleci-orb/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/jerus-org/gen-circleci-orb/releases/tag/v0.0.1
