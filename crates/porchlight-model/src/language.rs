// Which language file to show: a saved choice, else the system's own language, else English.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A tour can come in several languages, one pages file each, named by the tag in its `[welcome]` table (`en`, `fr-CA`). The program shows
//! a language list only when there is more than one, and starts in the language the person chose last time, or else the one that best
//! matches the system's user interface language, or else English, or else the first file.

use alloc::string::String;

/// The full tag and the primary language of a Windows language id, for the languages a tour is likely to come in.
pub fn tags(langid: u16) -> (Option<&'static str>, &'static str) {
	let full = match langid {
		0x0409 => Some("en-US"),
		0x0809 => Some("en-GB"),
		0x1009 => Some("en-CA"),
		0x0c09 => Some("en-AU"),
		0x040c => Some("fr-FR"),
		0x0c0c => Some("fr-CA"),
		0x080c => Some("fr-BE"),
		0x100c => Some("fr-CH"),
		0x0407 => Some("de-DE"),
		0x0c0a | 0x040a => Some("es-ES"),
		0x0410 => Some("it-IT"),
		0x0416 => Some("pt-BR"),
		0x0816 => Some("pt-PT"),
		_ => None,
	};
	let primary = match langid & 0x3ff {
		0x04 => "zh",
		0x07 => "de",
		0x09 => "en",
		0x0a => "es",
		0x0c => "fr",
		0x10 => "it",
		0x11 => "ja",
		0x12 => "ko",
		0x13 => "nl",
		0x15 => "pl",
		0x16 => "pt",
		0x19 => "ru",
		0x1d => "sv",
		_ => "und",
	};
	(full, primary)
}

fn primary_of(tag: &str) -> &str {
	tag.split('-').next().unwrap_or(tag)
}

/// How well a file's language tag fits a system language: 2 for the same tag, 1 for the same language in another region, 0 for no match.
pub fn score(file_tag: &str, langid: u16) -> u8 {
	let (full, primary) = tags(langid);
	if full.is_some_and(|full| full.eq_ignore_ascii_case(file_tag)) {
		2
	} else if primary_of(file_tag).eq_ignore_ascii_case(primary) {
		1
	} else {
		0
	}
}

/// The index of the file to start in. `tags` holds each file's language tag (`None` for a file with no `language`), `saved` the tag the
/// person chose last time, `langid` the system's user interface language. A saved tag that is in the list wins; then the best match with
/// the system language (the first of equals); then English; then the first file.
pub fn choose(file_tags: &[Option<String>], saved: Option<&str>, langid: u16) -> usize {
	let saved_at = saved.and_then(|saved| {
		file_tags.iter().position(|tag| {
			tag.as_deref()
				.is_some_and(|tag| tag.eq_ignore_ascii_case(saved))
		})
	});
	if let Some(found) = saved_at {
		return found;
	}
	let mut best = (0u8, None);
	for (index, tag) in file_tags.iter().enumerate() {
		let value = tag.as_deref().map_or(0, |tag| score(tag, langid));
		if value > best.0 {
			best = (value, Some(index));
		}
	}
	if let Some(index) = best.1 {
		return index;
	}
	file_tags
		.iter()
		.position(|tag| tag.as_deref().is_some_and(|tag| primary_of(tag) == "en"))
		.unwrap_or(0)
}
