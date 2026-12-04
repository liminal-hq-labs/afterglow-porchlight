// Tests for the `porchlight-pages` command: exit codes, messages with lines, JSON output and `describe`.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
	Command::new(env!("CARGO_BIN_EXE_porchlight-pages"))
		.args(args)
		.output()
		.unwrap()
}

fn shipped() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pages/afterglow/pages.en.toml")
}

fn scratch(name: &str, text: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!("porchlight-pages-test-{}", std::process::id()));
	std::fs::create_dir_all(&folder).unwrap();
	let path = folder.join(name);
	std::fs::write(&path, text).unwrap();
	path
}

#[test]
fn the_shipped_tour_checks_clean() {
	let output = run(&["check", shipped().to_str().unwrap(), "--deny-warnings"]);
	assert_eq!(
		output.status.code(),
		Some(0),
		"{}",
		String::from_utf8_lossy(&output.stdout)
	);
	assert!(String::from_utf8_lossy(&output.stdout).contains("ok (0 warnings)"));
}

#[test]
fn a_broken_file_exits_1_with_file_line_and_reason() {
	let path = scratch(
		"broken.toml",
		"schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"b\"\nbogus = 1\n",
	);
	let output = run(&["check", path.to_str().unwrap()]);
	assert_eq!(output.status.code(), Some(1));
	let text = String::from_utf8_lossy(&output.stdout);
	assert!(
		text.contains("broken.toml:9: error: `bogus` is not a key of a `[[page]]`"),
		"{text}"
	);
}

#[test]
fn json_output_is_one_object() {
	let path = scratch("json.toml", "schema = 1\n");
	let output = run(&["check", path.to_str().unwrap(), "--json"]);
	assert_eq!(output.status.code(), Some(1));
	let text = String::from_utf8_lossy(&output.stdout);
	assert!(
		text.starts_with("{\"file\":")
			&& text.contains("\"ok\":false")
			&& text.contains("\"problems\":[{\"line\":"),
		"{text}"
	);
	assert_eq!(text.trim().lines().count(), 1);
}

#[test]
fn a_missing_image_and_a_foreign_program_are_errors_and_a_long_body_a_warning() {
	let long = "word ".repeat(300);
	let text = format!(
		"schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"a\"\ntitle = \"A\"\nimage = \"missing.bmp\"\nalt = \"x\"\nbody = \"{long}\"\n[[page.action]]\nid = \"q\"\nlabel = \"Q\"\nrun = \"C:\\\\Quill\\\\q.exe\"\n"
	);
	let path = scratch("lint.toml", &text);
	let output = run(&["check", path.to_str().unwrap()]);
	assert_eq!(output.status.code(), Some(1));
	let text = String::from_utf8_lossy(&output.stdout);
	assert!(text.contains("error: the image `missing.bmp`"), "{text}");
	assert!(
		text.contains("error: `run = \"C:\\Quill\\q.exe\"` is outside"),
		"{text}"
	);
	assert!(text.contains("warning: the body of page `a`"), "{text}");
}

#[test]
fn warnings_fail_only_with_deny_warnings() {
	let long = "word ".repeat(300);
	let text = format!(
		"schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"{long}\"\n"
	);
	let path = scratch("warn.toml", &text);
	assert_eq!(
		run(&["check", path.to_str().unwrap()]).status.code(),
		Some(0)
	);
	assert_eq!(
		run(&["check", path.to_str().unwrap(), "--deny-warnings"])
			.status
			.code(),
		Some(1)
	);
}

#[test]
fn describe_prints_every_page() {
	let output = run(&["describe", shipped().to_str().unwrap()]);
	assert_eq!(output.status.code(), Some(0));
	let text = String::from_utf8_lossy(&output.stdout);
	assert_eq!(
		text.lines().filter(|line| *line == "---").count(),
		8,
		"{text}"
	);
	assert!(text.contains("Step 8 of 8"));
}

#[test]
fn usage_and_unreadable_files_exit_2() {
	assert_eq!(run(&[]).status.code(), Some(2));
	assert_eq!(run(&["check"]).status.code(), Some(2));
	assert_eq!(run(&["check", "/no/such/file.toml"]).status.code(), Some(2));
	assert_eq!(run(&["frobnicate", "x"]).status.code(), Some(2));
}

#[test]
fn two_languages_are_checked_as_one_tour() {
	let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pages/afterglow");
	let (en, fr) = (dir.join("pages.en.toml"), dir.join("pages.fr.toml"));
	let output = run(&[
		"check",
		en.to_str().unwrap(),
		fr.to_str().unwrap(),
		"--deny-warnings",
	]);
	assert_eq!(
		output.status.code(),
		Some(0),
		"{}",
		String::from_utf8_lossy(&output.stdout)
	);
	assert!(String::from_utf8_lossy(&output.stdout).contains("2 files as one tour: ok"));
	let broken = std::fs::read_to_string(&fr)
		.unwrap()
		.replace("args = \"desk.cpl,,2\"", "args = \"desk.cpl,,7\"");
	let path = scratch("pages.fr.toml", &broken);
	let output = run(&["check", en.to_str().unwrap(), path.to_str().unwrap()]);
	assert_eq!(output.status.code(), Some(1));
	assert!(
		String::from_utf8_lossy(&output.stdout).contains("actions of page `look` differ"),
		"{}",
		String::from_utf8_lossy(&output.stdout)
	);
}
