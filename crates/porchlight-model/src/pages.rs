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
pub const ROOT_KEYS: &[&str] = &["schema", "welcome", "messages", "page"];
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
];
pub const PAGE_KEYS: &[&str] = &[
	"id",
	"title",
	"image",
	"alt",
	"body",
	"language_picker",
	"action",
	"chooser",
	"choice",
];
pub const ACTION_KEYS: &[&str] = &["id", "label", "icon", "run", "args", "when", "view"];
pub const CHOOSER_KEYS: &[&str] = &["id", "label", "modes", "apply", "run", "args", "current"];
pub const CHOICE_KEYS: &[&str] = &[
	"chooser",
	"id",
	"label",
	"image",
	"image_light",
	"value",
	"value_light",
	"value_alt",
];

/// The words the program says that are not on a page, with the English each falls back to when a remix's file lacks one (the checker
/// fails such a file, so the fallback is for a file that was never checked). `{label}`, `{program}` and `{error}` are filled in.
pub const MESSAGES: &[(&str, &str)] = &[
	(
		"keys_help",
		"Tab and Shift+Tab move between the controls.\nEnter presses the button that has the focus.\nAlt+N and Alt+B go to the next and the previous page; so do Page Down and Page Up.\nEsc closes the tour.",
	),
	("keys_caption", "Keys"),
	(
		"not_allowed",
		"\u{201c}{label}\u{201d} is set up to run \u{201c}{program}\u{201d}, which is outside the system folder and the tour's own folder, so it was not started.",
	),
	(
		"not_started",
		"\u{201c}{label}\u{201d} could not be opened.\n\n{program}\nWindows error {error}.",
	),
	(
		"startup_not_saved",
		"The startup setting could not be saved.",
	),
	(
		"not_applied",
		"\u{201c}{label}\u{201d} could not be applied.",
	),
	("mode_dark", "&Dark"),
	("mode_light", "&Light"),
	("view_notepad", "Open in &Notepad"),
	("view_back", "&Back to the tour"),
];

/// The only schema this program reads.
pub const SCHEMA: i64 = 1;
/// The most pages a tour may have.
pub const MAX_PAGES: usize = 16;
/// The most action rows a page may have: the window has room for six.
pub const MAX_ACTIONS: usize = 6;
/// The longest title of a window, a page or an action label, in characters.
pub const MAX_TITLE: usize = 60;
pub const MAX_LABEL: usize = 32;
/// The most choosers a page may have, and the most choices each.
pub const MAX_CHOOSERS: usize = 2;
pub const MAX_CHOICES: usize = 6;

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
}

/// The words that are not on a page (see [`MESSAGES`]), as a file gives them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Messages {
	pub values: Vec<(String, String)>,
}

impl Messages {
	/// The words for a key: the file's, else the English default.
	pub fn get(&self, key: &str) -> &str {
		if let Some((_, text)) = self.values.iter().find(|(name, _)| name == key) {
			return text;
		}
		MESSAGES
			.iter()
			.find(|(name, _)| *name == key)
			.map_or("", |(_, text)| text)
	}

	/// Whether the file itself gave the key.
	pub fn has(&self, key: &str) -> bool {
		self.values.iter().any(|(name, _)| name == key)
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
	/// A text file to show in the window (a read-only, scrollable view); `run` is then empty and the button's only job is the view, with
	/// Notepad as the fallback when the file will not read.
	pub view: Option<String>,
	/// The line the action starts on, for messages from later checks.
	pub line: usize,
}

/// How choosing an item is carried out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Apply {
	/// Run the chooser's `run` and `args`, with `{value}` replaced by the item's value (its light value in light mode).
	Command,
	/// Switch the pointer scheme named by the item's value (or `value_alt`): the program writes the scheme's cursors under
	/// `HKCU\Control Panel\Cursors` and tells the system.
	Cursors,
}

/// A group of choices on a page, shown as a row of pictures with an optional Dark and Light pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chooser {
	pub id: String,
	pub label: String,
	/// Whether the Dark and Light pair is shown; the choices then have light pictures and values.
	pub modes: bool,
	pub apply: Apply,
	pub run: String,
	pub args: String,
	/// Where the system keeps what is chosen now, `HKCU\\path|Value` (an empty value name is the key's default): the choice whose value
	/// equals it is marked.
	pub current: Option<String>,
	pub line: usize,
}

/// One picture a person can pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
	pub chooser: String,
	pub id: String,
	pub label: String,
	/// A BMP in the program's `images` folder; the label is shown instead when it is missing.
	pub image: Option<String>,
	pub image_light: Option<String>,
	pub value: String,
	pub value_light: Option<String>,
	/// A second name the value may go by (a scheme renamed in a later release).
	pub value_alt: Option<String>,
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
	pub choosers: Vec<Chooser>,
	pub choices: Vec<Choice>,
	pub line: usize,
}

/// A whole tour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pages {
	pub welcome: Welcome,
	pub messages: Messages,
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
	let messages = root
		.table("messages")
		.map(|table| messages(table, problems));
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
		messages: messages.unwrap_or_default(),
		pages,
	})
}

fn messages(table: &Table, problems: &mut Vec<Problem>) -> Messages {
	let keys: Vec<&str> = MESSAGES.iter().map(|(name, _)| *name).collect();
	allow_only(table, &keys, "`[messages]`", problems);
	let mut values = Vec::new();
	for (key, default) in MESSAGES {
		if let Some(text) = optional_text(table, key, problems) {
			let line = table.get(key).map_or(table.line, |item| item.line);
			if text.is_empty() || text.chars().count() > 400 {
				problems.push(Problem::new(
					line,
					format!("`{key}` must be 1 to 400 characters"),
				));
				continue;
			}
			for token in ["{label}", "{program}", "{error}"] {
				if default.contains(token) && !text.contains(token) {
					problems.push(Problem::new(
						line,
						format!("`{key}` must contain `{token}`"),
					));
				}
			}
			values.push((String::from(*key), text));
		}
	}
	Messages { values }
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
	let mut choosers = Vec::new();
	if let Some(tables) = table.array("chooser") {
		if tables.len() > MAX_CHOOSERS {
			problems.push(Problem::new(
				tables[MAX_CHOOSERS].line,
				format!("a page has at most {MAX_CHOOSERS} choosers"),
			));
		}
		for chooser_table in tables {
			choosers.push(chooser(chooser_table, problems));
		}
	}
	let mut choices = Vec::new();
	if let Some(tables) = table.array("choice") {
		for choice_table in tables {
			choices.push(choice(choice_table, problems));
		}
	}
	for item in &choices {
		if !choosers.iter().any(|c| c.id == item.chooser) {
			problems.push(Problem::new(
				item.line,
				format!(
					"the choice `{}` names the chooser `{}`, which this page does not have",
					item.id, item.chooser
				),
			));
		}
	}
	for c in &choosers {
		let own: Vec<&Choice> = choices.iter().filter(|item| item.chooser == c.id).collect();
		if own.is_empty() {
			problems.push(Problem::new(
				c.line,
				format!("the chooser `{}` has no `[[page.choice]]`", c.id),
			));
		}
		if own.len() > MAX_CHOICES {
			problems.push(Problem::new(
				own[MAX_CHOICES].line,
				format!("a chooser has at most {MAX_CHOICES} choices"),
			));
		}
		for (index, item) in own.iter().enumerate() {
			if own[..index].iter().any(|earlier| earlier.id == item.id) {
				problems.push(Problem::new(
					item.line,
					format!("two choices of `{}` have the id `{}`", c.id, item.id),
				));
			}
			if c.modes && item.value_light.is_none() {
				problems.push(Problem::new(
					item.line,
					format!(
						"the chooser `{}` has modes, so the choice `{}` needs `value_light`",
						c.id, item.id
					),
				));
			}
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
		choosers,
		choices,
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
	let view = optional_text(table, "view", problems);
	let run = if view.is_some() {
		if table.get("run").is_some() || table.get("args").is_some() {
			problems.push(Problem::new(
				table.line,
				"an action with `view` has no `run` or `args`",
			));
		}
		String::new()
	} else {
		required_text(table, "run", usize::MAX, problems)
	};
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
		view,
		line: table.line,
	}
}

fn chooser(table: &Table, problems: &mut Vec<Problem>) -> Chooser {
	allow_only(table, CHOOSER_KEYS, "a `[[page.chooser]]`", problems);
	let id = required_id(table, problems);
	let label = required_text(table, "label", MAX_LABEL, problems);
	let modes = optional_bool(table, "modes", problems).unwrap_or(false);
	let apply = match optional_text(table, "apply", problems).as_deref() {
		None | Some("command") => Apply::Command,
		Some("cursors") => Apply::Cursors,
		Some(other) => {
			problems.push(Problem::new(
				table.get("apply").map_or(table.line, |item| item.line),
				format!("`apply = \"{other}\"` must be `command` or `cursors`"),
			));
			Apply::Command
		}
	};
	let run = if apply == Apply::Command {
		required_text(table, "run", usize::MAX, problems)
	} else {
		String::new()
	};
	let args = optional_text(table, "args", problems).unwrap_or_default();
	let current = optional_text(table, "current", problems);
	if let Some(spec) = &current
		&& !((spec.starts_with("HKCU\\") || spec.starts_with("HKLM\\")) && spec.contains('|'))
	{
		problems.push(Problem::new(
			table.get("current").map_or(table.line, |item| item.line),
			"`current` is `HKCU\\path|ValueName` (or `HKLM\\...`)",
		));
	}
	Chooser {
		id,
		label,
		modes,
		apply,
		run,
		args,
		current,
		line: table.line,
	}
}

fn choice(table: &Table, problems: &mut Vec<Problem>) -> Choice {
	allow_only(table, CHOICE_KEYS, "a `[[page.choice]]`", problems);
	let id = required_id(table, problems);
	let chooser = required_text(table, "chooser", usize::MAX, problems);
	let label = required_text(table, "label", MAX_LABEL, problems);
	let value = required_text(table, "value", usize::MAX, problems);
	let mut file = |key: &str| {
		let name = optional_text(table, key, problems)?;
		if !valid_file_name(&name) {
			problems.push(Problem::new(
				table.get(key).map_or(table.line, |item| item.line),
				format!(
					"the image `{name}` must be a file name of letters, digits, `.`, `_` and `-`, with no folder"
				),
			));
			return None;
		}
		Some(name)
	};
	let (image, image_light) = (file("image"), file("image_light"));
	let value_light = optional_text(table, "value_light", problems);
	let value_alt = optional_text(table, "value_alt", problems);
	Choice {
		chooser,
		id,
		label,
		image,
		image_light,
		value,
		value_light,
		value_alt,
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
		let what = match &action.view {
			Some(path) => format!("view {path}"),
			None => action.run.clone(),
		};
		out.push_str(&format!(
			"\n[{}] {} \u{2192} {}",
			action.id, action.label, what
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
	for chooser in &page.choosers {
		out.push_str(&format!(
			"\n[chooser {}] {}{} \u{2192} {}",
			chooser.id,
			chooser.label,
			if chooser.modes {
				" (dark and light)"
			} else {
				""
			},
			match chooser.apply {
				Apply::Cursors => String::from("pointer scheme"),
				Apply::Command => format!("{} {}", chooser.run, chooser.args),
			}
		));
		if let Some(current) = &chooser.current {
			out.push_str(&format!(" (current {current})"));
		}
		for choice in page.choices.iter().filter(|c| c.chooser == chooser.id) {
			out.push_str(&format!(
				"\n  [{}] {} = {}",
				choice.id, choice.label, choice.value
			));
			if let Some(light) = &choice.value_light {
				out.push_str(&format!(" / {light}"));
			}
		}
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
					action.view.clone(),
				)
			};
			let (left, right): (Vec<_>, Vec<_>) = (
				a.actions.iter().map(key).collect(),
				b.actions.iter().map(key).collect(),
			);
			if left != right {
				problems.push(format!("{name}: the actions of page `{}` differ from {base_name} (the ids, programs, arguments, conditions and icons must be the same; only the labels may change)", a.id));
			}
			let chooser_key = |page: &Page| {
				page.choosers
					.iter()
					.map(|c| {
						(
							c.id.clone(),
							c.modes,
							c.apply == Apply::Cursors,
							c.run.clone(),
							c.args.clone(),
							c.current.clone(),
						)
					})
					.collect::<Vec<_>>()
			};
			let choice_key = |page: &Page| {
				page.choices
					.iter()
					.map(|c| {
						(
							c.chooser.clone(),
							c.id.clone(),
							c.image.clone(),
							c.image_light.clone(),
							c.value.clone(),
							c.value_light.clone(),
							c.value_alt.clone(),
						)
					})
					.collect::<Vec<_>>()
			};
			if chooser_key(a) != chooser_key(b) || choice_key(a) != choice_key(b) {
				problems.push(format!("{name}: the choosers and choices of page `{}` differ from {base_name} (only the labels may change)", a.id));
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
