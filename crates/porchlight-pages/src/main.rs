// `porchlight-pages check FILE`: validates and lints a Porchlight pages file.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! ```text
//! porchlight-pages check FILE... [--json] [--deny-warnings] [--system-root PATH]
//! porchlight-pages describe FILE
//! ```
//!
//! `check` reads each file the way the program does, then lints it: images beside the file, built-in icons, the programs actions may run
//! and text that may not fit. Exit codes: 0 fine, 1 problems (a warning counts with `--deny-warnings`), 2 usage or an unreadable file.
//! `describe` prints each page as plain text, the form the program's golden tests use.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use porchlight_model::lint::{Environment, Finding, Level, lint};
use porchlight_model::pages::check_set;
use porchlight_model::{Pages, Problem, describe};

/// The machine as the checker sees it: a system root that `--system-root` sets (the disc's `C:\ReactOS` by default) and the pages file's folder.
struct Host {
	system_root: String,
	folder: PathBuf,
	variables: HashMap<String, String>,
}

impl Environment for Host {
	fn variable(&self, name: &str) -> Option<String> {
		self.variables.get(&name.to_ascii_lowercase()).cloned()
	}

	fn file_beside_pages(&self, name: &str) -> bool {
		self.folder.join(name).is_file()
	}

	fn run_roots(&self) -> Vec<String> {
		vec![
			self.system_root.clone(),
			self.folder.to_string_lossy().into_owned(),
		]
	}
}

fn usage() -> ExitCode {
	eprintln!(
		"usage: porchlight-pages check FILE... [--json] [--deny-warnings] [--system-root PATH]\n       porchlight-pages describe FILE"
	);
	ExitCode::from(2)
}

fn main() -> ExitCode {
	let mut args = std::env::args().skip(1);
	let Some(command) = args.next() else {
		return usage();
	};
	let mut files: Vec<String> = Vec::new();
	let mut json = false;
	let mut deny_warnings = false;
	let mut system_root = String::from("C:\\ReactOS");
	while let Some(arg) = args.next() {
		match arg.as_str() {
			"--json" => json = true,
			"--deny-warnings" => deny_warnings = true,
			"--system-root" => match args.next() {
				Some(value) => system_root = value,
				None => return usage(),
			},
			other if other.starts_with("--") => return usage(),
			other => files.push(other.to_string()),
		}
	}
	if files.is_empty() {
		return usage();
	}
	let mut texts = Vec::new();
	for file in &files {
		match std::fs::read_to_string(file) {
			Ok(text) => texts.push(text),
			Err(error) => {
				eprintln!("porchlight-pages: cannot read {file}: {error}");
				return ExitCode::from(2);
			}
		}
	}
	match command.as_str() {
		"check" => check(&files, &texts, &system_root, json, deny_warnings),
		"describe" if files.len() == 1 => match Pages::parse(&texts[0]) {
			Ok(pages) => {
				for index in 0..pages.pages.len() {
					println!("{}\n---", describe(&pages, index).trim_end());
				}
				ExitCode::SUCCESS
			}
			Err(problems) => {
				let findings = errors(problems);
				if report(&files[0], &findings, json, false) {
					ExitCode::from(1)
				} else {
					ExitCode::SUCCESS
				}
			}
		},
		_ => usage(),
	}
}

fn errors(problems: Vec<Problem>) -> Vec<Finding> {
	problems
		.into_iter()
		.map(|problem| Finding {
			level: Level::Error,
			problem,
		})
		.collect()
}

/// Checks each file, then, when there is more than one, that together they are one tour in several languages.
fn check(
	files: &[String],
	texts: &[String],
	system_root: &str,
	json: bool,
	deny_warnings: bool,
) -> ExitCode {
	let mut failed = false;
	let mut parsed: Vec<(&str, Pages)> = Vec::new();
	for (file, text) in files.iter().zip(texts) {
		match Pages::parse(text) {
			Ok(pages) => {
				let folder = Path::new(file)
					.parent()
					.map_or_else(|| PathBuf::from("."), Path::to_path_buf);
				let mut variables = HashMap::new();
				variables.insert("systemroot".to_string(), system_root.to_string());
				variables.insert("windir".to_string(), system_root.to_string());
				let host = Host {
					system_root: system_root.to_string(),
					folder,
					variables,
				};
				failed |= report(file, &lint(&pages, &host), json, deny_warnings);
				parsed.push((file, pages));
			}
			Err(problems) => failed |= report(file, &errors(problems), json, deny_warnings),
		}
	}
	if files.len() > 1 && parsed.len() == files.len() {
		let refs: Vec<(&str, &Pages)> = parsed.iter().map(|(name, pages)| (*name, pages)).collect();
		let set = check_set(&refs);
		let findings: Vec<Finding> = set
			.into_iter()
			.map(|message| Finding {
				level: Level::Error,
				problem: Problem::new(1, message),
			})
			.collect();
		if !findings.is_empty() || !json {
			failed |= report(
				&format!("{} files as one tour", files.len()),
				&findings,
				json,
				deny_warnings,
			);
		}
	}
	if failed {
		ExitCode::from(1)
	} else {
		ExitCode::SUCCESS
	}
}

/// Prints one file's findings and says whether they fail the check.
fn report(file: &str, findings: &[Finding], json: bool, deny_warnings: bool) -> bool {
	let errors = findings
		.iter()
		.filter(|finding| finding.level == Level::Error)
		.count();
	let warnings = findings.len() - errors;
	let failed = errors > 0 || (deny_warnings && warnings > 0);
	if json {
		let items: Vec<String> = findings
			.iter()
			.map(
				|Finding {
				     level,
				     problem: Problem { line, message },
				 }| {
					let level = if *level == Level::Error {
						"error"
					} else {
						"warning"
					};
					format!(
						"{{\"line\":{line},\"level\":\"{level}\",\"message\":\"{}\"}}",
						escape(message)
					)
				},
			)
			.collect();
		println!(
			"{{\"file\":\"{}\",\"ok\":{},\"problems\":[{}]}}",
			escape(file),
			!failed,
			items.join(",")
		);
	} else {
		for Finding { level, problem } in findings {
			let level = if *level == Level::Error {
				"error"
			} else {
				"warning"
			};
			println!("{file}:{}: {level}: {}", problem.line, problem.message);
		}
		if !failed {
			println!("{file}: ok ({warnings} warnings)");
		}
	}
	failed
}

fn escape(text: &str) -> String {
	let mut out = String::new();
	for c in text.chars() {
		match c {
			'"' => out.push_str("\\\""),
			'\\' => out.push_str("\\\\"),
			'\n' => out.push_str("\\n"),
			'\t' => out.push_str("\\t"),
			c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
			c => out.push(c),
		}
	}
	out
}
