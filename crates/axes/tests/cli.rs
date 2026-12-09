#![allow(missing_docs)]

use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

fn command(arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_axes"));
    command.args(arguments);
    command
}

fn axes(arguments: &[&str]) -> Output {
    command(arguments).output().unwrap()
}

fn axes_stdin(arguments: &[&str], input: &str) -> Output {
    let mut child = command(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn fixture(config: &str) -> (TempDir, String) {
    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("params.toml");
    fs::write(&config_path, config).unwrap();
    (directory, config_path.to_string_lossy().into_owned())
}

#[track_caller]
fn assert_stdout(output: Output, expected: &str) {
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

#[track_caller]
fn assert_failure(output: Output, code: i32, message: &str) {
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(code), "{stderr}");
    assert!(output.stdout.is_empty(), "{stderr}");
    assert!(stderr.contains(message), "{stderr}");
}

const TARGETS: &str = "\
[target]
zz = \"wasm32\"
aa = \"x86_64\"

[profile]
aa = \"release\"
zz = \"dev\"
";

#[test]
fn prints_one_line_per_command() {
    let (_directory, config) = fixture(TARGETS);

    assert_stdout(
        axes(&[
            &config,
            "--",
            "cargo",
            "build",
            "--target",
            "%{file:target/*}",
        ]),
        "cargo build --target wasm32\ncargo build --target x86_64\n",
    );
}

#[test]
fn key_placeholders_print_as_one_quoted_argument() {
    let (_directory, config) = fixture("[m]\n\"a b\" = \"1\"\nc = \"2\"\n");

    assert_stdout(
        axes(&[&config, "--", "echo", "%{file:m/*|key}=%{file:m/*}"]),
        "echo 'a b=1'\necho 'c=2'\n",
    );
}

#[test]
fn prints_a_blank_line_for_an_empty_template() {
    let (_directory, config) = fixture("name = \"x\"\n");

    assert_stdout(axes(&[&config]), "\n");
}

/// Parses JSON Lines output: one array of strings per `\n`-terminated line.
#[track_caller]
fn json_lines(output: Output) -> Vec<Vec<String>> {
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.is_empty() || stdout.ends_with('\n'), "{stdout:?}");
    stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn json_prints_one_argv_array_per_line_in_order() {
    let output = axes_stdin(
        &[
            "-",
            "--json",
            "--",
            "%{file:program/*}",
            "%{file:text}",
            "",
            "--json",
        ],
        r#"{"program":{"zz":"first","aa":"second"},"text":"a b\u0000\"é"}"#,
    );
    assert_eq!(
        json_lines(output),
        [
            ["first", "a b\0\"é", "", "--json"],
            ["second", "a b\0\"é", "", "--json"],
        ],
    );
}

#[test]
fn json_lines_are_compact_arrays_without_an_outer_array() {
    let (_directory, config) = fixture(TARGETS);

    assert_stdout(
        axes(&[&config, "--json", "--", "cargo", "%{file:target/*}"]),
        "[\"cargo\",\"wasm32\"]\n[\"cargo\",\"x86_64\"]\n",
    );
}

#[test]
fn json_keeps_a_value_with_a_newline_on_one_line() {
    let (_directory, config) = fixture("text = [\"a\\nb\", \"c\\r\\nd\"]\n");

    let output = axes(&[&config, "--json", "--", "echo", "%{file:text/*}"]);
    assert_eq!(
        String::from_utf8(output.stdout.clone()).unwrap(),
        "[\"echo\",\"a\\nb\"]\n[\"echo\",\"c\\r\\nd\"]\n",
    );
    assert_eq!(json_lines(output), [["echo", "a\nb"], ["echo", "c\r\nd"]],);
}

#[test]
fn json_prints_one_empty_array_for_an_empty_template() {
    let (_directory, config) = fixture("");

    assert_stdout(axes(&[&config, "--json"]), "[]\n");
}

#[test]
fn json_prints_nothing_when_expansion_fails() {
    let (_directory, config) = fixture("[t]\na = \"1\"\nb = \"2\"\n");

    assert_failure(
        axes(&[
            &config,
            "--json",
            "--",
            "echo",
            "%{file:t/*}",
            "%{file:missing}",
        ]),
        1,
        "missing",
    );
}

#[test]
fn quotes_values_and_keeps_argument_boundaries() {
    let (_directory, config) = fixture("text = \"a b\"\n");

    assert_stdout(
        axes(&[&config, "--", "echo", "%{file:text}"]),
        "echo 'a b'\n",
    );
}

#[test]
fn a_later_double_dash_is_a_template_word() {
    let (_directory, config) = fixture("");

    assert_stdout(
        axes(&[&config, "--", "echo", "--", "--check"]),
        "echo -- --check\n",
    );
}

#[test]
fn a_shared_index_pairs_and_different_indices_cross() {
    let (_directory, config) = fixture(TARGETS);

    assert_stdout(
        axes(&[
            &config,
            "--",
            "echo",
            "%i{file:target/*}",
            "%i{file:profile/*}",
        ]),
        "echo wasm32 dev\necho x86_64 release\n",
    );
    assert_stdout(
        axes(&[
            &config,
            "--",
            "echo",
            "%i{file:target/*}",
            "%j{file:profile/*}",
        ]),
        "echo wasm32 release\necho wasm32 dev\necho x86_64 release\necho x86_64 dev\n",
    );
}

#[test]
fn the_order_flag_names_the_outermost_index_first() {
    let words = ["--", "echo", "%i{Hi,Hello}", "%j{World,Brazil}"];

    assert_stdout(
        axes(&words),
        "echo Hi World\necho Hi Brazil\necho Hello World\necho Hello Brazil\n",
    );
    for flag in ["-o", "--order"] {
        let mut arguments = vec![flag, "ji"];
        arguments.extend(words);
        assert_stdout(
            axes(&arguments),
            "echo Hi World\necho Hello World\necho Hi Brazil\necho Hello Brazil\n",
        );
    }
    assert_failure(
        axes(&["-o", "j", "--", "echo", "%i{a,b}", "%j{x,y}"]),
        1,
        "the order `j` must name each of the template's indices `ij` once",
    );
}

#[test]
fn an_invalid_order_is_a_usage_error() {
    for order in ["iI", "ii", ""] {
        let output = axes(&["-o", order, "--", "echo", "%i{a,b}"]);
        assert_eq!(output.status.code(), Some(2), "{order:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("--order"),
            "{order:?}"
        );
    }
}

#[test]
fn json_output_takes_indices() {
    assert_stdout(
        axes(&["--json", "--", "echo", "%i{a,b}", "%i{x,y}"]),
        "[\"echo\",\"a\",\"x\"]\n[\"echo\",\"b\",\"y\"]\n",
    );
}

#[test]
fn check_is_silent_and_still_requires_indices() {
    let (_directory, config) = fixture(TARGETS);

    assert_stdout(axes(&[&config, "--check"]), "");
    assert_stdout(
        axes(&[
            &config,
            "--check",
            "--",
            "echo",
            "%i{file:target/*}",
            "%i{file:profile/*}",
        ]),
        "",
    );
    assert_failure(
        axes(&[
            &config,
            "--check",
            "--",
            "echo",
            "%{file:target/*}",
            "%{file:profile/*}",
        ]),
        1,
        "need an index, as in `%i{...}` and `%j{...}`",
    );
}

#[test]
fn invalid_templates_report_the_argument_and_offset() {
    let (_directory, config) = fixture("");

    assert_failure(
        axes(&[&config, "--", "echo", "%{file:a//b}"]),
        1,
        "argument 1 at byte 9",
    );
}

#[test]
fn invalid_values_report_the_path() {
    let (_directory, config) = fixture("[target.zz]\nname = 1\n");

    for arguments in [
        vec![config.as_str(), "--", "%{file:target/*}"],
        vec![config.as_str(), "--check", "--", "%{file:target/*}"],
        vec![config.as_str(), "--json", "--", "%{file:target/*}"],
    ] {
        assert_failure(axes(&arguments), 1, "target/zz");
    }
}

#[test]
fn an_invalid_file_is_reported_before_a_bad_template() {
    let (_directory, config) = fixture("not toml");

    assert_failure(axes(&[&config, "--", "%{file:"]), 1, "failed to parse");
}

#[test]
fn an_unquotable_value_prints_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("params.json");
    fs::write(&config, r#"{"text":{"zz":"ok","aa":"a\u0000b"}}"#).unwrap();

    assert_failure(
        axes(&[config.to_str().unwrap(), "--", "echo", "%{file:text/*}"]),
        1,
        "shell syntax",
    );
}

#[test]
fn conflicting_modes_are_usage_errors() {
    let (_directory, config) = fixture("");

    for flags in [
        &["--json", "--check"][..],
        &["-s", "loop"],
        &["--strategy", "matrix"],
        &["-j", "1"],
        &["--jobs", "2"],
        &["-n"],
        &["--keep-going"],
        &["--progress"],
        &["--log-dir", "logs"],
        &["--exec=true"],
    ] {
        let mut arguments = vec![config.as_str()];
        arguments.extend(flags);
        assert_eq!(axes(&arguments).status.code(), Some(2), "{flags:?}");
    }
}

#[test]
fn reads_standard_input_by_content() {
    assert_stdout(
        axes_stdin(&["-", "--", "echo", "%{file:name}"], "name = \"a b\"\n"),
        "echo 'a b'\n",
    );
    assert_stdout(
        axes_stdin(&["-", "--", "echo", "%{file:*}"], r#"{"zz":1,"aa":2}"#),
        "echo 1\necho 2\n",
    );
    assert_stdout(
        axes_stdin(&["-", "--", "echo", "%{file:a/*}"], "[a]\nzz = 1\naa = 2\n"),
        "echo 1\necho 2\n",
    );
    assert_failure(
        axes_stdin(&["-", "--", "echo", "%{file:*}"], "[1, 2,"),
        1,
        "failed to parse JSON configuration `-`",
    );
}

#[test]
fn reads_an_extensionless_path_by_content() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("params");
    fs::write(&path, "name = \"a b\"\n").unwrap();
    let path = path.to_str().unwrap();

    assert_stdout(axes(&[path, "--", "echo", "%{file:name}"]), "echo 'a b'\n");
}

#[test]
fn format_is_not_an_option() {
    let (_directory, config) = fixture("name = \"x\"\n");

    assert_eq!(axes(&[&config, "--format", "toml"]).status.code(), Some(2));
}

#[test]
fn config_is_optional() {
    assert_stdout(axes(&[]), "\n");
    assert_stdout(axes(&["--json"]), "[]\n");
    assert_failure(
        axes(&["--", "echo", "%{file:x}"]),
        1,
        "`%{file:x}` selects from the file, but no file was given",
    );
    assert_stdout(
        axes(&["--", "cargo", "%{fmt,clippy}"]),
        "cargo fmt\ncargo clippy\n",
    );
}

#[test]
fn inline_lists_and_the_file_combine() {
    let (_directory, config) = fixture("[t]\nlinux = \"l\"\nmac = \"m\"\n");

    assert_stdout(
        axes(&[&config, "--", "echo", "%i{fast,slow}", "%i{file:t/*}"]),
        "echo fast l\necho slow m\n",
    );
    assert_failure(
        axes(&[&config, "--", "echo", "%{t/*}"]),
        1,
        "start the placeholder with `file:`",
    );
}

#[test]
fn an_escaped_dot_names_a_key_that_contains_one() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("params.json");
    fs::write(&config, r#"{"a.b":{"c":"hit"},"a":{"b":"miss"}}"#).unwrap();

    assert_stdout(
        axes(&[config.to_str().unwrap(), "--", "echo", r"%{file:a.b/c}"]),
        "echo hit\n",
    );
}

#[test]
fn json_arguments_pass_through_without_escaping() {
    let (_directory, config) = fixture("");

    assert_stdout(
        axes(&[&config, "--", "echo", r#"{"a":1}"#]),
        "echo '{\"a\":1}'\n",
    );
}

#[test]
fn placeholders_that_differ_only_by_a_redundant_escape_share_an_axis() {
    let (_directory, config) = fixture("[a]\nx = \"1\"\ny = \"2\"\n");

    for words in [
        ["%{file:a/*}", r"%{file:\a/*}"],
        ["%i{file:a/*}", r"%i{file:\a/*}"],
    ] {
        let mut arguments = vec![config.as_str(), "--", "echo"];
        arguments.extend(words);
        assert_stdout(axes(&arguments), "echo 1 1\necho 2 2\n");
    }
}

#[test]
fn patterns_too_large_to_match_together_fail_cleanly() {
    let (_directory, config) = fixture("");
    let words: Vec<String> = (0..8)
        .map(|index| format!("%{{file:k{index}/{}}}", "[!a]".repeat(30_000)))
        .collect();
    let mut arguments = vec![config.as_str(), "--", "echo"];
    arguments.extend(words.iter().map(String::as_str));

    let output = axes(&arguments);
    assert!(output.stderr.len() < 200, "{} bytes", output.stderr.len());
    assert_failure(
        output,
        1,
        "the template's 8 patterns are too large to match together",
    );
}
