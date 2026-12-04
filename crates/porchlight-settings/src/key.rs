// The keys Porchlight knows, with their types, scopes and defaults.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::string::String;

/// A value: text, a number or a flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
	Text(String),
	Number(u32),
	Flag(bool),
}

/// What a key holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	Text,
	Number,
	Flag,
}

impl Value {
	pub fn kind(&self) -> Kind {
		match self {
			Value::Text(_) => Kind::Text,
			Value::Number(_) => Kind::Number,
			Value::Flag(_) => Kind::Flag,
		}
	}
}

/// Who may set a key. A user key is a person's own choice, with a machine layer able to give its default; a machine key is an
/// administrator's or a remix's policy, which a person's own value never overrides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
	User,
	Machine,
}

/// Why a setting could not be read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
	/// The value is not of the key's type.
	Type,
	/// A machine key cannot be set by the person using the program.
	MachineOnly,
	/// The layer is read-only (a remix's settings file, or a file from a newer version).
	ReadOnly,
	/// The store refused or failed; the text says what.
	Store(String),
}

/// The settings Porchlight keeps. The list is short on purpose: it is the schema, and a key that is not here is not a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
	/// The tag of the language file the person chose, such as `fr-CA`. Empty means "follow the system's language".
	Language,
	/// The page the tour was closed on, from 0.
	LastPage,
	/// Whether the tour starts by itself at logon for this person (the registry backend keeps this as the per-user `Run` value).
	ShowAtStartup,
	/// Whether automatic starts are allowed on this machine at all. False stops every automatic start.
	AutostartMachine,
	/// The version of the stored layout, for migrations.
	Version,
}

impl Key {
	pub const ALL: [Key; 5] = [
		Key::Language,
		Key::LastPage,
		Key::ShowAtStartup,
		Key::AutostartMachine,
		Key::Version,
	];

	/// The layout version this program writes.
	pub const CURRENT_VERSION: u32 = 1;

	/// The name in a settings file.
	pub fn name(self) -> &'static str {
		match self {
			Key::Language => "language",
			Key::LastPage => "last_page",
			Key::ShowAtStartup => "show_at_startup",
			Key::AutostartMachine => "autostart_machine",
			Key::Version => "version",
		}
	}

	pub fn from_name(name: &str) -> Option<Key> {
		Key::ALL.into_iter().find(|key| key.name() == name)
	}

	pub fn kind(self) -> Kind {
		match self {
			Key::Language => Kind::Text,
			Key::LastPage | Key::Version => Kind::Number,
			Key::ShowAtStartup | Key::AutostartMachine => Kind::Flag,
		}
	}

	pub fn scope(self) -> Scope {
		match self {
			Key::AutostartMachine => Scope::Machine,
			_ => Scope::User,
		}
	}

	/// The value when no layer has one.
	pub fn default_value(self) -> Value {
		match self {
			Key::Language => Value::Text(String::new()),
			Key::LastPage => Value::Number(0),
			Key::ShowAtStartup => Value::Flag(false),
			Key::AutostartMachine => Value::Flag(true),
			Key::Version => Value::Number(Key::CURRENT_VERSION),
		}
	}

	/// Reads a value for this key from text, as the command line gives it: `true` or `false`, a number, or the text itself.
	pub fn parse_value(self, text: &str) -> Result<Value, Error> {
		match self.kind() {
			Kind::Text => Ok(Value::Text(String::from(text))),
			Kind::Number => text.parse().map(Value::Number).map_err(|_| Error::Type),
			Kind::Flag => match text {
				"true" => Ok(Value::Flag(true)),
				"false" => Ok(Value::Flag(false)),
				_ => Err(Error::Type),
			},
		}
	}
}

impl Value {
	/// The value as the command line shows it.
	pub fn display(&self) -> String {
		match self {
			Value::Text(text) => text.clone(),
			Value::Number(number) => alloc::format!("{number}"),
			Value::Flag(flag) => String::from(if *flag { "true" } else { "false" }),
		}
	}
}
