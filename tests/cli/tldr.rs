use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;

const TLDR_FIXTURE_BASE_PATH: &str = "tests/fixtures/tldr";
const INPUTS: [&str; 3] = [
    "empty.txt",
    "fox.txt",
    "atlamal.txt"
];

fn input_path(name: &str) -> String {
    format!("{}/inputs/{}", TLDR_FIXTURE_BASE_PATH, name)
}

/// Expected outputs are read as raw bytes, since filenames in them
/// aren't guaranteed to be UTF-8.
fn expected(name: &str) -> Vec<u8> {
    let path = format!("{}/expected/{}", TLDR_FIXTURE_BASE_PATH, name);
    fs::read(&path).unwrap_or_else(|_| panic!("Failed to read fixture {}", path))
}

fn run_tldr(args: &[&str], stdin: Option<&[u8]>) -> Vec<u8> {
    let mut cmd = Command::cargo_bin("tldr").unwrap();
    cmd.args(args);
    if let Some(input) = stdin {
        cmd.write_stdin(input);
    }
    let output = cmd.output().expect("Failed to run tldr");
    assert!(output.status.success(), "tldr {:?} exited with failure", args);
    output.stdout
}

// Order matters: rows in the expected output follow this order.
const ALL: [&str; 3] = ["atlamal.txt", "empty.txt", "fox.txt"];

/// Every non-empty combination of -l, -w, -c, -m, in the order mk-outs.sh
/// writes them. The flags string doubles as the expected file suffix.
const COMBOS: [&str; 15] = [
    "l", "w", "c", "m", "lw", "lc", "lm", "wc", "wm", "cm", "lwc", "lwm", "lcm", "wcm", "lwcm",
];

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

/// Runs tldr on every input file with the given flags and compares against
/// expected/<file><suffix>.
fn check_each_input(flags: &[&str], suffix: &str) {
    for name in INPUTS {
        check_one_input(flags, name, &format!("{}{}", name, suffix));
    }
}

/// Runs tldr on one input file with the given flags.
fn check_one_input(flags: &[&str], name: &str, expected_name: &str) {
    let path = input_path(name);
    let mut args = flags.to_vec();
    args.push(&path);

    let output = run_tldr(&args, None);
    assert_bytes_eq(&output, &expected(expected_name), &format!("tldr {:?}", args));
}

/// Runs tldr on all of ALL at once with the given flags.
fn check_all_inputs(flags: &[&str], expected_name: &str) {
    let paths: Vec<String> = ALL.iter().map(|n| input_path(n)).collect();
    let mut args = flags.to_vec();
    args.extend(paths.iter().map(String::as_str));

    let output = run_tldr(&args, None);
    assert_bytes_eq(&output, &expected(expected_name), &format!("tldr {:?}", args));
}

/// Pipes an input file into tldr's stdin.
fn check_stdin(flags: &[&str], name: &str, expected_name: &str) {
    let input = fs::read(input_path(name)).unwrap();
    let output = run_tldr(flags, Some(&input));
    assert_bytes_eq(&output, &expected(expected_name), &format!("tldr {:?} < {}", flags, name));
}

// Single files

#[test]
fn prints_lines_words_bytes_by_default() {
    check_each_input(&[], ".out");
}

#[test]
fn prints_selected_counts_for_every_flag_combination() {
    for combo in COMBOS {
        let flag = format!("-{}", combo);
        check_each_input(&[&flag], &format!(".{}.out", combo));
    }
}

#[test]
fn flag_order_does_not_change_column_order() {
    check_one_input(&["-cl"], "atlamal.txt", "atlamal.txt.cl.out");
    check_one_input(&["-m", "-l"], "atlamal.txt", "atlamal.txt.m_l.out");
}

#[test]
fn repeated_flags_are_harmless() {
    check_one_input(&["-ll"], "fox.txt", "fox.txt.ll.out");
}

// Multiple files

#[test]
fn prints_total_for_multiple_files() {
    check_all_inputs(&[], "all.out");
}

#[test]
fn prints_selected_counts_and_total_for_multiple_files() {
    check_all_inputs(&["-l"], "all.l.out");
    check_all_inputs(&["-wm"], "all.wm.out");
    check_all_inputs(&["-lwcm"], "all.lwcm.out");
}

// stdin

#[test]
fn reads_from_stdin_without_filename() {
    check_stdin(&[], "atlamal.txt", "atlamal.txt.stdin.out");
    check_stdin(&["-m"], "atlamal.txt", "atlamal.txt.m.stdin.out");
    check_stdin(&["-l"], "fox.txt", "fox.txt.l.stdin.out");
}

// Errors

#[test]
fn missing_file_errors_but_counts_the_rest() {
    let fox = input_path("fox.txt");
    Command::cargo_bin("tldr")
        .unwrap()
        .args(["does-not-exist.txt", &fox])
        .assert()
        .failure()
        .stderr(predicate::str::contains("does-not-exist.txt"))
        .stdout(predicate::str::contains(fox.as_str()).and(predicate::str::contains("total")));
}

#[test]
fn unknown_flag_errors() {
    Command::cargo_bin("tldr")
        .unwrap()
        .args(["-z", &input_path("fox.txt")])
        .assert()
        .failure();
}
