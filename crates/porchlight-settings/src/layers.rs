// The backend trait, an in-memory backend and the layers that make settings.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::key::{Error, Key, Scope, Value};
use crate::textfile::SettingsFile;

/// A place settings are kept. A backend reads and writes the keys it holds, by key, and says nothing about the rest.
pub trait Backend {
	/// The value stored for a key, or `None` when the backend has none.
	fn read(&self, key: Key) -> Option<Value>;
	/// Stores a value, or removes the key's value with `None`.
	fn write(&mut self, key: Key, value: Option<Value>) -> Result<(), Error>;
}

/// A backend in memory, which tests use and the program uses for a remix's settings file (read-only there).
#[derive(Debug, Default)]
pub struct MemoryBackend {
	values: BTreeMap<Key, Value>,
	read_only: bool,
}

impl MemoryBackend {
	pub fn new() -> MemoryBackend {
		MemoryBackend::default()
	}

	/// A read-only backend from the text of a settings file, such as a remix's `settings.toml`. A file that does not read gives an empty one.
	pub fn from_text(text: &str) -> MemoryBackend {
		let file = SettingsFile::parse(text).unwrap_or_default();
		MemoryBackend {
			values: file.known,
			read_only: true,
		}
	}
}

impl Backend for MemoryBackend {
	fn read(&self, key: Key) -> Option<Value> {
		self.values.get(&key).cloned()
	}

	fn write(&mut self, key: Key, value: Option<Value>) -> Result<(), Error> {
		if self.read_only {
			return Err(Error::ReadOnly);
		}
		match value {
			Some(value) => {
				if value.kind() != key.kind() {
					return Err(Error::Type);
				}
				self.values.insert(key, value);
			}
			None => {
				self.values.remove(&key);
			}
		}
		Ok(())
	}
}

type Listener = Box<dyn FnMut(Key, &Value)>;

/// Settings: machine layers, a person's own layer and the defaults, with typed access and change events.
///
/// For a user key the person's own value wins, then the machine layers from the last added to the first, then the default. For a machine
/// key only the machine layers count, the last added first, then the default: a person's own value never overrides policy.
pub struct Settings {
	machine: Vec<Box<dyn Backend>>,
	user: Box<dyn Backend>,
	listeners: Vec<Listener>,
}

impl Settings {
	pub fn new(user: Box<dyn Backend>) -> Settings {
		Settings {
			machine: Vec::new(),
			user,
			listeners: Vec::new(),
		}
	}

	/// Adds a machine layer above those already added: a remix's file first, then the machine's registry, say.
	pub fn with_machine_layer(mut self, layer: Box<dyn Backend>) -> Settings {
		self.machine.push(layer);
		self
	}

	/// Calls `listener` after every successful change made through this `Settings`.
	pub fn on_change(&mut self, listener: Listener) {
		self.listeners.push(listener);
	}

	/// The value a key has now.
	pub fn get(&self, key: Key) -> Value {
		if key.scope() == Scope::User
			&& let Some(value) = self
				.user
				.read(key)
				.filter(|value| value.kind() == key.kind())
		{
			return value;
		}
		for layer in self.machine.iter().rev() {
			if let Some(value) = layer.read(key).filter(|value| value.kind() == key.kind()) {
				return value;
			}
		}
		key.default_value()
	}

	pub fn text(&self, key: Key) -> String {
		match self.get(key) {
			Value::Text(text) => text,
			other => other.display(),
		}
	}

	pub fn number(&self, key: Key) -> u32 {
		match self.get(key) {
			Value::Number(number) => number,
			_ => 0,
		}
	}

	pub fn flag(&self, key: Key) -> bool {
		matches!(self.get(key), Value::Flag(true))
	}

	/// Sets a person's own value. A machine key cannot be set here, and the value must be of the key's type.
	pub fn set(&mut self, key: Key, value: Value) -> Result<(), Error> {
		if key.scope() == Scope::Machine {
			return Err(Error::MachineOnly);
		}
		if value.kind() != key.kind() {
			return Err(Error::Type);
		}
		self.user.write(key, Some(value.clone()))?;
		for listener in &mut self.listeners {
			listener(key, &value);
		}
		Ok(())
	}

	/// Forgets a person's own value, so the machine layer's or the default shows again.
	pub fn reset(&mut self, key: Key) -> Result<(), Error> {
		if key.scope() == Scope::Machine {
			return Err(Error::MachineOnly);
		}
		self.user.write(key, None)?;
		let now = self.get(key);
		for listener in &mut self.listeners {
			listener(key, &now);
		}
		Ok(())
	}
}
