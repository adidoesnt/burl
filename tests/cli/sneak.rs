use std::fs;
use std::os::unix::fs::PermissionsExt;

use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;

const SNEAK_FIXTURE_BASE_PATH: &str = "tests/fixtures/sneak";
const INPUTS: [&str; 6] = [
    "empty.txt",
    "no-newline.txt",
    "one.txt",
    "three.txt",
    "twelve.txt",
    "two.txt",
];
// Order matters: file headers in the expected output follow this order.
const ALL: [&str; 5] = [
    "empty.txt",
    "one.txt",
    "three.txt",
    "no-newline.txt",
    "twelve.txt",
];

fn input_path(name: &str) -> String {
    format!("{}/inputs/{}", SNEAK_FIXTURE_BASE_PATH, name)
}

/// Expected outputs are compared as raw bytes: `-c` can split a multibyte
/// character (one.txt.c1.out) or a \r\n pair, so they aren't always UTF-8.
fn expected(name: &str) -> Vec<u8> {
    let path = format!("{}/expected/{}", SNEAK_FIXTURE_BASE_PATH, name);
    fs::read(&path).unwrap_or_else(|_| panic!("Failed to read fixture {}", path))
}

fn run_sneak(args: &[&str], stdin: Option<&[u8]>) -> Vec<u8> {
    let mut cmd = Command::cargo_bin("sneak").unwrap();
    cmd.args(args);
    if let Some(input) = stdin {
        cmd.write_stdin(input);
    }
    let output = cmd.output().expect("Failed to run sneak");
    assert!(output.status.success(), "sneak {:?} exited with failure", args);
    output.stdout
}

/// Compares bytes, but shows a readable diff on failure.
fn assert_bytes_eq(got: &[u8], want: &[u8], context: &str) {
    assert_eq!(
        String::from_utf8_lossy(got),
        String::from_utf8_lossy(want),
        "mismatch for {}",
        context
    );
    assert!(got == want, "byte mismatch for {}", context);
}

/// Runs sneak on every input file with the given flags and compares against
/// expected/<file><suffix>.
fn check_each_input(flags: &[&str], suffix: &str) {
    for name in INPUTS {
        let path = input_path(name);
        let mut args = flags.to_vec();
        args.push(&path);

        let output = run_sneak(&args, None);
        let want = expected(&format!("{}{}", name, suffix));
        assert_bytes_eq(&output, &want, &format!("sneak {:?}", args));
    }
}

/// Runs sneak on one input file with the given flags.
fn check_one_input(flags: &[&str], name: &str, expected_name: &str) {
    let path = input_path(name);
    let mut args = flags.to_vec();
    args.push(&path);

    let output = run_sneak(&args, None);
    assert_bytes_eq(&output, &expected(expected_name), &format!("sneak {:?}", args));
}

/// Runs sneak on all of ALL at once with the given flags.
fn check_all_inputs(flags: &[&str], expected_name: &str) {
    let paths: Vec<String> = ALL.iter().map(|n| input_path(n)).collect();
    let mut args = flags.to_vec();
    args.extend(paths.iter().map(String::as_str));

    let output = run_sneak(&args, None);
    assert_bytes_eq(&output, &expected(expected_name), &format!("sneak {:?}", args));
}

// Single files

#[test]
fn prints_first_ten_lines_by_default() {
    check_each_input(&[], ".out");
}

#[test]
fn prints_first_k_lines() {
    for k in ["0", "1", "2", "3", "100"] {
        check_each_input(&["-n", k], &format!(".n{}.out", k));
    }
}

#[test]
fn prints_first_k_bytes() {
    for k in ["0", "1", "12", "100"] {
        check_each_input(&["-c", k], &format!(".c{}.out", k));
    }
}

#[test]
fn last_of_bytes_and_lines_wins() {
    check_one_input(&["-c", "5", "-n", "2"], "twelve.txt", "twelve.txt.c5n2.out");
    check_one_input(&["-n", "2", "-c", "5"], "twelve.txt", "twelve.txt.n2c5.out");
}

#[test]
fn verbose_prints_header_for_single_file() {
    check_one_input(&["-v"], "two.txt", "two.txt.v.out");
}

#[test]
fn quiet_single_file_has_no_header() {
    check_one_input(&["-q"], "two.txt", "two.txt.q.out");
}

// Multiple files

#[test]
fn prints_headers_between_multiple_files() {
    check_all_inputs(&[], "all.out");
}

#[test]
fn prints_first_k_lines_of_multiple_files() {
    check_all_inputs(&["-n", "1"], "all.n1.out");
}

#[test]
fn prints_first_k_bytes_of_multiple_files() {
    check_all_inputs(&["-c", "12"], "all.c12.out");
}

#[test]
fn last_of_bytes_and_lines_wins_for_multiple_files() {
    check_all_inputs(&["-c", "5", "-n", "1"], "all.c5n1.out");
}

#[test]
fn quiet_suppresses_headers() {
    check_all_inputs(&["-q", "-n", "2"], "all.q.out");
}

#[test]
fn verbose_prints_headers() {
    check_all_inputs(&["-v", "-n", "2"], "all.v.out");
}

#[test]
fn last_of_quiet_and_verbose_wins() {
    check_all_inputs(&["-q", "-v", "-n", "2"], "all.qv.out");
    check_all_inputs(&["-v", "-q", "-n", "2"], "all.vq.out");
}

// stdin

#[test]
fn reads_from_stdin() {
    let input = fs::read(input_path("twelve.txt")).unwrap();
    for (flags, suffix) in [
        (vec![], ".stdin.out"),
        (vec!["-n", "2"], ".n2.stdin.out"),
        (vec!["-c", "5"], ".c5.stdin.out"),
        (vec!["-v"], ".v.stdin.out"),
    ] {
        let output = run_sneak(&flags, Some(&input));
        let want = expected(&format!("twelve.txt{}", suffix));
        assert_bytes_eq(&output, &want, &format!("sneak {:?} < stdin", flags));
    }
}

#[test]
fn dash_reads_from_stdin() {
    let input = fs::read(input_path("twelve.txt")).unwrap();
    let output = run_sneak(&["-"], Some(&input));
    assert_bytes_eq(&output, &expected("twelve.txt.stdin.out"), "sneak - < stdin");
}

// Errors

#[test]
fn fails_on_missing_file() {
    Command::cargo_bin("sneak")
        .unwrap()
        .arg(input_path("does-not-exist.txt"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("does-not-exist.txt"));
}

#[test]
fn fails_on_unreadable_file() {
    // Git doesn't store "no read" permissions, so set them here.
    let path = input_path("cant-touch-this.txt");
    let original = fs::metadata(&path).unwrap().permissions();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();

    let result = Command::cargo_bin("sneak").unwrap().arg(&path).assert();

    fs::set_permissions(&path, original).unwrap();
    result
        .failure()
        .stderr(predicate::str::contains("cant-touch-this.txt"));
}

#[test]
fn fails_on_invalid_counts() {
    for args in [["-n", "abc"], ["-n", "-1"], ["-c", "abc"], ["-c", "-1"]] {
        Command::cargo_bin("sneak")
            .unwrap()
            .args(args)
            .arg(input_path("two.txt"))
            .assert()
            .failure()
            .stderr(predicate::str::is_empty().not());
    }
}
