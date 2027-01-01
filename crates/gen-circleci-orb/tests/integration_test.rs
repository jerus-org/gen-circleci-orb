use std::process::Command;
use tempfile::TempDir;

/// Capability-goal test: generate an orb for the real gen-orb-mcp binary
/// and verify the output structure passes gen-orb-mcp validate.
#[test]
#[cfg_attr(not(feature = "integration"), ignore)]
fn generate_kdeets_orb() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");

    let status = Command::new(binary)
        .args([
            "generate",
            "--binary",
            "kdeets",
            "--orb-namespace",
            "jerus-org",
            "--output",
            out.path().to_str().unwrap(),
            // No signing material in the test environment; auto-record is
            // config-driven and off here, but pass --no-record to be explicit.
            "--no-record",
        ])
        .status()
        .expect("gen-circleci-orb binary not found");

    assert!(status.success(), "generate command failed: {status}");

    // Files are written to <output>/orb/ (the default --orb-dir)
    let orb_root = out.path().join("orb");
    let src = orb_root.join("src");
    assert!(src.join("@orb.yml").exists(), "missing @orb.yml");
    assert!(
        src.join("executors/default.yml").exists(),
        "missing executors/default.yml"
    );
    assert!(orb_root.join("Dockerfile").exists(), "missing Dockerfile");

    for name in &["crate", "rust", "setup"] {
        assert!(
            src.join(format!("commands/{name}.yml")).exists(),
            "missing commands/{name}.yml"
        );
        assert!(
            src.join(format!("jobs/{name}.yml")).exists(),
            "missing jobs/{name}.yml"
        );
        assert!(
            src.join(format!("scripts/{name}.sh")).exists(),
            "missing scripts/{name}.sh"
        );
    }

    // RC003: examples directory with at least one file
    assert!(
        src.join("examples/example.yml").exists(),
        "missing examples/example.yml"
    );

    // Verify @orb.yml has no commands/jobs/executors keys
    let orb_yml = std::fs::read_to_string(src.join("@orb.yml")).unwrap();
    assert!(
        !orb_yml.contains("commands:"),
        "@orb.yml must not list commands"
    );
    assert!(!orb_yml.contains("jobs:"), "@orb.yml must not list jobs");
    assert!(
        !orb_yml.contains("executors:"),
        "@orb.yml must not list executors"
    );
    assert!(
        orb_yml.contains("version: 2.1"),
        "@orb.yml must have float version"
    );

    // Verify command file uses script include (RC009) and script has binary name
    let crate_cmd = std::fs::read_to_string(src.join("commands/crate.yml")).unwrap();
    assert!(
        crate_cmd.contains("<<include(scripts/crate.sh)>>"),
        "command YAML must use script include:\n{crate_cmd}"
    );
    let crate_script = std::fs::read_to_string(src.join("scripts/crate.sh")).unwrap();
    assert!(
        crate_script.contains("kdeets crate"),
        "script must include binary name:\n{crate_script}"
    );
}

/// Smoke test: re-running generate on identical output changes nothing.
#[test]
#[cfg_attr(not(feature = "integration"), ignore)]
fn generate_is_idempotent() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");
    let args = [
        "generate",
        "--binary",
        "gen-changelog",
        "--orb-namespace",
        "jerus-org",
        "--output",
        out.path().to_str().unwrap(),
        "--no-record",
    ];

    let first = Command::new(binary).args(args).output().unwrap();
    assert!(first.status.success());

    let second = Command::new(binary).args(args).output().unwrap();
    assert!(second.status.success());

    let second_stdout = String::from_utf8_lossy(&second.stdout);
    assert!(
        second_stdout.contains("0 created") || second_stdout.contains("0 updated"),
        "second run should produce no changes:\n{second_stdout}"
    );
}

/// gen-circleci-orb#358 redesign, prerequisite bug: `parse_subcommand`'s own
/// recursion (`help_parser::clap`) re-derives `run_help(binary, &[name,
/// child_name])` at each level -- only the immediate parent, never the full
/// accumulated ancestor chain. For a genuinely 3-level-deep CLI (`a b c`),
/// parsing leaf `c` actually runs `fixture-cli-nested b c --help` (missing
/// `a`), which clap rejects as "unrecognized subcommand 'b'" -- and that
/// error text gets silently absorbed as `c`'s description, with an EMPTY
/// parameter list, no hard failure. This proves the real --help-parsing
/// pipeline correctly captures a depth-3 leaf's real parameters.
#[test]
#[cfg(feature = "test-fixtures")]
fn parse_binary_handles_three_levels_of_subcommand_nesting() {
    let binary = env!("CARGO_BIN_EXE_fixture-cli-nested");
    let cli = gen_circleci_orb::help_parser::parse_binary(
        binary,
        &gen_circleci_orb::help_parser::ParseOptions::default(),
    )
    .expect("parse_binary must succeed against a real, well-formed nested CLI");

    let a = cli
        .subcommands
        .iter()
        .find(|s| s.name == "a")
        .expect("top-level 'a' must be discovered");
    let b = a
        .subcommands
        .iter()
        .find(|s| s.name == "b")
        .expect("nested 'a b' must be discovered");
    let c = b
        .subcommands
        .iter()
        .find(|s| s.name == "c")
        .expect("nested 'a b c' must be discovered");

    assert!(
        c.is_leaf,
        "'a b c' has no children of its own, must be a leaf"
    );
    assert!(
        !c.description.to_lowercase().contains("unrecognized"),
        "a clap parse error must never leak into the leaf's description: {:?}",
        c.description
    );
    assert!(
        c.parameters.iter().any(|p| p.long_name == "value"),
        "'a b c --value' must be captured as a real parameter, not lost \
         to a mis-parsed --help call: {:?}",
        c.parameters
    );
}

/// gen-circleci-orb#358 redesign (superseding the reject-based first pass,
/// per PR #416 review: rejecting pushed the generator's own bare-name-
/// addressing limitation onto the CLI author instead of fixing it).
/// fixture-cli-collision has a genuine top-level `release` and a nested `ci
/// release` sharing a bare name; this runs `generate` against it as a real
/// subprocess and confirms it now SUCCEEDS, with the root occurrence kept
/// under its bare name and the nested occurrence qualified by its full path
/// — never a rejection, and no user-visible workaround required.
#[test]
#[cfg(feature = "test-fixtures")]
fn generate_qualifies_a_real_ambiguous_subcommand_name() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");

    // "fixture-cli-collision" is invoked by gen-circleci-orb as a bare-name
    // subprocess (a real PATH lookup), so its directory must be on the
    // spawned process's PATH — same requirement/reasoning as cli_tests.rs's
    // fixture-cli PATH injection.
    let fixture_bin = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli-collision"));
    let fixture_dir = fixture_bin
        .parent()
        .expect("fixture-cli-collision binary path has a parent directory");
    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = std::env::split_paths(&existing_path).collect();
    paths.insert(0, fixture_dir.to_path_buf());
    let new_path = std::env::join_paths(paths).expect("PATH entries are valid");

    let output = Command::new(binary)
        .args([
            "generate",
            "--binary",
            "fixture-cli-collision",
            "--orb-namespace",
            "jerus-org",
            "--output",
            out.path().to_str().unwrap(),
            "--no-record",
        ])
        .env("PATH", new_path)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "generate must qualify a colliding name and succeed, not reject:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let src = out.path().join("orb").join("src");
    assert!(
        src.join("commands/release.yml").exists(),
        "the ROOT-level 'release' must keep its bare name (its own path IS \
         its bare name, nothing to qualify)"
    );
    assert!(
        src.join("jobs/release.yml").exists(),
        "the root job must also keep its bare name"
    );
    assert!(
        src.join("commands/ci_release.yml").exists(),
        "the NESTED 'ci release' must be qualified by its full path, not \
         collide with the root one"
    );
    assert!(
        src.join("jobs/ci_release.yml").exists(),
        "the nested job must also be qualified"
    );

    // Both must have genuinely distinct, correct content -- not one
    // clobbering the other.
    let root_script = std::fs::read_to_string(src.join("scripts/release.sh")).unwrap();
    assert!(
        root_script.starts_with("set -- fixture-cli-collision release\n"),
        "root script must invoke the top-level path:\n{root_script}"
    );
    let nested_script = std::fs::read_to_string(src.join("scripts/ci_release.sh")).unwrap();
    assert!(
        nested_script.starts_with("set -- fixture-cli-collision ci release\n"),
        "nested script must invoke the full nested path:\n{nested_script}"
    );
}

/// gen-circleci-orb#418: `[subcommand.release.param.version]` is scoped to
/// the ROOT `release` — the only occurrence that keeps the bare name
/// `release` once fixture-cli-collision's colliding `ci release` is
/// qualified to `ci_release`. Before the fix, `render_job`'s override lookup
/// keyed by `sub.name` (always the bare CLI name, for BOTH occurrences)
/// applied this override to the nested job too, even though its own file is
/// rendered as `ci_release.yml` — the config and the render output
/// disagreed about which name `release` refers to.
#[test]
#[cfg(feature = "test-fixtures")]
fn generate_scopes_a_param_override_to_the_bare_named_occurrence_only() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");

    let fixture_bin = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli-collision"));
    let fixture_dir = fixture_bin
        .parent()
        .expect("fixture-cli-collision binary path has a parent directory");
    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = std::env::split_paths(&existing_path).collect();
    paths.insert(0, fixture_dir.to_path_buf());
    let new_path = std::env::join_paths(paths).expect("PATH entries are valid");

    std::fs::write(
        out.path().join("gen-circleci-orb.toml"),
        r#"
[subcommand.release.param.tag]
default = "9.9.9"
"#,
    )
    .unwrap();

    let output = Command::new(binary)
        .args([
            "generate",
            "--binary",
            "fixture-cli-collision",
            "--orb-namespace",
            "jerus-org",
            "--output",
            out.path().to_str().unwrap(),
            "--no-record",
        ])
        .env("PATH", new_path)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "generate failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let src = out.path().join("orb").join("src");
    let root_job = std::fs::read_to_string(src.join("jobs/release.yml")).unwrap();
    let nested_job = std::fs::read_to_string(src.join("jobs/ci_release.yml")).unwrap();

    assert!(
        root_job.contains("9.9.9"),
        "root job (bare name 'release', matching the config key) must get \
         the override:\n{root_job}"
    );
    assert!(
        !nested_job.contains("9.9.9"),
        "nested job (qualified to 'ci_release', NOT the config key \
         'release') must NOT get an override scoped to a different name:\n{nested_job}"
    );
}

/// gen-circleci-orb#412: fixture-cli-param-collision's `generate` subcommand
/// has a restricted `--name` (auto-renames to `generate_name`) and an
/// unrelated, genuinely-named `--generate-name` flag whose own normalized
/// name already equals that rename target — two individually valid clap
/// flags that collide only because of gen-circleci-orb's own rename. With no
/// config override, `generate` must fail loudly instead of silently letting
/// one clobber the other.
#[test]
#[cfg(feature = "test-fixtures")]
fn generate_rejects_a_real_param_key_collision() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");
    let new_path = fixture_param_collision_path_env();

    let output = Command::new(binary)
        .args([
            "generate",
            "--binary",
            "fixture-cli-param-collision",
            "--orb-namespace",
            "jerus-org",
            "--output",
            out.path().to_str().unwrap(),
            "--no-record",
        ])
        .env("PATH", new_path)
        .output()
        .unwrap();

    assert!(
        !output.status.success(),
        "generate must reject an unresolved param-key collision, not silently \
         clobber one param with the other"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("generate_name"), "got: {stderr}");
    assert!(stderr.contains("orb_name"), "got: {stderr}");
}

/// Same collision as above, resolved via an `orb_name` override on the
/// RESTRICTED `name` param (the reviewer-preferred pattern for #412: the
/// rename that CREATES the collision is `--name`'s own, so override ITS key
/// rather than the unrelated `--generate-name` flag's — one change instead
/// of two, and `--generate-name` keeps its own natural derived key).
#[test]
#[cfg(feature = "test-fixtures")]
fn generate_resolves_a_real_param_key_collision_via_orb_name_override() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");
    let new_path = fixture_param_collision_path_env();

    std::fs::write(
        out.path().join("gen-circleci-orb.toml"),
        r#"
[subcommand.generate.param.name]
orb_name = "output_name"
"#,
    )
    .unwrap();

    let output = Command::new(binary)
        .args([
            "generate",
            "--binary",
            "fixture-cli-param-collision",
            "--orb-namespace",
            "jerus-org",
            "--output",
            out.path().to_str().unwrap(),
            "--no-record",
        ])
        .env("PATH", new_path)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "generate must succeed once the collision is resolved via an \
         orb_name override:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let command =
        std::fs::read_to_string(out.path().join("orb/src/commands/generate.yml")).unwrap();
    let job = std::fs::read_to_string(out.path().join("orb/src/jobs/generate.yml")).unwrap();
    for rendered in [&command, &job] {
        assert!(
            rendered.contains("output_name:"),
            "the restricted 'name' param must render under its 'orb_name' \
             override 'output_name':\n{rendered}"
        );
        assert!(
            rendered.contains("generate_name:"),
            "the genuinely-named 'generate_name' flag must keep its own \
             natural derived key, untouched by 'name''s override:\n{rendered}"
        );
    }
}

/// Prepends fixture-cli-param-collision's directory to `PATH` — the same
/// PATH-injection gen-circleci-orb needs to invoke a fixture as a bare-name
/// subprocess (see `generate_qualifies_a_real_ambiguous_subcommand_name`'s
/// identical pattern for fixture-cli-collision above).
#[cfg(feature = "test-fixtures")]
fn fixture_param_collision_path_env() -> std::ffi::OsString {
    let fixture_bin = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli-param-collision"));
    let fixture_dir = fixture_bin
        .parent()
        .expect("fixture-cli-param-collision binary path has a parent directory");
    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = std::env::split_paths(&existing_path).collect();
    paths.insert(0, fixture_dir.to_path_buf());
    std::env::join_paths(paths).expect("PATH entries are valid")
}

/// docs/configuration-guide.md's "Worked example" embeds the ACTUAL output of
/// running `generate` against `fixture-cli-param-collision` with the
/// documented `orb_name` override, not hand-copied YAML that can silently
/// drift from what the generator really produces. This regenerates that
/// exact scenario and asserts the doc's embedded blocks (delimited by
/// `<!-- worked-example:* -->` / `<!-- /worked-example:* -->` markers) are
/// byte-identical to the real output.
#[test]
#[cfg(feature = "test-fixtures")]
fn configuration_guide_worked_example_matches_real_generated_output() {
    let out = TempDir::new().unwrap();
    let binary = env!("CARGO_BIN_EXE_gen-circleci-orb");
    let new_path = fixture_param_collision_path_env();

    std::fs::write(
        out.path().join("gen-circleci-orb.toml"),
        r#"
[subcommand.generate.param.name]
orb_name = "output_name"
"#,
    )
    .unwrap();

    let output = Command::new(binary)
        .args([
            "generate",
            "--binary",
            "fixture-cli-param-collision",
            "--orb-namespace",
            "jerus-org",
            "--output",
            out.path().to_str().unwrap(),
            "--no-record",
        ])
        .env("PATH", new_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "generate failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let command =
        std::fs::read_to_string(out.path().join("orb/src/commands/generate.yml")).unwrap();
    let job = std::fs::read_to_string(out.path().join("orb/src/jobs/generate.yml")).unwrap();
    let job_invoke: String = job
        .lines()
        .skip_while(|l| !l.starts_with("- generate:"))
        .collect::<Vec<_>>()
        .join("\n");

    let docs = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/configuration-guide.md"
    ))
    .unwrap();

    assert_eq!(
        extract_marked_yaml_block(&docs, "worked-example:command").trim(),
        command.trim(),
        "docs/configuration-guide.md's embedded command YAML has drifted \
         from what generate() actually produces — regenerate the fixture's \
         output and paste it back into the docs"
    );
    assert_eq!(
        extract_marked_yaml_block(&docs, "worked-example:job-invoke").trim(),
        job_invoke.trim(),
        "docs/configuration-guide.md's embedded job invoke-step YAML has \
         drifted from what generate() actually produces — regenerate the \
         fixture's output and paste it back into the docs"
    );
}

/// Extracts and un-fences the YAML content between
/// `<!-- <marker> -->` / `<!-- /<marker> -->` HTML-comment delimiters in a
/// Markdown document.
#[cfg(feature = "test-fixtures")]
fn extract_marked_yaml_block(markdown: &str, marker: &str) -> String {
    let start_marker = format!("<!-- {marker} -->");
    let end_marker = format!("<!-- /{marker} -->");
    let start = markdown
        .find(&start_marker)
        .unwrap_or_else(|| panic!("start marker {start_marker:?} not found in docs"))
        + start_marker.len();
    let end = markdown[start..]
        .find(&end_marker)
        .unwrap_or_else(|| panic!("end marker {end_marker:?} not found in docs"))
        + start;
    markdown[start..end]
        .trim()
        .trim_start_matches("```yaml")
        .trim_end_matches("```")
        .trim()
        .to_string()
}

/// gen-circleci-orb#423: only an option declared by an ancestor (a clap
/// `global = true` flag) is genuinely shared across subcommands. Two
/// subcommands that each declare their own `--output` are independent
/// inputs that merely share a name.
#[test]
#[cfg(feature = "test-fixtures")]
fn parse_binary_marks_only_ancestor_declared_options_as_inherited() {
    let binary = env!("CARGO_BIN_EXE_fixture-cli-shared-params");
    let cli = gen_circleci_orb::help_parser::parse_binary(
        binary,
        &gen_circleci_orb::help_parser::ParseOptions::default(),
    )
    .expect("parse_binary must succeed against a real, well-formed CLI");

    for name in ["generate", "release"] {
        let sub = cli
            .subcommands
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("'{name}' must be discovered"));
        let param = |long: &str| {
            sub.parameters
                .iter()
                .find(|p| p.long_name == long)
                .unwrap_or_else(|| panic!("'{name}' must have --{long}: {:?}", sub.parameters))
        };
        assert!(
            param("config").inherited,
            "'{name} --config' is declared globally at the root, so it is inherited"
        );
        assert!(
            !param("output").inherited,
            "'{name} --output' is the subcommand's own option, not inherited"
        );
    }
}

/// Runs `generate` against fixture-cli-short-collision with a config holding
/// the given `(section, name)` `[subcommand.<section>.short_param]` entries
/// naming `-n`; returns the finished process and the temp dir.
#[cfg(feature = "test-fixtures")]
fn generate_short_collision(sections: &[(&str, &str)]) -> (std::process::Output, TempDir) {
    let out = TempDir::new().unwrap();
    let mut config = String::from(
        "[orb]\nbinary = \"fixture-cli-short-collision\"\nnamespaces = [\"jerus-org\"]\n",
    );
    for (section, name) in sections {
        config.push_str(&format!(
            "\n[subcommand.{section}.short_param]\nn = \"{name}\"\n"
        ));
    }
    let config_path = out.path().join("gen-circleci-orb.toml");
    std::fs::write(&config_path, config).unwrap();

    let fixture_bin = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli-short-collision"));
    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = std::env::split_paths(&existing_path).collect();
    paths.insert(0, fixture_bin.parent().unwrap().to_path_buf());
    let output = Command::new(env!("CARGO_BIN_EXE_gen-circleci-orb"))
        .args([
            "generate",
            "--config",
            config_path.to_str().unwrap(),
            "--output",
            out.path().to_str().unwrap(),
            "--no-record",
        ])
        .env("PATH", std::env::join_paths(paths).unwrap())
        .output()
        .unwrap();
    (output, out)
}

/// gen-circleci-orb#435: each colliding leaf is configured under the section
/// its effective name selects, so the nested `ci release` can name its own
/// short-only flag under `[subcommand.ci_release.short_param]`.
#[test]
#[cfg(feature = "test-fixtures")]
fn generate_names_each_colliding_leafs_short_only_flag_from_its_own_section() {
    let (output, out) =
        generate_short_collision(&[("release", "root_count"), ("ci_release", "nested_count")]);
    assert!(
        output.status.success(),
        "both leaves configured under their own section must succeed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let src = out.path().join("orb").join("src");
    for (script, env_var) in [
        ("release.sh", "GCO_ROOT_COUNT"),
        ("ci_release.sh", "GCO_NESTED_COUNT"),
    ] {
        let text = std::fs::read_to_string(src.join("scripts").join(script)).unwrap();
        assert!(
            text.contains(env_var),
            "{script} must use its OWN section's name ({env_var}):\n{text}"
        );
    }
}

/// The bare `[subcommand.release.short_param]` is the ROOT `release`'s
/// section. Naming the nested leaf's flag from it is the leak #435 removes.
#[test]
#[cfg(feature = "test-fixtures")]
fn generate_rejects_a_bare_short_param_section_leaking_onto_the_nested_leaf() {
    let (output, _out) = generate_short_collision(&[("release", "root_count")]);
    assert!(
        !output.status.success(),
        "the bare section must not silently name the nested leaf's flag"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("[subcommand.ci_release.short_param]"),
        "the error must say where the entry belongs:\n{stderr}"
    );
}

/// A `generate` run against `fixture-cli` in `dir` with auto-record configured,
/// as the managed `regenerate-orb` job runs it. `fork` makes it a build of a
/// forked pull request (`CIRCLE_PR_REPONAME` set); otherwise the CircleCI
/// variables are cleared, because CI's own environment would otherwise leak
/// into the run.
#[cfg(feature = "test-fixtures")]
fn generate_with_record_configured(dir: &std::path::Path, fork: bool) -> std::process::Output {
    let config_path = dir.join("gen-circleci-orb.toml");
    if !config_path.exists() {
        std::fs::write(
            &config_path,
            "[record]\nenabled = true\ngpg_key_env = \"BOT_GPG_KEY\"\n\
             gpg_trust_env = \"BOT_TRUST\"\nuser_name_env = \"BOT_USER_NAME\"\n\
             user_email_env = \"BOT_USER_EMAIL\"\nsigning_key_env = \"BOT_SIGN_KEY\"\n",
        )
        .unwrap();
    }
    let fixture_bin = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli"));
    let existing_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = std::env::split_paths(&existing_path).collect();
    paths.insert(0, fixture_bin.parent().unwrap().to_path_buf());
    let mut command = Command::new(env!("CARGO_BIN_EXE_gen-circleci-orb"));
    command
        .args([
            "generate",
            "--binary",
            "fixture-cli",
            "--orb-namespace",
            "jerus-org",
            "--output",
            dir.to_str().unwrap(),
        ])
        .env("PATH", std::env::join_paths(paths).unwrap())
        .env_remove("CIRCLE_BRANCH")
        .env_remove("CIRCLE_PR_REPONAME");
    if fork {
        command
            .env("CIRCLE_BRANCH", "pull/7")
            .env("CIRCLE_PR_REPONAME", "contributor-fork");
    }
    command.output().unwrap()
}

/// gen-circleci-orb#537: CI cannot record onto a fork's branch, so a
/// forked-PR build whose committed orb already matches the generator passes,
/// and records and writes nothing.
#[test]
#[cfg(feature = "test-fixtures")]
fn a_fork_build_with_an_orb_in_sync_passes_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    assert!(generate_with_record_configured(dir.path(), false)
        .status
        .success());
    let dockerfile = dir.path().join("orb/Dockerfile");
    let before = std::fs::read(&dockerfile).unwrap();

    let out = generate_with_record_configured(dir.path(), true);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("Forked pull request build: the committed orb matches the generator."),
        "{stdout}"
    );
    assert_eq!(std::fs::read(&dockerfile).unwrap(), before);
}

/// gen-circleci-orb#537: a forked-PR build whose committed orb differs from
/// the generator must fail, not regenerate it in the workspace and pass: pack
/// and review would then validate source the pull request does not commit. The
/// committed files are left as they were.
#[test]
#[cfg(feature = "test-fixtures")]
fn a_fork_build_with_drift_fails_and_leaves_the_orb_untouched() {
    let dir = TempDir::new().unwrap();
    assert!(generate_with_record_configured(dir.path(), false)
        .status
        .success());
    let job = dir.path().join("orb/src/jobs/build.yml");
    let mut edited = std::fs::read_to_string(&job).unwrap();
    edited.push_str("# hand edit\n");
    std::fs::write(&job, &edited).unwrap();

    let out = generate_with_record_configured(dir.path(), true);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "must fail on drift");
    assert!(
        stderr.contains("forked pull request")
            && stderr.contains("1 to update")
            && stderr.contains("Run `gen-circleci-orb generate` and commit the result"),
        "{stderr}"
    );
    assert_eq!(
        std::fs::read_to_string(&job).unwrap(),
        edited,
        "a fork build must not write"
    );
}

/// The contrast: the same drift on a regular (non-fork) build is regenerated,
/// as before.
#[test]
#[cfg(feature = "test-fixtures")]
fn a_regular_build_with_drift_still_regenerates() {
    let dir = TempDir::new().unwrap();
    assert!(generate_with_record_configured(dir.path(), false)
        .status
        .success());
    let job = dir.path().join("orb/src/jobs/build.yml");
    let original = std::fs::read_to_string(&job).unwrap();
    std::fs::write(&job, format!("{original}# hand edit\n")).unwrap();

    let out = generate_with_record_configured(dir.path(), false);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(std::fs::read_to_string(&job).unwrap(), original);
}

/// Without `[record]` the job never recorded, so a fork build is unchanged:
/// it regenerates into the workspace, as before.
#[test]
#[cfg(feature = "test-fixtures")]
fn a_fork_build_without_record_configured_still_regenerates() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("gen-circleci-orb.toml"), "[orb]\n").unwrap();
    assert!(generate_with_record_configured(dir.path(), false)
        .status
        .success());
    let job = dir.path().join("orb/src/jobs/build.yml");
    let original = std::fs::read_to_string(&job).unwrap();
    std::fs::write(&job, format!("{original}# hand edit\n")).unwrap();

    let out = generate_with_record_configured(dir.path(), true);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(std::fs::read_to_string(&job).unwrap(), original);
}

/// Run the built `gen-circleci-orb` in `dir` with `fixture-cli` on `PATH`.
#[cfg(feature = "test-fixtures")]
fn run_with_fixture(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    let fixture_dir = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli"))
        .parent()
        .unwrap();
    let mut paths = vec![fixture_dir.to_path_buf()];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    Command::new(env!("CARGO_BIN_EXE_gen-circleci-orb"))
        .args(args)
        .current_dir(dir)
        .env("PATH", std::env::join_paths(paths).unwrap())
        .output()
        .unwrap()
}

#[cfg(feature = "test-fixtures")]
fn assert_success(output: &std::process::Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(feature = "test-fixtures")]
const NAMED_ORB: &str = "[orb]\nbinary = \"fixture-cli\"\nname = \"renamed\"\n\
                         package = \"fixture-package\"\nnamespaces = [\"my-org\"]\n";

#[cfg(feature = "test-fixtures")]
#[test]
fn generate_takes_the_orb_name_from_the_config() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("gen-circleci-orb.toml"), NAMED_ORB).unwrap();

    assert_success(&run_with_fixture(dir.path(), &["generate", "--no-record"]));

    let read = |p: &str| std::fs::read_to_string(dir.path().join("orb").join(p)).unwrap();
    assert!(read("src/executors/default.yml").contains("jerusdp/renamed:"));
    assert!(read("src/examples/example.yml").contains("my-org/renamed@"));
    assert!(read("Dockerfile").contains("cargo install fixture-package --bin fixture-cli"));
}

#[cfg(feature = "test-fixtures")]
#[test]
fn init_wires_the_configured_name_and_package() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("gen-circleci-orb.toml"), NAMED_ORB).unwrap();
    let ci = dir.path().join(".circleci");
    std::fs::create_dir_all(&ci).unwrap();
    for (file, workflow) in [("config.yml", "validation"), ("release.yml", "release")] {
        std::fs::write(
            ci.join(file),
            format!("version: 2.1\nworkflows:\n  {workflow}:\n    jobs:\n      - build\n"),
        )
        .unwrap();
    }

    assert_success(&run_with_fixture(
        dir.path(),
        &[
            "init",
            "--public-orb-namespace",
            "my-org",
            "--build-workflow",
            "validation",
            "--release-workflow",
            "release",
            "--crate-tag-prefix",
            "fixture-package-v",
            "--docker-namespace",
            "my-docker-org",
        ],
    ));

    let wiring: String = std::fs::read_dir(&ci)
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert!(wiring.contains("orb_name: my-org/renamed"), "{wiring}");
    assert!(
        wiring.contains("package: fixture-package\n          binary: fixture-cli"),
        "{wiring}"
    );
    let config = std::fs::read_to_string(dir.path().join("gen-circleci-orb.toml")).unwrap();
    assert!(config.contains("name = \"renamed\""), "{config}");
}
