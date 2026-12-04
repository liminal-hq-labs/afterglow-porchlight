// The checks on a valid pages file that depend on the machine it will run on: images, allowed programs and text that will not fit.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A pages file can be valid and still wrong for a disc: an image that is not there, an action that runs a program outside the folders the
//! tour may start programs from, a body too long for its window. [`lint`] finds those. Everything it needs from the machine comes in
//! through [`Environment`], so the host checker, the program and the tests each supply their own.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::pages::{MESSAGES, Page, Pages};
use crate::toml::Problem;

/// How serious a finding is: an error stops the file being used, a warning is worth a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
	Error,
	Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
	pub level: Level,
	pub problem: Problem,
}

/// The icons built into the program, by name.
pub const BUILTIN_ICONS: &[&str] = &[
	"controlpanel",
	"desktop",
	"display",
	"folder",
	"fonts",
	"info",
	"keyboard",
	"mouse",
	"notepad",
	"regional",
	"sound",
	"startmenu",
	"system",
];

/// What a lint needs to know about the machine the pages will run on.
pub trait Environment {
	/// The value of an environment variable such as `SystemRoot`.
	fn variable(&self, name: &str) -> Option<String>;
	/// Whether a file sits beside the pages file, such as an image.
	fn file_beside_pages(&self, name: &str) -> bool;
	/// The folders a program may be run from without `allow_external_run`: `%SystemRoot%` and the pages file's own folder.
	fn run_roots(&self) -> Vec<String>;
}

/// Replaces `%NAME%` with the variable's value; a name with no value stays as written.
pub fn expand(text: &str, environment: &dyn Environment) -> String {
	let mut out = String::new();
	let mut rest = text;
	while let Some(start) = rest.find('%') {
		out.push_str(&rest[..start]);
		let after = &rest[start + 1..];
		match after.find('%') {
			Some(end)
				if end > 0
					&& after[..end]
						.chars()
						.all(|c| c.is_ascii_alphanumeric() || c == '_') =>
			{
				match environment.variable(&after[..end]) {
					Some(value) => {
						out.push_str(&value);
						rest = &after[end + 1..];
					}
					None => {
						out.push('%');
						rest = after;
					}
				}
			}
			_ => {
				out.push('%');
				rest = after;
			}
		}
	}
	out.push_str(rest);
	out
}

/// Whether a program may be run: a bare name is looked up in `system32`, so it is allowed; a path must sit inside one of the roots
/// (compared without regard to case, with `/` as `\`) and never climb out with `..`.
pub fn run_allowed(expanded: &str, roots: &[String], allow_external: bool) -> bool {
	let path: String = expanded
		.chars()
		.map(|c| if c == '/' { '\\' } else { c })
		.collect();
	if !path.contains('\\') && !path.contains(':') {
		return true;
	}
	if allow_external {
		return true;
	}
	if path.split('\\').any(|part| part == "..") {
		return false;
	}
	let lower = path.to_ascii_lowercase();
	roots.iter().any(|root| {
		let root = root
			.replace('/', "\\")
			.trim_end_matches('\\')
			.to_ascii_lowercase();
		!root.is_empty() && lower.starts_with(&root) && lower[root.len()..].starts_with('\\')
	})
}

/// The columns and rows the body text of the 640 x 440 window holds, by estimate: Tahoma 8 pt at 96 DPI averages about 6 px a
/// character, and the body box is about 400 px wide and 13 rows of 15 px tall when the page has no actions; each pair of action rows
/// takes two body rows. The real layout decides in the program; this only warns before a file gets there.
pub const BODY_COLUMNS: usize = 64;
pub const BODY_ROWS: usize = 13;

/// How many rows a page's body takes, wrapping each line at [`BODY_COLUMNS`] characters, with a row between paragraphs.
pub fn body_rows(body: &str) -> usize {
	let mut rows = 0;
	for line in body.trim_end().split('\n') {
		let length = line.chars().count();
		rows += length.div_ceil(BODY_COLUMNS).max(1);
	}
	rows
}

/// The rows a page leaves for its body: [`BODY_ROWS`] less two for every two action rows.
pub fn rows_available(page: &Page) -> usize {
	BODY_ROWS.saturating_sub(page.actions.len().div_ceil(2) * 2 + page.choosers.len() * 4)
}

/// Checks a valid tour against the machine. `Pages::parse` has already checked its shape.
pub fn lint(pages: &Pages, environment: &dyn Environment) -> Vec<Finding> {
	let mut findings = Vec::new();
	let roots = environment.run_roots();
	// Every word the program says must come from the file, so a language file lacking one is an error, not a silent English default.
	let welcome = &pages.welcome;
	for (key, present) in [
		("back", welcome.back.is_some()),
		("next", welcome.next.is_some()),
		("close", welcome.close.is_some()),
		("startup", welcome.startup.is_some()),
		("step", welcome.step.is_some()),
		("language_label", welcome.language_label.is_some()),
	] {
		if !present {
			findings.push(error(
				1,
				format!(
					"`[welcome]` lacks `{key}`: every word the program shows must be in the file, in its language"
				),
			));
		}
	}
	for (key, _) in MESSAGES {
		if !pages.messages.has(key) {
			findings.push(error(1, format!("the file lacks `{key}` in `[messages]`: every word the program shows must be in the file, in its language")));
		}
	}
	for page in &pages.pages {
		for choice in &page.choices {
			for name in [&choice.image, &choice.image_light].into_iter().flatten() {
				if !environment.file_beside_pages(&format!("images\\{name}")) {
					findings.push(Finding {
						level: Level::Warning,
						problem: Problem::new(choice.line, format!("the picture `images\\{name}` of choice `{}` is not beside the pages file; the program shows the label instead", choice.id)),
					});
				}
			}
		}
		if let Some(image) = &page.image
			&& !environment.file_beside_pages(image)
		{
			findings.push(error(
				page.line,
				format!(
					"the image `{image}` of page `{}` is not beside the pages file",
					page.id
				),
			));
		}
		let rows = body_rows(&page.body);
		let available = rows_available(page);
		if rows > available {
			findings.push(Finding {
				level: Level::Warning,
				problem: Problem::new(
					page.line,
					format!("the body of page `{}` takes about {rows} rows and the window has about {available} for it, so it may scroll or be cut off", page.id),
				),
			});
		}
		for action in &page.actions {
			if let Some(icon) = &action.icon
				&& !BUILTIN_ICONS.contains(&icon.as_str())
			{
				findings.push(error(
					action.line,
					format!(
						"the icon `{icon}` is not built in; the icons are {}",
						BUILTIN_ICONS.join(", ")
					),
				));
			}
			let run = expand(&action.run, environment);
			if !run_allowed(&run, &roots, pages.welcome.allow_external_run) {
				findings.push(error(
					action.line,
					format!("`run = \"{}\"` is outside %SystemRoot% and the pages folder; set `allow_external_run = true` in `[welcome]` if that is meant", action.run),
				));
			}
		}
	}
	findings.sort_by_key(|finding| finding.problem.line);
	findings
}

fn error(line: usize, message: String) -> Finding {
	Finding {
		level: Level::Error,
		problem: Problem::new(line, message),
	}
}
