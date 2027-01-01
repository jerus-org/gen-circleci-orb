#[test]
fn cli_tests() {
    let cases = trycmd::TestCases::new();
    // `init --gen-circleci-orb-version` defaults to this crate's own version, so
    // snapshots assert it exactly without being edited on every release.
    cases
        .insert_var("[VERSION]", env!("CARGO_PKG_VERSION"))
        .expect("[VERSION] is a valid trycmd variable name");
    cases.case("tests/cmd/*.trycmd").register_bin(
        "gen-circleci-orb",
        std::path::Path::new(env!("CARGO_BIN_EXE_gen-circleci-orb")),
    );

    // Fails while loading the config, before any binary is introspected, so it
    // needs no fixture (#502).
    cases
        .case("tests/cmd/generate_unknown_job_group_key.toml")
        .register_bin(
            "gen-circleci-orb",
            std::path::Path::new(env!("CARGO_BIN_EXE_gen-circleci-orb")),
        );

    // `config validate` reads only the config file, so it needs no fixture (#449).
    for case in [
        "config_validate_stale",
        "config_validate_clean",
        "config_validate_bad_name",
    ] {
        cases.case(format!("tests/cmd/{case}.toml")).register_bin(
            "gen-circleci-orb",
            std::path::Path::new(env!("CARGO_BIN_EXE_gen-circleci-orb")),
        );
    }

    // fixture-cli is a test-only binary (required-features = ["test-fixtures"]) —
    // env!("CARGO_BIN_EXE_fixture-cli") only resolves when that feature built it,
    // so this whole case (and the bin registration it depends on) is compiled out
    // otherwise rather than breaking a plain `cargo test`.
    #[cfg(feature = "test-fixtures")]
    {
        // `generate` invokes `fixture-cli --help` as a bare-name subprocess (a real
        // PATH lookup, not something trycmd's register_bin propagates into a
        // grandchild process) — so fixture-cli's own directory has to be on the
        // spawned gen-circleci-orb process's PATH for that nested exec to resolve.
        // `TestCases::env` sets this per-command (via Command::envs, inherited by
        // default) rather than mutating the whole test binary's process
        // environment, so no unsafe std::env::set_var is needed.
        let fixture_bin = std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli"));
        let fixture_dir = fixture_bin
            .parent()
            .expect("fixture-cli binary path has a parent directory");
        let existing_path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths: Vec<_> = std::env::split_paths(&existing_path).collect();
        paths.insert(0, fixture_dir.to_path_buf());
        let new_path = std::env::join_paths(paths).expect("PATH entries are valid");
        cases.env("PATH", new_path.to_string_lossy().into_owned());

        cases.case("tests/cmd/generate_fixture.toml").register_bin(
            "fixture-cli",
            std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli")),
        );

        // A rich job group that leaves options of `build` unaddressed (#501).
        cases
            .case("tests/cmd/generate_fixture_options.toml")
            .register_bin(
                "fixture-cli",
                std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli")),
            );

        // A step `when` that is not on a `run` step, or not a CircleCI value (#503).
        cases
            .case("tests/cmd/generate_fixture_when.toml")
            .register_bin(
                "fixture-cli",
                std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli")),
            );

        // `with` on a built-in that takes none, a missing `path`, and a
        // `condition` naming an undeclared parameter (#527).
        cases
            .case("tests/cmd/generate_fixture_builtin_with.toml")
            .register_bin(
                "fixture-cli",
                std::path::Path::new(env!("CARGO_BIN_EXE_fixture-cli")),
            );
    }
}
