// Tests for the pages model: validation messages and lines, the lints, the schema's agreement with the model, and the shipped tour.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::path::{Path, PathBuf};

use porchlight_model::lint::{
	Environment, Level, body_rows, expand, lint, rows_available, run_allowed,
};
use porchlight_model::pages::{
	ACTION_KEYS, CHOICE_KEYS, CHOOSER_KEYS, MAX_ACTIONS, MAX_PAGES, MESSAGES, PAGE_KEYS, ROOT_KEYS,
	WELCOME_KEYS,
};
use porchlight_model::{Pages, When, describe};

const MINIMAL: &str = "schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"one\"\ntitle = \"One\"\nbody = \"Hello\"\n";

fn root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn problems(text: &str) -> Vec<(usize, String)> {
	Pages::parse(text)
		.expect_err(text)
		.into_iter()
		.map(|problem| (problem.line, problem.message))
		.collect()
}

fn mentions(found: &[(usize, String)], line: usize, words: &str) -> bool {
	found
		.iter()
		.any(|(at, message)| *at == line && message.contains(words))
}

struct Test {
	files: Vec<&'static str>,
	/// Every picture a chooser names is there.
	images: bool,
}

impl Environment for Test {
	fn variable(&self, name: &str) -> Option<String> {
		(name.eq_ignore_ascii_case("SystemRoot")).then(|| "C:\\ReactOS".to_string())
	}
	fn file_beside_pages(&self, name: &str) -> bool {
		self.files.contains(&name) || (self.images && name.starts_with("images\\"))
	}
	fn run_roots(&self) -> Vec<String> {
		vec![
			"C:\\ReactOS".to_string(),
			"C:\\ReactOS\\Afterglow\\Porchlight".to_string(),
		]
	}
}

#[test]
fn the_smallest_valid_file_reads() {
	let pages = Pages::parse(MINIMAL).unwrap();
	assert_eq!(pages.welcome.title, "T");
	assert!(!pages.welcome.allow_external_run);
	assert_eq!(pages.pages.len(), 1);
	assert_eq!(pages.pages[0].id, "one");
	assert!(pages.pages[0].actions.is_empty());
}

#[test]
fn says_what_is_missing_and_wrong_with_the_line() {
	let text =
		"schema = 2\n[welcome]\ntitle = \"T\"\nextra = 1\n[[page]]\nid = \"Bad Id\"\ntitle = 3\n";
	let found = problems(text);
	assert!(
		mentions(&found, 1, "not a schema this program reads"),
		"{found:?}"
	);
	assert!(
		mentions(&found, 4, "`extra` is not a key of `[welcome]`"),
		"{found:?}"
	);
	assert!(
		found
			.iter()
			.any(|(_, message)| message.contains("`product` is missing")),
		"{found:?}"
	);
	assert!(
		mentions(&found, 6, "must be 1 to 32 lower case"),
		"{found:?}"
	);
	assert!(mentions(&found, 7, "not a string"), "{found:?}");
	assert!(
		found
			.iter()
			.any(|(_, message)| message.contains("`body` is missing")),
		"{found:?}"
	);
	let lines: Vec<usize> = found.iter().map(|(line, _)| *line).collect();
	assert!(
		lines.windows(2).all(|pair| pair[0] <= pair[1]),
		"problems are in line order: {lines:?}"
	);
}

#[test]
fn a_toml_error_is_one_problem_with_its_line() {
	let found = problems("schema = 1\nbad line\n");
	assert_eq!(found.len(), 1);
	assert_eq!(found[0].0, 2);
}

#[test]
fn the_file_needs_a_schema_a_welcome_table_and_pages() {
	let found = problems("");
	assert!(found.iter().any(|(_, m)| m.contains("no `schema = 1`")));
	assert!(found.iter().any(|(_, m)| m.contains("no `[welcome]`")));
	assert!(found.iter().any(|(_, m)| m.contains("no `[[page]]`")));
}

#[test]
fn ids_must_be_unique() {
	let text = format!(
		"{MINIMAL}[[page]]\nid = \"one\"\ntitle = \"Two\"\nbody = \"x\"\n[[page.action]]\nid = \"a\"\nlabel = \"A\"\nrun = \"x.exe\"\n[[page.action]]\nid = \"a\"\nlabel = \"B\"\nrun = \"y.exe\"\n"
	);
	let found = problems(&text);
	assert!(
		found
			.iter()
			.any(|(_, m)| m.contains("two pages have the id `one`")),
		"{found:?}"
	);
	assert!(
		found
			.iter()
			.any(|(_, m)| m.contains("two actions on this page have the id `a`")),
		"{found:?}"
	);
}

#[test]
fn an_image_needs_alt_text_and_a_plain_file_name() {
	let found = problems(&format!("{MINIMAL}image = \"a/b.bmp\"\n"));
	assert!(
		found.iter().any(|(_, m)| m.contains("must be a file name")),
		"{found:?}"
	);
	assert!(
		found.iter().any(|(_, m)| m.contains("needs `alt`")),
		"{found:?}"
	);
	assert!(
		Pages::parse(&format!(
			"{MINIMAL}image = \"band.bmp\"\nalt = \"A band\"\n"
		))
		.is_ok()
	);
}

#[test]
fn limits_on_pages_and_actions() {
	let mut text = String::from("schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n");
	for n in 0..=MAX_PAGES {
		text.push_str(&format!(
			"[[page]]\nid = \"p{n}\"\ntitle = \"T\"\nbody = \"b\"\n"
		));
	}
	assert!(
		problems(&text)
			.iter()
			.any(|(_, m)| m.contains("at most 16 pages"))
	);
	let mut text = MINIMAL.to_string();
	for n in 0..=MAX_ACTIONS {
		text.push_str(&format!(
			"[[page.action]]\nid = \"a{n}\"\nlabel = \"L\"\nrun = \"x.exe\"\n"
		));
	}
	assert!(
		problems(&text)
			.iter()
			.any(|(_, m)| m.contains("at most 6 actions"))
	);
	let long = "x".repeat(61);
	assert!(
		problems(&MINIMAL.replace("title = \"One\"", &format!("title = \"{long}\"")))
			.iter()
			.any(|(_, m)| m.contains("61 characters long"))
	);
}

#[test]
fn conditions() {
	assert_eq!(
		When::parse("exists:C:\\x").unwrap(),
		When::Exists("C:\\x".into())
	);
	assert_eq!(
		When::parse("not-exists:%SystemRoot%\\y").unwrap().text(),
		"not-exists:%SystemRoot%\\y"
	);
	assert_eq!(When::parse("live").unwrap(), When::Live);
	assert_eq!(When::parse("installed").unwrap(), When::Installed);
	assert!(When::parse("exists:").is_err());
	assert!(
		When::parse("1 == 1")
			.unwrap_err()
			.contains("is not a condition")
	);
	let found = problems(&format!(
		"{MINIMAL}[[page.action]]\nid = \"a\"\nlabel = \"L\"\nrun = \"x.exe\"\nwhen = \"sometimes\"\n"
	));
	assert!(
		found
			.iter()
			.any(|(line, m)| *line == 13 && m.contains("is not a condition")),
		"{found:?}"
	);
}

#[test]
fn expands_variables_and_leaves_the_rest() {
	let environment = Test {
		files: vec![],
		images: false,
	};
	assert_eq!(
		expand("%SystemRoot%\\system32\\x.exe", &environment),
		"C:\\ReactOS\\system32\\x.exe"
	);
	assert_eq!(expand("%systemroot%", &environment), "C:\\ReactOS");
	assert_eq!(
		expand("%Nope%\\x 100% sure %", &environment),
		"%Nope%\\x 100% sure %"
	);
}

#[test]
fn decides_which_programs_may_run() {
	let roots = vec!["C:\\ReactOS".to_string(), "D:\\Pages".to_string()];
	assert!(
		run_allowed("notepad.exe", &roots, false),
		"a bare name is looked up in system32"
	);
	assert!(run_allowed(
		"C:\\ReactOS\\system32\\control.exe",
		&roots,
		false
	));
	assert!(
		run_allowed("c:/reactos/system32/control.exe", &roots, false),
		"case and slashes do not matter"
	);
	assert!(run_allowed("D:\\Pages\\tool.exe", &roots, false));
	assert!(!run_allowed("C:\\Quill\\QUILL32.EXE", &roots, false));
	assert!(
		run_allowed("C:\\Quill\\QUILL32.EXE", &roots, true),
		"allow_external_run"
	);
	assert!(
		!run_allowed("C:\\ReactOS\\..\\Quill\\q.exe", &roots, false),
		"no climbing out"
	);
	assert!(
		!run_allowed("C:\\ReactOSX\\x.exe", &roots, false),
		"a longer folder name is not inside the root"
	);
	assert!(!run_allowed("\\\\server\\share\\x.exe", &roots, false));
}

/// The lint findings other than the missing-UI-word ones, which a one-page fixture always has (a shipped tour has none).
fn lint_page(pages: &Pages, files: Vec<&'static str>) -> Vec<porchlight_model::lint::Finding> {
	lint(
		pages,
		&Test {
			files,
			images: false,
		},
	)
	.into_iter()
	.filter(|finding| {
		!finding
			.problem
			.message
			.contains("every word the program shows")
	})
	.collect()
}

#[test]
fn lints_images_icons_and_programs() {
	let text = format!(
		"{MINIMAL}image = \"band.bmp\"\nalt = \"A band\"\n[[page.action]]\nid = \"a\"\nlabel = \"L\"\nicon = \"nonesuch\"\nrun = \"C:\\\\Quill\\\\q.exe\"\n"
	);
	let pages = Pages::parse(&text).unwrap();
	let findings = lint_page(&pages, vec![]);
	let messages: Vec<&str> = findings
		.iter()
		.map(|finding| finding.problem.message.as_str())
		.collect();
	assert!(
		messages
			.iter()
			.any(|m| m.contains("`band.bmp` of page `one` is not beside")),
		"{messages:?}"
	);
	assert!(
		messages
			.iter()
			.any(|m| m.contains("icon `nonesuch` is not built in")),
		"{messages:?}"
	);
	assert!(
		messages.iter().any(|m| m.contains("outside %SystemRoot%")),
		"{messages:?}"
	);
	assert!(findings.iter().all(|finding| finding.level == Level::Error));
	let clean = lint_page(&pages, vec!["band.bmp"]);
	assert_eq!(
		clean.len(),
		2,
		"the image is found; the icon and the program remain"
	);
}

#[test]
fn warns_when_the_body_will_not_fit() {
	assert_eq!(body_rows("one line"), 1);
	assert_eq!(body_rows(&"x".repeat(65)), 2);
	assert_eq!(body_rows("a\n\nb"), 3, "a blank line is a row");
	let long = "word ".repeat(300);
	let pages = Pages::parse(&MINIMAL.replace("Hello", &long)).unwrap();
	assert!(rows_available(&pages.pages[0]) == 13);
	let findings = lint_page(&pages, vec![]);
	assert_eq!(findings.len(), 1);
	assert_eq!(findings[0].level, Level::Warning);
}

#[test]
fn the_schema_lists_the_keys_the_model_reads() {
	let schema: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(root().join("schema/pages.schema.json")).unwrap(),
	)
	.unwrap();
	let keys = |value: &serde_json::Value| -> Vec<String> {
		let mut names: Vec<String> = value["properties"]
			.as_object()
			.unwrap()
			.keys()
			.cloned()
			.collect();
		names.sort();
		names
	};
	let sorted = |list: &[&str]| -> Vec<String> {
		let mut names: Vec<String> = list.iter().map(|name| name.to_string()).collect();
		names.sort();
		names
	};
	assert_eq!(keys(&schema), sorted(ROOT_KEYS));
	assert_eq!(keys(&schema["properties"]["welcome"]), sorted(WELCOME_KEYS));
	assert_eq!(
		keys(&schema["properties"]["page"]["items"]),
		sorted(PAGE_KEYS)
	);
	assert_eq!(
		keys(&schema["properties"]["page"]["items"]["properties"]["action"]["items"]),
		sorted(ACTION_KEYS)
	);
	assert_eq!(
		keys(&schema["properties"]["page"]["items"]["properties"]["chooser"]["items"]),
		sorted(CHOOSER_KEYS)
	);
	assert_eq!(
		keys(&schema["properties"]["page"]["items"]["properties"]["choice"]["items"]),
		sorted(CHOICE_KEYS)
	);
	let message_names: Vec<&str> = MESSAGES.iter().map(|(name, _)| *name).collect();
	assert_eq!(
		keys(&schema["properties"]["messages"]),
		sorted(&message_names)
	);
	assert_eq!(schema["properties"]["page"]["maxItems"], MAX_PAGES);
	assert_eq!(
		schema["properties"]["page"]["items"]["properties"]["action"]["maxItems"],
		MAX_ACTIONS
	);
	for table in [
		&schema,
		&schema["properties"]["welcome"],
		&schema["properties"]["page"]["items"],
	] {
		assert_eq!(table["additionalProperties"], false);
	}
}

#[test]
fn the_shipped_tour_is_valid_clean_and_described() {
	let path = root().join("pages/afterglow/pages.en.toml");
	let pages = Pages::parse(&std::fs::read_to_string(&path).unwrap())
		.unwrap_or_else(|problems| panic!("{problems:?}"));
	assert_eq!(pages.pages.len(), 8);
	assert_eq!(pages.welcome.title, "Welcome to Afterglow");
	let findings = lint(
		&pages,
		&Test {
			files: vec![],
			images: true,
		},
	);
	assert!(findings.is_empty(), "{findings:?}");
	let description: String = (0..pages.pages.len())
		.map(|index| format!("{}\n---\n", describe(&pages, index).trim_end()))
		.collect();
	let golden = root().join("crates/porchlight-model/tests/golden/pages.en.describe.txt");
	if std::env::var_os("WLC_UPDATE_GOLDEN").is_some() {
		std::fs::write(&golden, &description).unwrap();
	}
	assert_eq!(
		description,
		std::fs::read_to_string(&golden).unwrap(),
		"update with WLC_UPDATE_GOLDEN=1 after reading the diff"
	);
}

#[test]
fn a_remix_can_say_anything_the_schema_allows_without_touching_rust() {
	let text = "schema = 1\n[welcome]\ntitle = \"Meet Quill\"\nproduct = \"Quill remix\"\nallow_external_run = true\n[[page]]\nid = \"quill\"\ntitle = \"Meet Quill\"\nbody = \"Write a letter.\"\n[[page.action]]\nid = \"open\"\nlabel = \"Open Quill\"\nrun = \"C:\\\\Quill\\\\QUILL32.EXE\"\nwhen = \"exists:C:\\\\Quill\\\\QUILL32.EXE\"\n";
	let pages = Pages::parse(text).unwrap();
	assert!(pages.welcome.allow_external_run);
	assert!(lint_page(&pages, vec![]).is_empty());
}

const WITH_CHOOSER: &str = "schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"one\"\ntitle = \"One\"\nbody = \"Hello\"\n[[page.chooser]]\nid = \"pal\"\nlabel = \"Palette\"\nmodes = true\nrun = \"x.exe\"\nargs = \"/c:{value}\"\ncurrent = \"HKCU\\\\Software\\\\X|Name\"\n[[page.choice]]\nchooser = \"pal\"\nid = \"a\"\nlabel = \"A\"\nimage = \"a.bmp\"\nimage_light = \"a-light.bmp\"\nvalue = \"A\"\nvalue_light = \"A Light\"\n";

#[test]
fn choosers_and_choices_read_and_are_described() {
	let pages = Pages::parse(WITH_CHOOSER).unwrap();
	let page = &pages.pages[0];
	assert_eq!(page.choosers.len(), 1);
	assert!(page.choosers[0].modes);
	assert_eq!(
		page.choosers[0].current.as_deref(),
		Some("HKCU\\Software\\X|Name")
	);
	assert_eq!(page.choices[0].value_light.as_deref(), Some("A Light"));
	let text = describe(&pages, 0);
	assert!(
		text.contains("[chooser pal] Palette (dark and light)")
			&& text.contains("[a] A = A / A Light"),
		"{text}"
	);
}

#[test]
fn a_chooser_must_be_whole() {
	let cases = [
		(WITH_CHOOSER.replace("chooser = \"pal\"", "chooser = \"nope\""), "which this page does not have"),
		(WITH_CHOOSER.replace("value_light = \"A Light\"\n", ""), "needs `value_light`"),
		(WITH_CHOOSER.replace("run = \"x.exe\"\n", ""), "`run` is missing"),
		(WITH_CHOOSER.replace("HKCU\\\\Software\\\\X|Name", "software"), "`current` is"),
		(WITH_CHOOSER.replace("image = \"a.bmp\"", "image = \"sub/a.bmp\""), "no folder"),
		(WITH_CHOOSER.replace("[[page.choice]]", "[[page.choice]]\nchooser = \"pal\"\nid = \"a\"\nlabel = \"B\"\nvalue = \"B\"\nvalue_light = \"B\"\n[[page.choice]]"), "have the id `a`"),
		(WITH_CHOOSER.replace("modes = true", "apply = \"wrong\""), "must be `command` or `cursors`"),
	];
	for (text, words) in cases {
		let found = problems(&text);
		assert!(
			found.iter().any(|(_, message)| message.contains(words)),
			"{words}: {found:?}"
		);
	}
	let no_choices = WITH_CHOOSER.split("[[page.choice]]").next().unwrap();
	assert!(
		problems(no_choices)
			.iter()
			.any(|(_, m)| m.contains("has no `[[page.choice]]`"))
	);
	let cursors = WITH_CHOOSER
		.replace(
			"modes = true\nrun = \"x.exe\"\nargs = \"/c:{value}\"",
			"apply = \"cursors\"",
		)
		.replace("value_light = \"A Light\"\n", "");
	assert_eq!(Pages::parse(&cursors).unwrap().pages[0].choosers[0].run, "");
}

#[test]
fn a_view_action_has_no_program() {
	let text = format!(
		"{MINIMAL}[[page.action]]\nid = \"v\"\nlabel = \"View\"\nview = \"%SystemRoot%\\\\X.txt\"\n"
	);
	let pages = Pages::parse(&text).unwrap();
	assert_eq!(
		pages.pages[0].actions[0].view.as_deref(),
		Some("%SystemRoot%\\X.txt")
	);
	assert!(describe(&pages, 0).contains("[v] View \u{2192} view %SystemRoot%\\X.txt"));
	let both = format!(
		"{MINIMAL}[[page.action]]\nid = \"v\"\nlabel = \"View\"\nview = \"x\"\nrun = \"y.exe\"\n"
	);
	assert!(
		problems(&both)
			.iter()
			.any(|(_, m)| m.contains("no `run` or `args`"))
	);
}

#[test]
fn messages_default_to_english_and_the_checker_wants_every_one() {
	let pages = Pages::parse(MINIMAL).unwrap();
	assert!(
		pages.messages.get("mode_dark").contains("Dark"),
		"the fallback"
	);
	assert!(!pages.messages.has("mode_dark"));
	let findings = lint(
		&pages,
		&Test {
			files: vec![],
			images: true,
		},
	);
	let lacking: Vec<&str> = findings
		.iter()
		.map(|f| f.problem.message.as_str())
		.filter(|m| m.contains("every word the program shows"))
		.collect();
	assert_eq!(
		lacking.len(),
		6 + MESSAGES.len(),
		"the welcome words and every message: {lacking:?}"
	);
	assert!(findings.iter().all(|f| f.level == Level::Error));
	// a full set lints clean, and a placeholder a message needs is required
	let shipped = Pages::parse(
		&std::fs::read_to_string(root().join("pages/afterglow/pages.fr.toml")).unwrap(),
	)
	.unwrap();
	assert!(shipped.messages.has("not_started"));
	assert!(
		lint(
			&shipped,
			&Test {
				files: vec![],
				images: true
			}
		)
		.is_empty()
	);
	let bad = std::fs::read_to_string(root().join("pages/afterglow/pages.en.toml"))
		.unwrap()
		.replace(
			"{program}\\nWindows error {error}.",
			"Windows error {error}.",
		);
	assert!(
		problems(&bad)
			.iter()
			.any(|(_, m)| m.contains("must contain `{program}`"))
	);
	let unknown = format!("{MINIMAL}[messages]\nnonesuch = \"x\"\n");
	assert!(
		problems(&unknown)
			.iter()
			.any(|(_, m)| m.contains("not a key of `[messages]`"))
	);
}
