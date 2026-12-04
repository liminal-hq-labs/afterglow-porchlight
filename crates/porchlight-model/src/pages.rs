// The pages of a Porchlight tour: the types, the checks that make a pages file valid, and what a page says in plain text.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A pages file is `schema = 1`, a `[welcome]` table and one `[[page]]` per page, each with `[[page.action]]` rows (see
//! `schema/pages.schema.json`, which is the contract, and `SPEC.md`). [`Pages::parse`] reads and validates one, and reports every
//! problem it finds with its line, so a remixer can fix a file in one pass.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::toml::{self, Item, Problem, Table, Value};

/// The keys each table of a pages file may have. `schema/pages.schema.json` lists the same ones, and a test keeps the two equal.
pub const ROOT_KEYS: &[&str] = &["schema", "welcome", "page"];
pub const WELCOME_KEYS: &[&str] = &[
	"title",
	"product",
	"allow_external_run",
	"language",
	"language_name",
	"back",
	"next",
	"close",
	"startup",
	"step",
	"language_label",
	"language_note",
];
pub const PAGE_KEYS: &[&str] = &[
	"id",
	"title",
	"image",
	"alt",
	"body",
	"language_picker",
	"action",
];
pub const ACTION_KEYS: &[&str] = &["id", "label", "icon", "run", "args", "when"];

/// The only schema this program reads.
pub const SCHEMA: i64 = 1;
/// The most pages a tour may have.
pub const MAX_PAGES: usize = 16;
/// The most action rows a page may have: the window has room for six.
pub const MAX_ACTIONS: usize = 6;
/// The longest title of a window, a page or an action label, in characters.
pub const MAX_TITLE: usize = 60;
pub const MAX_LABEL: usize = 32;
/// The longest note under the language list.
pub const MAX_NOTE: usize = 140;

/// The tour's own details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Welcome {
	/// The window title prefix, and the Start menu entry a remix names.
	pub title: String,
	/// The product the tour is about, for the credits and the title bar.
	pub product: String,
	/// Whether an action may run a program outside `%SystemRoot%` and the pages file's own folder.
	pub allow_external_run: bool,
	/// The language of the words, as a tag such as `en` or `fr-CA`. A tour with more than one language file needs it in each.
	pub language: Option<String>,
	/// The language's name in itself, such as `Français (Canada)`: what the language list shows.
	pub language_name: Option<String>,
	/// The words around the pages, in this language; each is `None` for the English default.
	pub back: Option<String>,
	pub next: Option<String>,
	pub close: Option<String>,
	pub startup: Option<String>,
	/// "Step {n} of {total}".
	pub step: Option<String>,
	pub language_label: Option<String>,
	/// A short line under the language list, such as a note that the Windows language may need a log off.
	pub language_note: Option<String>,
}

impl Welcome {
	/// The word for Back, with its `&` mnemonic.
	pub fn back_text(&self) -> &str {
		self.back.as_deref().unwrap_or("&Back")
	}
	pub fn next_text(&self) -> &str {
		self.next.as_deref().unwrap_or("&Next")
	}
	pub fn close_text(&self) -> &str {
		self.close.as_deref().unwrap_or("&Close")
	}
	pub fn startup_text(&self) -> &str {
		self.startup.as_deref().unwrap_or("&Show this at startup")
	}
	pub fn step_template(&self) -> &str {
		self.step.as_deref().unwrap_or("Step {n} of {total}")
	}
	pub fn language_label_text(&self) -> &str {
		self.language_label.as_deref().unwrap_or("Language")
	}
	/// The note under the language list; empty when the file gives none.
	pub fn language_note_text(&self) -> &str {
		self.language_note.as_deref().unwrap_or("")
	}
}

/// A condition on an action row: when it is false the row is hidden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum When {
	/// `exists:PATH`
	Exists(String),
	/// `not-exists:PATH`
	NotExists(String),
	/// `live`: running from the live disc
	Live,
	/// `installed`: running from an installed system
	Installed,
}

impl When {
	/// Reads `exists:PATH`, `not-exists:PATH`, `live` or `installed`.
	pub fn parse(text: &str) -> Result<When, String> {
		if let Some(path) = text.strip_prefix("exists:") {
			return nonempty(path).map(When::Exists);
		}
		if let Some(path) = text.strip_prefix("not-exists:") {
			return nonempty(path).map(When::NotExists);
		}
		match text {
			"live" => Ok(When::Live),
			"installed" => Ok(When::Installed),
			other => Err(format!(
				"`{other}` is not a condition: write `exists:PATH`, `not-exists:PATH`, `live` or `installed`"
			)),
		}
	}

	/// The condition as written in a pages file.
	pub fn text(&self) -> String {
		match self {
			When::Exists(path) => format!("exists:{path}"),
			When::NotExists(path) => format!("not-exists:{path}"),
			When::Live => "live".to_string(),
			When::Installed => "installed".to_string(),
		}
	}
}

fn nonempty(path: &str) -> Result<String, String> {
	if path.is_empty() {
		Err("a condition needs a path after the colon".to_string())
	} else {
		Ok(path.to_string())
	}
}

/// A button on a page: it opens something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
	pub id: String,
	pub label: String,
	/// The name of a built-in 32 px icon.
	pub icon: Option<String>,
	/// The program to run: a bare name is looked up in `%SystemRoot%\system32`.
	pub run: String,
	pub args: String,
	pub when: Option<When>,
	/// The line the action starts on, for messages from later checks.
	pub line: usize,
}

/// One page of the tour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
	pub id: String,
	pub title: String,
	/// A built-in image name, or the name of a 24-bit BMP beside the pages file.
	pub image: Option<String>,
	/// What the image shows, drawn in its place when the file is missing.
	pub alt: String,
	/// Paragraphs separated by a blank line; a line that starts with `- ` is a bullet.
	pub body: String,
	/// Whether the page carries the language list (page 1 declares it; a remix can drop it). The list shows only when there is more than one
	/// language, and the page's first action then sits beside it.
	pub language_picker: bool,
	pub actions: Vec<Action>,
	pub line: usize,
}

/// A whole tour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pages {
	pub welcome: Welcome,
	pub pages: Vec<Page>,
}

impl Pages {
	/// Reads and validates a pages file. On failure, every problem found, in line order.
	pub fn parse(text: &str) -> Result<Pages, Vec<Problem>> {
		let root = toml::parse(text).map_err(|problem| alloc::vec![problem])?;
		let mut problems = Vec::new();
		let pages = build(&root, &mut problems);
		problems.sort_by_key(|problem| problem.line);
		match pages {
			Some(pages) if problems.is_empty() => Ok(pages),
			_ => Err(problems),
		}
	}
}

fn build(root: &Table, problems: &mut Vec<Problem>) -> Option<Pages> {
	allow_only(root, ROOT_KEYS, "the file", problems);
	match root.get("schema") {
		None => problems.push(Problem::new(1, "the file has no `schema = 1` line")),
		Some(Item {
			value: Value::Int(SCHEMA),
			..
		}) => {}
		Some(Item {
			line,
			value: Value::Int(other),
		}) => problems.push(Problem::new(
			*line,
			format!("`schema = {other}` is not a schema this program reads; it reads `schema = 1`"),
		)),
		Some(Item { line, value }) => problems.push(Problem::new(
			*line,
			format!("`schema` is {}, not an integer", value.kind()),
		)),
	}
	let welcome = match root.table("welcome") {
		Some(table) => Some(welcome(table, problems)),
		None => {
			problems.push(Problem::new(1, "the file has no `[welcome]` table"));
			None
		}
	};
	let mut pages = Vec::new();
	match root.array("page") {
		Some(tables) => {
			if tables.len() > MAX_PAGES {
				problems.push(Problem::new(
					tables[MAX_PAGES].line,
					format!("a tour has at most {MAX_PAGES} pages"),
				));
			}
			for table in tables {
				pages.push(page(table, problems));
			}
			let mut seen: Vec<&str> = Vec::new();
			for page in &pages {
				if page.id.is_empty() {
					continue;
				}
				if seen.contains(&page.id.as_str()) {
					problems.push(Problem::new(
						page.line,
						format!("two pages have the id `{}`", page.id),
					));
				}
				seen.push(&page.id);
			}
		}
		None => problems.push(Problem::new(1, "the file has no `[[page]]` tables")),
	}
	Some(Pages {
		welcome: welcome?,
		pages,
	})
}

fn welcome(table: &Table, problems: &mut Vec<Problem>) -> Welcome {
	allow_only(table, WELCOME_KEYS, "`[welcome]`", problems);
	let title = required_text(table, "title", MAX_TITLE, problems);
	let product = required_text(table, "product", MAX_TITLE, problems);
	let allow_external_run = optional_bool(table, "allow_external_run", problems).unwrap_or(false);
	let language = optional_text(table, "language", problems);
	if let (Some(tag), Some(item)) = (&language, table.get("language"))
		&& !valid_language_tag(tag)
	{
		problems.push(Problem::new(
			item.line,
			format!("the language `{tag}` must be a tag such as `en` or `fr-CA`"),
		));
	}
	let language_name = optional_text(table, "language_name", problems);
	if language.is_some() != language_name.is_some() {
		problems.push(Problem::new(
			table.line.max(1),
			"`language` and `language_name` go together: give both or neither",
		));
	}
	let mut words = |key: &str| {
		let text = optional_text(table, key, problems)?;
		if text.is_empty() || text.chars().count() > MAX_LABEL {
			let line = table.get(key).map_or(table.line, |item| item.line);
			problems.push(Problem::new(
				line,
				format!("`{key}` must be 1 to {MAX_LABEL} characters"),
			));
			return None;
		}
		Some(text)
	};
	let (back, next, close, startup, language_label) = (
		words("back"),
		words("next"),
		words("close"),
		words("startup"),
		words("language_label"),
	);
	let language_note = optional_text(table, "language_note", problems);
	if let (Some(text), Some(item)) = (&language_note, table.get("language_note"))
		&& (text.is_empty() || text.chars().count() > MAX_NOTE)
	{
		problems.push(Problem::new(
			item.line,
			format!("`language_note` must be 1 to {MAX_NOTE} characters"),
		));
	}
	let step = optional_text(table, "step", problems);
	if let (Some(text), Some(item)) = (&step, table.get("step"))
		&& !(text.contains("{n}") && text.contains("{total}"))
	{
		problems.push(Problem::new(
			item.line,
			"`step` must contain `{n}` and `{total}`",
		));
	}
	Welcome {
		title,
		product,
		allow_external_run,
		language,
		language_name,
		back,
		next,
		close,
		startup,
		step,
		language_label,
		language_note,
	}
}

fn page(table: &Table, problems: &mut Vec<Problem>) -> Page {
	allow_only(table, PAGE_KEYS, "a `[[page]]`", problems);
	let id = required_id(table, problems);
	let title = required_text(table, "title", MAX_TITLE, problems);
	let image = optional_text(table, "image", problems);
	if let (Some(name), Some(item)) = (&image, table.get("image"))
		&& !valid_file_name(name)
	{
		problems.push(Problem::new(
			item.line,
			format!(
				"the image `{name}` must be a file name of letters, digits, `.`, `_` and `-`, with no folder"
			),
		));
	}
	let alt = optional_text(table, "alt", problems).unwrap_or_default();
	if image.is_some() && alt.is_empty() {
		problems.push(Problem::new(
			table.get("image").map_or(table.line, |item| item.line),
			"a page with an image needs `alt`, the words shown when the image is missing",
		));
	}
	let body = required_text(table, "body", usize::MAX, problems);
	let language_picker = optional_bool(table, "language_picker", problems).unwrap_or(false);
	let mut actions = Vec::new();
	if let Some(tables) = table.array("action") {
		if tables.len() > MAX_ACTIONS {
			problems.push(Problem::new(
				tables[MAX_ACTIONS].line,
				format!("a page has at most {MAX_ACTIONS} actions"),
			));
		}
		for action_table in tables {
			actions.push(action(action_table, problems));
		}
		let mut seen: Vec<&str> = Vec::new();
		for action in &actions {
			if !action.id.is_empty() && seen.contains(&action.id.as_str()) {
				problems.push(Problem::new(
					action.line,
					format!("two actions on this page have the id `{}`", action.id),
				));
			}
			seen.push(&action.id);
		}
	}
	Page {
		id,
		title,
		image,
		alt,
		body,
		language_picker,
		actions,
		line: table.line,
	}
}

fn action(table: &Table, problems: &mut Vec<Problem>) -> Action {
	allow_only(table, ACTION_KEYS, "a `[[page.action]]`", problems);
	let id = required_id(table, problems);
	let label = required_text(table, "label", MAX_LABEL, problems);
	let icon = optional_text(table, "icon", problems);
	if let (Some(name), Some(item)) = (&icon, table.get("icon"))
		&& !valid_id(name)
	{
		problems.push(Problem::new(
			item.line,
			format!(
				"the icon `{name}` must be a built-in icon name of lower case letters, digits and `-`"
			),
		));
	}
	let run = required_text(table, "run", usize::MAX, problems);
	let args = optional_text(table, "args", problems).unwrap_or_default();
	let when = optional_text(table, "when", problems).and_then(|text| match When::parse(&text) {
		Ok(when) => Some(when),
		Err(message) => {
			problems.push(Problem::new(
				table.get("when").map_or(table.line, |item| item.line),
				message,
			));
			None
		}
	});
	Action {
		id,
		label,
		icon,
		run,
		args,
		when,
		line: table.line,
	}
}

/// A language tag: two or three lower case letters, then optionally `-` and two capital letters (`en`, `fr-CA`).
pub fn valid_language_tag(text: &str) -> bool {
	let (primary, region) = match text.split_once('-') {
		Some((primary, region)) => (primary, Some(region)),
		None => (text, None),
	};
	(2..=3).contains(&primary.len())
		&& primary.chars().all(|c| c.is_ascii_lowercase())
		&& region.is_none_or(|region| {
			region.len() == 2 && region.chars().all(|c| c.is_ascii_uppercase())
		})
}

/// An id is lower case letters, digits and `-`, 1 to 32 characters, starting with a letter or digit.
pub fn valid_id(text: &str) -> bool {
	let mut chars = text.chars();
	matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit())
		&& text.len() <= 32
		&& text
			.chars()
			.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A file name of letters, digits, `.`, `_` and `-`, with no folder and not starting with a dot.
pub fn valid_file_name(text: &str) -> bool {
	!text.is_empty()
		&& !text.starts_with('.')
		&& text.len() <= 64
		&& text
			.chars()
			.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn allow_only(table: &Table, allowed: &[&str], what: &str, problems: &mut Vec<Problem>) {
	let names = table
		.values
		.iter()
		.map(|(name, item)| (name, item.line))
		.chain(table.tables.iter().map(|(name, t)| (name, t.line)))
		.chain(
			table
				.arrays
				.iter()
				.map(|(name, tables)| (name, tables.first().map_or(0, |t| t.line))),
		);
	for (name, line) in names {
		if !allowed.contains(&name.as_str()) {
			problems.push(Problem::new(
				line,
				format!(
					"`{name}` is not a key of {what}; the keys are {}",
					list(allowed)
				),
			));
		}
	}
}

fn list(names: &[&str]) -> String {
	names
		.iter()
		.map(|name| format!("`{name}`"))
		.collect::<Vec<_>>()
		.join(", ")
}

fn required_id(table: &Table, problems: &mut Vec<Problem>) -> String {
	let id = required_text(table, "id", usize::MAX, problems);
	if !id.is_empty() && !valid_id(&id) {
		problems.push(Problem::new(
			table.get("id").map_or(table.line, |item| item.line),
			format!("the id `{id}` must be 1 to 32 lower case letters, digits and `-`"),
		));
	}
	id
}

/// A required string no longer than `max` characters; an empty string counts as missing.
fn required_text(table: &Table, key: &str, max: usize, problems: &mut Vec<Problem>) -> String {
	match table.get(key) {
		None => {
			problems.push(Problem::new(
				table.line.max(1),
				format!("`{key}` is missing"),
			));
			String::new()
		}
		Some(Item {
			line,
			value: Value::Str(text),
		}) => {
			if text.is_empty() {
				problems.push(Problem::new(*line, format!("`{key}` is empty")));
			} else if text.chars().count() > max {
				problems.push(Problem::new(
					*line,
					format!(
						"`{key}` is {} characters long; the most is {max}",
						text.chars().count()
					),
				));
			}
			text.clone()
		}
		Some(Item { line, value }) => {
			problems.push(Problem::new(
				*line,
				format!("`{key}` is {}, not a string", value.kind()),
			));
			String::new()
		}
	}
}

fn optional_text(table: &Table, key: &str, problems: &mut Vec<Problem>) -> Option<String> {
	match table.get(key)? {
		Item {
			value: Value::Str(text),
			..
		} => Some(text.clone()),
		Item { line, value } => {
			problems.push(Problem::new(
				*line,
				format!("`{key}` is {}, not a string", value.kind()),
			));
			None
		}
	}
}

fn optional_bool(table: &Table, key: &str, problems: &mut Vec<Problem>) -> Option<bool> {
	match table.get(key)? {
		Item {
			value: Value::Bool(flag),
			..
		} => Some(*flag),
		Item { line, value } => {
			problems.push(Problem::new(
				*line,
				format!("`{key}` is {}, not a boolean", value.kind()),
			));
			None
		}
	}
}

/// What a page says, in plain text, as a screen reader or a golden test would take it: the window title, the step, the title, the
/// image's words, the body and each action.
pub fn describe(pages: &Pages, index: usize) -> String {
	let page = &pages.pages[index];
	let mut out = format!(
		"{} \u{2014} {}\nStep {} of {}\n\n{}\n",
		pages.welcome.title,
		page.title,
		index + 1,
		pages.pages.len(),
		page.title
	);
	if let Some(image) = &page.image {
		out.push_str(&format!("[image {image}: {}]\n", page.alt));
	}
	out.push('\n');
	out.push_str(page.body.trim_end());
	out.push('\n');
	for action in &page.actions {
		out.push_str(&format!(
			"\n[{}] {} \u{2192} {}",
			action.id, action.label, action.run
		));
		if !action.args.is_empty() {
			out.push(' ');
			out.push_str(&action.args);
		}
		if let Some(when) = &action.when {
			out.push_str(&format!(" (when {})", when.text()));
		}
	}
	if !page.actions.is_empty() {
		out.push('\n');
	}
	out
}

/// The problems in a set of language files that should be one tour in several languages: each names its language, the languages differ, and
/// every file has the same pages and the same actions (ids, programs, arguments and conditions) in the same order. Only words may differ.
/// `files` pairs a name for messages with the parsed tour.
pub fn check_set(files: &[(&str, &Pages)]) -> Vec<String> {
	let mut problems = Vec::new();
	if files.len() < 2 {
		return problems;
	}
	let mut tags: Vec<&str> = Vec::new();
	for (name, pages) in files {
		match &pages.welcome.language {
			None => problems.push(format!("{name}: the tour has more than one language file, so `[welcome]` needs `language` and `language_name`")),
			Some(tag) => {
				if tags.contains(&tag.as_str()) {
					problems.push(format!("{name}: the language `{tag}` is used by another file too"));
				}
				tags.push(tag);
			}
		}
	}
	let (base_name, base) = files[0];
	for (name, pages) in &files[1..] {
		let ids = |tour: &Pages| {
			tour.pages
				.iter()
				.map(|page| page.id.clone())
				.collect::<Vec<_>>()
		};
		if ids(base) != ids(pages) {
			problems.push(format!(
				"{name}: the pages are {:?} and {base_name} has {:?}",
				ids(pages),
				ids(base)
			));
			continue;
		}
		if base.welcome.allow_external_run != pages.welcome.allow_external_run {
			problems.push(format!(
				"{name}: `allow_external_run` differs from {base_name}"
			));
		}
		for (a, b) in base.pages.iter().zip(&pages.pages) {
			let key = |action: &Action| {
				(
					action.id.clone(),
					action.run.clone(),
					action.args.clone(),
					action.when.clone(),
					action.icon.clone(),
				)
			};
			let (left, right): (Vec<_>, Vec<_>) = (
				a.actions.iter().map(key).collect(),
				b.actions.iter().map(key).collect(),
			);
			if left != right {
				problems.push(format!("{name}: the actions of page `{}` differ from {base_name} (the ids, programs, arguments, conditions and icons must be the same; only the labels may change)", a.id));
			}
			if a.language_picker != b.language_picker {
				problems.push(format!(
					"{name}: `language_picker` on page `{}` differs from {base_name}",
					a.id
				));
			}
			if a.image != b.image {
				problems.push(format!(
					"{name}: the image of page `{}` differs from {base_name}",
					a.id
				));
			}
		}
	}
	problems
}
