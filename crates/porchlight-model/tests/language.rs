// Tests for choosing a language file, and for the rules that make several language files one tour.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::path::{Path, PathBuf};

use porchlight_model::Pages;
use porchlight_model::language::{choose, score, tags};
use porchlight_model::pages::{check_set, valid_language_tag};

fn root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load(name: &str) -> Pages {
	let path = root().join(name);
	Pages::parse(&std::fs::read_to_string(&path).unwrap())
		.unwrap_or_else(|problems| panic!("{name}: {problems:?}"))
}

fn tags_of(list: &[&str]) -> Vec<Option<String>> {
	list.iter().map(|tag| Some(tag.to_string())).collect()
}

#[test]
fn language_ids_have_tags() {
	assert_eq!(tags(0x1009), (Some("en-CA"), "en"));
	assert_eq!(tags(0x0c0c), (Some("fr-CA"), "fr"));
	assert_eq!(tags(0x0407), (Some("de-DE"), "de"));
	assert_eq!(tags(0x0c0a).1, "es");
	assert_eq!(tags(0x0436).1, "und", "Afrikaans is not in the table");
}

#[test]
fn scores_prefer_the_same_tag_then_the_same_language() {
	assert_eq!(score("fr-CA", 0x0c0c), 2);
	assert_eq!(score("fr-CA", 0x040c), 1);
	assert_eq!(score("fr", 0x0c0c), 1);
	assert_eq!(score("FR-ca", 0x0c0c), 2);
	assert_eq!(score("en", 0x0c0c), 0);
}

#[test]
fn picks_the_saved_choice_then_the_system_language_then_english_then_the_first() {
	let both = tags_of(&["en", "fr-CA"]);
	assert_eq!(
		choose(&both, Some("en"), 0x0c0c),
		0,
		"a saved choice wins over the system language"
	);
	assert_eq!(
		choose(&both, Some("FR-CA"), 0x0409),
		1,
		"case does not matter"
	);
	assert_eq!(
		choose(&both, Some("de"), 0x0c0c),
		1,
		"a saved language that is gone is forgotten"
	);
	assert_eq!(choose(&both, None, 0x0c0c), 1);
	assert_eq!(choose(&both, None, 0x1009), 0, "en-CA fits en");
	assert_eq!(choose(&both, None, 0x0407), 0, "German: English");
	let no_english = tags_of(&["fr-CA", "de"]);
	assert_eq!(
		choose(&no_english, None, 0x0409),
		0,
		"no English: the first file"
	);
	assert_eq!(
		choose(&tags_of(&["de", "en"]), None, 0x0411),
		1,
		"Japanese system: English, not the first"
	);
	assert_eq!(
		choose(&tags_of(&["fr-CA", "fr-FR"]), None, 0x040c),
		1,
		"the exact region beats the same language"
	);
	assert_eq!(choose(&[None], None, 0x0409), 0);
	assert_eq!(choose(&[], None, 0x0409), 0);
}

#[test]
fn language_tags() {
	for good in ["en", "fr-CA", "yue", "pt-BR"] {
		assert!(valid_language_tag(good), "{good}");
	}
	for bad in [
		"", "e", "EN", "en_CA", "en-ca", "en-CAN", "fr-", "-CA", "english",
	] {
		assert!(!valid_language_tag(bad), "{bad}");
	}
}

#[test]
fn the_shipped_english_and_french_are_one_tour() {
	let en = load("pages/afterglow/pages.en.toml");
	let fr = load("pages/afterglow/pages.fr.toml");
	assert_eq!(en.welcome.language.as_deref(), Some("en"));
	assert_eq!(fr.welcome.language.as_deref(), Some("fr-CA"));
	assert_eq!(
		fr.welcome.language_name.as_deref(),
		Some("Fran\u{e7}ais (Canada)")
	);
	assert_eq!(check_set(&[("en", &en), ("fr", &fr)]), Vec::<String>::new());
	assert_eq!(fr.welcome.next_text(), "&Suivant");
	assert_eq!(
		en.welcome.next_text(),
		"&Next",
		"English says its words in the file too"
	);
}

#[test]
fn the_defaults_are_english_when_a_file_gives_no_words() {
	let pages = Pages::parse("schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"b\"\n").unwrap();
	assert_eq!(pages.welcome.back_text(), "&Back");
	assert_eq!(pages.welcome.startup_text(), "&Show this at startup");
	assert_eq!(pages.welcome.step_template(), "Step {n} of {total}");
	assert_eq!(pages.welcome.language_label_text(), "Language");
	assert!(pages.welcome.language.is_none());
}

#[test]
fn a_set_must_agree_on_pages_and_actions_and_name_its_languages() {
	let en = load("pages/afterglow/pages.en.toml");
	let fr = load("pages/afterglow/pages.fr.toml");
	let one = check_set(&[("en", &en)]);
	assert!(one.is_empty(), "one file is not a set");

	let mut renamed = fr.clone();
	renamed.pages[3].id = "screensavers".into();
	assert!(
		check_set(&[("en", &en), ("fr", &renamed)])
			.iter()
			.any(|p| p.contains("the pages are"))
	);

	let mut other_command = fr.clone();
	other_command.pages[2].actions[0].args = "desk.cpl,,9".into();
	assert!(
		check_set(&[("en", &en), ("fr", &other_command)])
			.iter()
			.any(|p| p.contains("actions of page `look` differ"))
	);

	let mut fewer = fr.clone();
	fewer.pages[2].actions.pop();
	assert!(
		check_set(&[("en", &en), ("fr", &fewer)])
			.iter()
			.any(|p| p.contains("actions of page `look` differ"))
	);

	let mut same_language = fr.clone();
	same_language.welcome.language = Some("en".into());
	assert!(
		check_set(&[("en", &en), ("fr", &same_language)])
			.iter()
			.any(|p| p.contains("used by another file"))
	);

	let mut nameless = fr.clone();
	nameless.welcome.language = None;
	nameless.welcome.language_name = None;
	assert!(
		check_set(&[("en", &en), ("fr", &nameless)])
			.iter()
			.any(|p| p.contains("needs `language`"))
	);

	let mut external = fr;
	external.welcome.allow_external_run = true;
	assert!(
		check_set(&[("en", &en), ("fr", &external)])
			.iter()
			.any(|p| p.contains("allow_external_run"))
	);
}

#[test]
fn the_welcome_table_checks_its_language_and_words() {
	let base = "schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n";
	let page = "[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"b\"\n";
	let bad = |extra: &str| {
		Pages::parse(&format!("{base}{extra}\n{page}"))
			.expect_err(extra)
			.into_iter()
			.map(|p| p.message)
			.collect::<Vec<_>>()
	};
	assert!(
		bad("language = \"English\"\nlanguage_name = \"E\"")
			.iter()
			.any(|m| m.contains("must be a tag"))
	);
	assert!(
		bad("language = \"en\"")
			.iter()
			.any(|m| m.contains("go together"))
	);
	assert!(
		bad("language_name = \"E\"")
			.iter()
			.any(|m| m.contains("go together"))
	);
	assert!(
		bad("step = \"Step {n}\"")
			.iter()
			.any(|m| m.contains("`{n}` and `{total}`"))
	);
	assert!(
		bad(&format!("back = \"{}\"", "x".repeat(33)))
			.iter()
			.any(|m| m.contains("1 to 32"))
	);
	assert!(Pages::parse(&format!("{base}language = \"fr-CA\"\nlanguage_name = \"Fran\u{e7}ais\"\nstep = \"{{n}}/{{total}}\"\n{page}")).is_ok());
}

#[test]
fn page_one_declares_the_language_picker_and_its_windows_language_button() {
	for name in [
		"pages/afterglow/pages.en.toml",
		"pages/afterglow/pages.fr.toml",
	] {
		let pages = load(name);
		assert!(pages.pages[0].language_picker, "{name}");
		assert!(
			pages.pages[1..].iter().all(|page| !page.language_picker),
			"{name}: only page 1 has it"
		);
		let first = &pages.pages[0].actions[0];
		assert_eq!(
			(first.run.as_str(), first.args.as_str()),
			("control.exe", "intl.cpl"),
			"{name}: the first action opens Regional Options"
		);
		assert!(
			pages.welcome.language_note_text().contains("log off")
				|| pages.welcome.language_note_text().contains("session"),
			"{name}"
		);
	}
}

#[test]
fn a_set_agrees_on_which_page_has_the_picker() {
	let en = load("pages/afterglow/pages.en.toml");
	let mut fr = load("pages/afterglow/pages.fr.toml");
	fr.pages[0].language_picker = false;
	assert!(
		check_set(&[("en", &en), ("fr", &fr)])
			.iter()
			.any(|p| p.contains("language_picker"))
	);
}

#[test]
fn the_picker_flag_and_note_are_checked() {
	let base = "schema = 1\n[welcome]\ntitle = \"T\"\nproduct = \"P\"\n";
	let page = |flag: &str| format!("[[page]]\nid = \"a\"\ntitle = \"A\"\nbody = \"b\"\n{flag}\n");
	assert!(
		Pages::parse(&format!("{base}{}", page("language_picker = true")))
			.unwrap()
			.pages[0]
			.language_picker
	);
	assert!(!Pages::parse(&format!("{base}{}", page(""))).unwrap().pages[0].language_picker);
	assert!(Pages::parse(&format!("{base}{}", page("language_picker = \"yes\""))).is_err());
	let long = "x".repeat(141);
	assert!(Pages::parse(&format!("{base}language_note = \"{long}\"\n{}", page(""))).is_err());
	assert_eq!(
		Pages::parse(&format!("{base}language_note = \"Note\"\n{}", page("")))
			.unwrap()
			.welcome
			.language_note_text(),
		"Note"
	);
}
