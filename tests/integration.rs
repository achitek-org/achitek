use assert_cmd::Command;
use std::{fs, time::Duration};

fn cli() -> Command {
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("achitek"));
    cmd.timeout(Duration::from_secs(10));
    cmd
}

fn source_fixture() -> tempfile::TempDir {
    let source = tempfile::tempdir().unwrap();
    fs::write(
        source.path().join("blueprints.toml"),
        "[rust]\npath = 'rust'\n",
    )
    .unwrap();
    fs::create_dir(source.path().join("rust")).unwrap();
    fs::write(source.path().join("rust/Achitekfile"), "").unwrap();
    fs::write(source.path().join("rust/README.md"), "A new project\n").unwrap();
    source
}

#[test]
fn help_describes_creation_and_local_sources() {
    let output = cli()
        .args(["--help"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let help = String::from_utf8(output).unwrap();
    assert!(help.contains("Create projects from templates"));
    assert!(!help.contains("copy"));
    assert!(!help.contains('╭'), "redirected help must remain plain");
    assert!(help.contains("A source repository or local directory is required."));
    assert!(help.contains("Omit --template or --destination"));
    assert!(help.contains("Achitek previews the files and asks for confirmation"));

    let output = cli()
        .args(["new", "--help"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let help = String::from_utf8(output).unwrap();
    for expected in [
        "<SOURCE>",
        "--template <NAME>",
        "--destination <PATH>",
        "./templates",
        "Must not already exist",
        "when omitted",
    ] {
        assert!(help.contains(expected), "missing {expected}: {help}");
    }
}

#[test]
fn rejects_removed_command_missing_source_and_invalid_flags() {
    for args in [
        vec!["copy", "./templates", "rust", "./app"],
        vec!["new"],
        vec!["new", "./templates", "rust", "./app"],
        vec!["new", "./templates", "--template"],
        vec!["new", "./templates", "--destination"],
        vec!["new", "./templates", "--unknown"],
    ] {
        cli().args(args).assert().code(2);
    }
}

// Subprocesses have no terminal. The failed prompt identifies the next interaction,
// without relying on a remote repository or hanging CI waiting for user input.
#[test]
fn only_omitted_inputs_are_prompted_and_confirmation_is_still_required() {
    let source = source_fixture();
    let output_dir = tempfile::tempdir().unwrap();
    let destination = output_dir.path().join("my-app");
    for (template_supplied, destination_supplied, expected_prompt) in [
        (false, false, "Select template:"),
        (false, true, "Select template:"),
        (true, false, "Destination"),
        (true, true, "Create project at"),
    ] {
        let mut cmd = cli();
        cmd.arg("new").arg(source.path());
        if template_supplied {
            cmd.args(["--template", "rust"]);
        }
        if destination_supplied {
            cmd.arg("--destination").arg(&destination);
        }
        // Exit code 1 is a runtime prompt failure, not a parsing error (2).
        let result = cmd.assert().code(1);
        let stderr = String::from_utf8_lossy(&result.get_output().stderr);
        assert!(stderr.contains(expected_prompt), "{stderr}");
        assert!(!destination.exists());
        if template_supplied && destination_supplied {
            let stdout = String::from_utf8_lossy(&result.get_output().stdout);
            assert!(stdout.contains("README.md"), "missing preview: {stdout}");
            assert!(stderr.contains("my-app"), "{stderr}");
        }
    }
}

#[test]
fn unknown_template_gives_actionable_help_before_prompting_for_destination() {
    let source = source_fixture();
    let result = cli()
        .arg("new")
        .arg(source.path())
        .args(["--template", "missing"])
        .assert()
        .code(1);
    let stderr = String::from_utf8_lossy(&result.get_output().stderr);
    assert!(
        stderr.contains("Template not found with name: missing"),
        "{stderr}"
    );
    assert!(stderr.contains("\nhelp: Check the template name or run `achitek new <source>` to select an available template."), "{stderr}");
    assert!(result.get_output().stdout.is_empty());
    assert!(!stderr.contains("caused by:"));
    assert!(!stderr.contains("list command"));
}

#[test]
fn existing_destination_is_rejected_without_modifying_it() {
    let source = source_fixture();
    let destination = tempfile::tempdir().unwrap();
    let sentinel = destination.path().join("keep.txt");
    fs::write(&sentinel, "keep me").unwrap();
    let result = cli()
        .arg("new")
        .arg(source.path())
        .arg("--destination")
        .arg(destination.path())
        .assert()
        .code(1);
    let stderr = String::from_utf8_lossy(&result.get_output().stderr);
    assert!(
        stderr.starts_with("error: Destination already exists"),
        "{stderr}"
    );
    assert!(
        stderr.contains("\nhelp: Choose a different destination or remove the existing path."),
        "{stderr}"
    );
    assert!(result.get_output().stdout.is_empty());
    assert!(!stderr.contains("caused by:"));
    assert_eq!(fs::read_to_string(sentinel).unwrap(), "keep me");
    assert_eq!(fs::read_dir(destination.path()).unwrap().count(), 1);
}

fn failure(source: &std::path::Path) -> String {
    let output = tempfile::tempdir().unwrap();
    let result = cli()
        .arg("new")
        .arg(source)
        .args(["--template", "rust", "--destination"])
        .arg(output.path().join("project"))
        .assert()
        .code(1);
    assert!(!output.path().join("project").exists());
    let stderr = String::from_utf8_lossy(&result.get_output().stderr).into_owned();
    // Inquire can write a partial prompt before input initialization fails when
    // the test runner has a controlling terminal, even with captured output.
    assert!(stderr.contains("error: "), "{stderr}");
    assert!(stderr.contains("\n  caused by: "), "{stderr}");
    assert!(stderr.contains("\nhelp: "), "{stderr}");
    assert!(!stderr.contains("achitek::"), "{stderr}");
    let stdout = String::from_utf8_lossy(&result.get_output().stdout);
    assert!(!stdout.contains("error: "));
    assert!(!stdout.contains("help: "));
    stderr
}

#[test]
fn unreadable_source_has_guidance_and_preserves_file_error_chain() {
    let source = tempfile::tempdir().unwrap();
    let report = failure(source.path());
    for expected in [
        "error: could not load the template source",
        "I/O error within source domain",
        "reading a file",
        "blueprints.toml",
        "help:",
        "For a local source",
    ] {
        assert!(report.contains(expected), "missing {expected}: {report}");
    }
}

#[test]
fn invalid_source_manifest_has_specific_error_and_help() {
    let source = source_fixture();
    fs::write(source.path().join("blueprints.toml"), "[rust").unwrap();
    let report = failure(source.path());
    for expected in [
        "error: invalid template source configuration",
        "Unable to parse toml file",
        "Fix blueprints.toml",
    ] {
        assert!(report.contains(expected), "missing {expected}: {report}");
    }
}

#[test]
fn missing_and_invalid_question_files_have_configuration_guidance() {
    let cyclic_prompts = r#"
blueprint {
  version = "1.0.0"
  name = "test"
}
prompt "first" {
  type = string
  depends_on = second
}
prompt "second" {
  type = string
  depends_on = first
}
    "#;
    for invalid_contents in [None, Some(cyclic_prompts)] {
        let source = source_fixture();
        let path = source.path().join("rust/Achitekfile");
        match invalid_contents {
            None => fs::remove_file(path).unwrap(),
            Some(contents) => fs::write(path, contents).unwrap(),
        }
        let report = failure(source.path());
        assert!(
            report.contains("error: could not load the template questions"),
            "{report}"
        );
        assert!(report.contains("readable Achitekfile"), "{report}");
        let expected_cause = if invalid_contents.is_some() {
            "cycle detected in prompt dependencies"
        } else {
            "failed to load prompt configuration"
        };
        assert!(report.contains(expected_cause), "{report}");
        assert!(
            !report.contains("error: could not generate the project files"),
            "{report}"
        );
    }
}

#[test]
fn confirmation_without_a_terminal_has_prompt_guidance() {
    let source = source_fixture();
    let report = failure(source.path());
    for expected in [
        "error: could not complete an interactive prompt",
        "Create project at",
        "interactive terminal",
    ] {
        assert!(report.contains(expected), "missing {expected}: {report}");
    }
}

#[test]
fn invalid_template_has_generation_guidance_and_rendering_cause() {
    let source = source_fixture();
    fs::write(source.path().join("rust/README.md.tera"), "{% if %}").unwrap();
    let report = failure(source.path());
    for expected in [
        "error: could not generate the project files",
        "failed to load template files",
        "README.md.tera",
        "Check template syntax",
    ] {
        assert!(report.contains(expected), "missing {expected}: {report}");
    }
}
