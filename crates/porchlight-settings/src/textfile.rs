// The settings file: a flat TOML file of known keys, with a version, migrations, and unknown keys kept as they are.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The file is `version = 1` and then `key = value` lines, for the keys in [`Key`]; nothing else is needed, so the parser is the page model's TOML subset. Keys this
//! version does not know are kept, in order, and written back, so a newer program's settings survive an older one. Comments are not kept
//! when a file is written. A file with a version newer than this program's is read for the keys it knows and refused for writing, so an
//! older program never rewrites a newer layout.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use porchlight_model::toml::{self, Value as TomlValue};

use crate::key::{Key, Kind, Value};

/// The parsed file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SettingsFile {
	/// The layout version of the file as it was read, after migration (this program's version), or the newer version it came with.
	pub version: u32,
	/// True when the file's version is newer than this program's.
	pub newer: bool,
	pub known: BTreeMap<Key, Value>,
	/// Keys this version does not know, in file order, with their values.
	pub unknown: Vec<(String, Value)>,
}

/// One step of migration: from version `from` to `from + 1`, on the raw pairs.
type Migration = fn(&mut [(String, Value)]);

/// The migrations, in order. Version 0 is a file that has no `version` line, as the first drafts wrote: they used other names.
const MIGRATIONS: [(u32, Migration); 1] = [(0, from_zero)];

fn from_zero(pairs: &mut [(String, Value)]) {
	for (name, _) in pairs.iter_mut() {
		let renamed = match name.as_str() {
			"lastpage" | "last-page" => Some("last_page"),
			"startup" | "show-at-startup" => Some("show_at_startup"),
			"lang" => Some("language"),
			_ => None,
		};
		if let Some(renamed) = renamed {
			*name = String::from(renamed);
		}
	}
}

impl SettingsFile {
	/// Reads a file's text. `Err` describes a file that is not valid in the subset, with the line.
	pub fn parse(text: &str) -> Result<SettingsFile, String> {
		let table = toml::parse(text)
			.map_err(|problem| alloc::format!("line {}: {}", problem.line, problem.message))?;
		let mut pairs: Vec<(String, Value)> = Vec::new();
		let mut version = 0u32;
		for (name, item) in &table.values {
			let value = match &item.value {
				TomlValue::Str(text) => Value::Text(text.clone()),
				TomlValue::Int(number) => {
					Value::Number(u32::try_from(*number).map_err(|_| {
						alloc::format!("line {}: `{name}` is out of range", item.line)
					})?)
				}
				TomlValue::Bool(flag) => Value::Flag(*flag),
			};
			if name == "version" {
				match value {
					Value::Number(number) => version = number,
					_ => {
						return Err(alloc::format!(
							"line {}: `version` must be a number",
							item.line
						));
					}
				}
			} else {
				pairs.push((name.clone(), value));
			}
		}
		let newer = version > Key::CURRENT_VERSION;
		if !newer {
			for (from, step) in MIGRATIONS {
				if version <= from {
					step(&mut pairs);
					version = from + 1;
				}
			}
		}
		let mut file = SettingsFile {
			version,
			newer,
			..SettingsFile::default()
		};
		for (name, value) in pairs {
			match Key::from_name(&name) {
				Some(key) if key != Key::Version && key.kind() == value.kind() => {
					file.known.insert(key, value);
				}
				_ => file.unknown.push((name, value)),
			}
		}
		Ok(file)
	}

	/// The file's text: the version, the known keys in the order of [`Key::ALL`], then the unknown ones as they were.
	pub fn render(&self) -> String {
		let mut out = String::new();
		out.push_str(
			"# Afterglow Porchlight settings. Edit with care: unknown keys are kept, comments are not.\n",
		);
		out.push_str(&alloc::format!(
			"version = {}\n",
			self.version.max(Key::CURRENT_VERSION).min(if self.newer {
				self.version
			} else {
				Key::CURRENT_VERSION
			})
		));
		for key in Key::ALL {
			if key == Key::Version {
				continue;
			}
			if let Some(value) = self.known.get(&key) {
				push_pair(&mut out, key.name(), value);
			}
		}
		for (name, value) in &self.unknown {
			push_pair(&mut out, name, value);
		}
		out
	}
}

fn push_pair(out: &mut String, name: &str, value: &Value) {
	out.push_str(name);
	out.push_str(" = ");
	match value {
		Value::Text(text) => {
			out.push('"');
			for c in text.chars() {
				match c {
					'"' => out.push_str("\\\""),
					'\\' => out.push_str("\\\\"),
					'\n' => out.push_str("\\n"),
					'\t' => out.push_str("\\t"),
					c if (c as u32) < 0x20 || c == '\u{7f}' => {
						out.push_str("\\u00");
						for shift in [4u32, 0] {
							out.push(char::from_digit((c as u32 >> shift) & 15, 16).unwrap_or('0'));
						}
					}
					c => out.push(c),
				}
			}
			out.push('"');
		}
		Value::Number(number) => out.push_str(&alloc::format!("{number}")),
		Value::Flag(flag) => out.push_str(if *flag { "true" } else { "false" }),
	}
	out.push('\n');
}

/// Whether a value's kind matches a key's (used by backends that read raw text).
pub fn fits(key: Key, value: &Value) -> bool {
	key.kind() == value.kind() && !matches!((key.kind(), value), (Kind::Text, Value::Number(_)))
}
