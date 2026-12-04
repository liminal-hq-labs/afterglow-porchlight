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

/// The welcome words and the `[messages]` table of the shipped English tour, as a block for a small test file that is only about something else.
fn ui_words() -> String {
	let text = std::fs::read_to_string(shipped()).unwrap();
	let start = text.find("back = ").unwrap();
	let end = text.find("[[page]]").unwrap();
	// the part of `[welcome]` after the title, then the messages table, which the file's own `[welcome]` header precedes
	let words = &text[start..end];
	let split = words.find("[messages]").unwrap();
	format!("{}\n{}", &words[..split], &words[split..])
}

#[test]
fn a_missing_image_and_a_foreign_program_are_errors_and_a_long_body_a_warning() {
	let long = "word ".repeat(300);
	let text = format!(
		"schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n{}[[page]]\nid = \"a\"\ntitle = \"A\"\nimage = \"missing.bmp\"\nalt = \"x\"\nbody = \"{long}\"\n[[page.action]]\nid = \"q\"\nlabel = \"Q\"\nrun = \"C:\\\\Quill\\\\q.exe\"\n",
		ui_words()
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
		"schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n{}[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"{long}\"\n",
		ui_words()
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

fn settings_file(name: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!(
		"porchlight-pages-settings-{}-{name}",
		std::process::id()
	));
	let _ = std::fs::remove_dir_all(&folder);
	folder.join("settings.toml")
}

fn settings(file: &Path, args: &[&str]) -> Output {
	let mut all = vec!["settings"];
	all.extend_from_slice(args);
	all.extend_from_slice(&["--file", file.to_str().unwrap()]);
	run(&all)
}

fn text(output: &Output) -> String {
	String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn settings_set_get_list_reset_on_a_file() {
	let file = settings_file("roundtrip");
	assert_eq!(
		text(&settings(&file, &["get", "last_page"])),
		"0",
		"the built-in default shows for a missing file"
	);
	assert_eq!(
		settings(&file, &["set", "language", "fr-CA"]).status.code(),
		Some(0)
	);
	assert_eq!(
		settings(&file, &["set", "last_page", "4"]).status.code(),
		Some(0)
	);
	assert_eq!(
		settings(&file, &["set", "show_at_startup", "true"])
			.status
			.code(),
		Some(0)
	);
	assert_eq!(text(&settings(&file, &["get", "language"])), "fr-CA");
	assert_eq!(
		text(&settings(&file, &["list"])),
		"language = fr-CA\nlast_page = 4\nshow_at_startup = true"
	);
	assert_eq!(
		settings(&file, &["reset", "language"]).status.code(),
		Some(0)
	);
	assert_eq!(
		text(&settings(&file, &["list"])),
		"last_page = 4\nshow_at_startup = true"
	);
	assert_eq!(text(&settings(&file, &["path"])), file.to_str().unwrap());
	assert!(
		std::fs::read_to_string(&file)
			.unwrap()
			.starts_with("# Afterglow Porchlight settings")
	);
}

#[test]
fn settings_refuses_what_it_should() {
	let file = settings_file("refuses");
	for bad in [
		&["set", "last_page", "many"][..],
		&["set", "show_at_startup", "yes"],
		&["set", "autostart_machine", "false"],
		&["set", "nonesuch", "1"],
		&["get", "version"],
	] {
		let output = settings(&file, bad);
		assert_eq!(
			output.status.code(),
			Some(1),
			"{bad:?}: {}",
			String::from_utf8_lossy(&output.stderr)
		);
	}
	let output = settings(&file, &["set", "autostart_machine", "false"]);
	assert!(String::from_utf8_lossy(&output.stderr).contains("machine setting"));
	assert!(!file.exists(), "nothing was written");
}

#[test]
fn settings_keeps_unknown_keys_and_migrates_an_old_file() {
	let file = settings_file("migrate");
	std::fs::create_dir_all(file.parent().unwrap()).unwrap();
	std::fs::write(&file, "lastpage = 3\nmystery = \"kept\"\n").unwrap();
	assert_eq!(
		text(&settings(&file, &["get", "last_page"])),
		"3",
		"a version 0 file reads through the migration"
	);
	assert_eq!(
		settings(&file, &["set", "language", "en"]).status.code(),
		Some(0)
	);
	let written = std::fs::read_to_string(&file).unwrap();
	assert!(
		written.contains("version = 1\n")
			&& written.contains("last_page = 3\n")
			&& written.contains("mystery = \"kept\"\n"),
		"{written}"
	);
}

#[test]
fn a_language_file_without_the_ui_words_fails_the_check() {
	let text = "schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"b\"\n";
	let path = scratch("no-words.toml", text);
	let output = run(&["check", path.to_str().unwrap()]);
	assert_eq!(output.status.code(), Some(1));
	let out = String::from_utf8_lossy(&output.stdout);
	assert!(
		out.contains("`[welcome]` lacks `back`")
			&& out.contains("lacks `keys_help` in `[messages]`"),
		"{out}"
	);
}
