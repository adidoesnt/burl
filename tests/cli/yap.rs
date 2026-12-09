use std::fs;

use assert_cmd::Command;
use pretty_assertions::assert_eq;

const YAP_FIXTURE_BASE_PATH: &str = "tests/fixtures/yap";
const INPUTS: [&str; 4] = ["empty.txt", "fox.txt", "spiders.txt", "the-bustle.txt"];

fn input_path(name: &str) -> String {
    format!("{}/inputs/{}", YAP_FIXTURE_BASE_PATH, name)
}

fn expected(name: &str) -> String {
    let path = format!("{}/expected/{}", YAP_FIXTURE_BASE_PATH, name);
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("Failed to read fixture {}", path))
}

fn run_yap(args: &[&str], stdin: Option<&str>) -> String {
    let mut cmd = Command::cargo_bin("yap").unwrap();
    cmd.args(args);
    if let Some(input) = stdin {
        cmd.write_stdin(input);
    }
    let output = cmd.output().expect("Failed to run yap");
    assert!(output.status.success(), "yap {:?} exited with failure", args);
    String::from_utf8(output.stdout).expect("Invalid UTF8")
}

/// Runs yap on every input file with the given flags and compares against
/// expected/<file><suffix>.
fn check_each_input(flags: &[&str], suffix: &str) {
    for name in INPUTS {
        let path = input_path(name);
        let mut args = flags.to_vec();
        args.push(&path);

        let output = run_yap(&args, None);
        let want = expected(&format!("{}{}", name, suffix));
        assert_eq!(output, want, "mismatch for yap {:?}", args);
    }
}

/// Runs yap on all input files at once with the given flags.
fn check_all_inputs(flags: &[&str], expected_name: &str) {
    let paths: Vec<String> = INPUTS.iter().map(|n| input_path(n)).collect();
    let mut args = flags.to_vec();
    args.extend(paths.iter().map(String::as_str));

    let output = run_yap(&args, None);
    assert_eq!(output, expected(expected_name), "mismatch for yap {:?}", args);
}

#[test]
fn prints_each_file() {
    check_each_input(&[], ".out");
}

#[test]
fn numbers_all_lines_of_each_file() {
    check_each_input(&["-n"], ".n.out");
}

#[test]
fn numbers_nonblank_lines_of_each_file() {
    check_each_input(&["-b"], ".b.out");
}

#[test]
fn nonblank_supersedes_number_all() {
    check_each_input(&["-n", "-b"], ".nb.out");
}

#[test]
fn prints_multiple_files() {
    check_all_inputs(&[], "all.out");
}

#[test]
fn numbers_continue_across_files() {
    check_all_inputs(&["-n"], "all.n.out");
}

#[test]
fn nonblank_numbers_continue_across_files() {
    check_all_inputs(&["-b"], "all.b.out");
}

#[test]
fn reads_from_stdin() {
    let input = fs::read_to_string(input_path("the-bustle.txt")).unwrap();
    for (flags, suffix) in [
        (vec![], ".stdin.out"),
        (vec!["-n"], ".n.stdin.out"),
        (vec!["-b"], ".b.stdin.out"),
    ] {
        let output = run_yap(&flags, Some(&input));
        let want = expected(&format!("the-bustle.txt{}", suffix));
        assert_eq!(output, want, "mismatch for yap {:?} < stdin", flags);
    }
}

#[test]
fn dash_reads_from_stdin() {
    let input = fs::read_to_string(input_path("the-bustle.txt")).unwrap();
    let output = run_yap(&["-"], Some(&input));
    assert_eq!(output, expected("the-bustle.txt.stdin.out"));
}
