// The registry backend: the settings as ReactOS and Windows keep them, under the value names Porchlight has always used.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The registry is reached through the small [`Registry`] trait, so the backend's logic is tested on the host against [`FakeRegistry`] and the
//! program supplies the real one. The layout is the one the program has always had, so nothing already installed breaks:
//!
//! | Key | Where | Type |
//! |---|---|---|
//! | `Language` | `HKCU\Software\Liminal HQ\Afterglow Porchlight` `Language` | string |
//! | `LastPage` | the same key, `LastPage` | DWORD |
//! | `ShowAtStartup` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` `AfterglowPorchlight`: present means true | string |
//! | `AutostartMachine` | `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart`: 0 means false | DWORD (a string that reads as 0 also counts) |
//! | `Version` | the user key, `SettingsVersion` | DWORD |

use alloc::collections::BTreeMap;
use alloc::string::String;

use crate::key::{Error, Key, Scope, Value};
use crate::layers::Backend;

/// A registry root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Root {
	CurrentUser,
	LocalMachine,
}

const APP_KEY: &str = "Software\\Liminal HQ\\Afterglow Porchlight";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "AfterglowPorchlight";

/// The few registry operations the backend needs.
pub trait Registry {
	fn text(&self, root: Root, path: &str, name: &str) -> Option<String>;
	fn number(&self, root: Root, path: &str, name: &str) -> Option<u32>;
	fn exists(&self, root: Root, path: &str, name: &str) -> bool;
	fn set_text(&mut self, root: Root, path: &str, name: &str, value: &str) -> bool;
	fn set_number(&mut self, root: Root, path: &str, name: &str, value: u32) -> bool;
	fn delete(&mut self, root: Root, path: &str, name: &str) -> bool;
}

/// The registry's side of the settings. A user backend holds the user keys on `HKCU`; a machine backend holds the machine keys on `HKLM`.
pub struct RegistryBackend<R: Registry> {
	registry: R,
	scope: Scope,
	run_command: String,
}

impl<R: Registry> RegistryBackend<R> {
	/// The person's own values. `run_command` is the text of the `Run` value that "show at startup" writes, such as `"C:\ReactOS\system32\AGPORCH.EXE" /startup`.
	pub fn user(registry: R, run_command: String) -> RegistryBackend<R> {
		RegistryBackend {
			registry,
			scope: Scope::User,
			run_command,
		}
	}

	/// The machine's policy: the `HKLM` switch.
	pub fn machine(registry: R) -> RegistryBackend<R> {
		RegistryBackend {
			registry,
			scope: Scope::Machine,
			run_command: String::new(),
		}
	}

	pub fn registry(&self) -> &R {
		&self.registry
	}
}

impl<R: Registry> Backend for RegistryBackend<R> {
	fn read(&self, key: Key) -> Option<Value> {
		if key.scope() != self.scope {
			return None;
		}
		match key {
			Key::Language => self
				.registry
				.text(Root::CurrentUser, APP_KEY, "Language")
				.map(Value::Text),
			Key::LastPage => self
				.registry
				.number(Root::CurrentUser, APP_KEY, "LastPage")
				.map(Value::Number),
			Key::Version => self
				.registry
				.number(Root::CurrentUser, APP_KEY, "SettingsVersion")
				.map(Value::Number),
			Key::ShowAtStartup => Some(Value::Flag(self.registry.exists(
				Root::CurrentUser,
				RUN_KEY,
				RUN_VALUE,
			))),
			Key::AutostartMachine => {
				let number = self
					.registry
					.number(Root::LocalMachine, APP_KEY, "Autostart")
					.or_else(|| {
						self.registry
							.text(Root::LocalMachine, APP_KEY, "Autostart")
							.and_then(|text| text.trim().parse().ok())
					})?;
				Some(Value::Flag(number != 0))
			}
		}
	}

	fn write(&mut self, key: Key, value: Option<Value>) -> Result<(), Error> {
		if key.scope() != self.scope {
			return Err(Error::ReadOnly);
		}
		let done = match (key, value) {
			(Key::Language, Some(Value::Text(text))) => {
				self.registry
					.set_text(Root::CurrentUser, APP_KEY, "Language", &text)
			}
			(Key::LastPage, Some(Value::Number(number))) => {
				self.registry
					.set_number(Root::CurrentUser, APP_KEY, "LastPage", number)
			}
			(Key::Version, Some(Value::Number(number))) => {
				self.registry
					.set_number(Root::CurrentUser, APP_KEY, "SettingsVersion", number)
			}
			(Key::ShowAtStartup, Some(Value::Flag(true))) => {
				self.registry
					.set_text(Root::CurrentUser, RUN_KEY, RUN_VALUE, &self.run_command)
			}
			(Key::ShowAtStartup, Some(Value::Flag(false)) | None) => {
				!self.registry.exists(Root::CurrentUser, RUN_KEY, RUN_VALUE)
					|| self.registry.delete(Root::CurrentUser, RUN_KEY, RUN_VALUE)
			}
			(Key::Language, None) => {
				!self.registry.exists(Root::CurrentUser, APP_KEY, "Language")
					|| self.registry.delete(Root::CurrentUser, APP_KEY, "Language")
			}
			(Key::LastPage, None) => {
				!self.registry.exists(Root::CurrentUser, APP_KEY, "LastPage")
					|| self.registry.delete(Root::CurrentUser, APP_KEY, "LastPage")
			}
			(Key::Version, None) => {
				!self
					.registry
					.exists(Root::CurrentUser, APP_KEY, "SettingsVersion")
					|| self
						.registry
						.delete(Root::CurrentUser, APP_KEY, "SettingsVersion")
			}
			(Key::AutostartMachine, Some(Value::Flag(flag))) => {
				self.registry
					.set_number(Root::LocalMachine, APP_KEY, "Autostart", u32::from(flag))
			}
			(Key::AutostartMachine, None) => {
				!self
					.registry
					.exists(Root::LocalMachine, APP_KEY, "Autostart")
					|| self
						.registry
						.delete(Root::LocalMachine, APP_KEY, "Autostart")
			}
			_ => return Err(Error::Type),
		};
		if done {
			Ok(())
		} else {
			Err(Error::Store(String::from(
				"the registry refused the change",
			)))
		}
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Stored {
	Text(String),
	Number(u32),
}

/// A registry in memory, for tests of the backend on the host.
#[derive(Debug, Default)]
pub struct FakeRegistry {
	values: BTreeMap<(Root, String, String), Stored>,
}

impl FakeRegistry {
	pub fn new() -> FakeRegistry {
		FakeRegistry::default()
	}

	fn id(root: Root, path: &str, name: &str) -> (Root, String, String) {
		(root, path.to_ascii_lowercase(), name.to_ascii_lowercase())
	}
}

impl Registry for FakeRegistry {
	fn text(&self, root: Root, path: &str, name: &str) -> Option<String> {
		match self.values.get(&Self::id(root, path, name))? {
			Stored::Text(text) => Some(text.clone()),
			Stored::Number(_) => None,
		}
	}

	fn number(&self, root: Root, path: &str, name: &str) -> Option<u32> {
		match self.values.get(&Self::id(root, path, name))? {
			Stored::Number(number) => Some(*number),
			Stored::Text(_) => None,
		}
	}

	fn exists(&self, root: Root, path: &str, name: &str) -> bool {
		self.values.contains_key(&Self::id(root, path, name))
	}

	fn set_text(&mut self, root: Root, path: &str, name: &str, value: &str) -> bool {
		self.values.insert(
			Self::id(root, path, name),
			Stored::Text(String::from(value)),
		);
		true
	}

	fn set_number(&mut self, root: Root, path: &str, name: &str, value: u32) -> bool {
		self.values
			.insert(Self::id(root, path, name), Stored::Number(value));
		true
	}

	fn delete(&mut self, root: Root, path: &str, name: &str) -> bool {
		self.values.remove(&Self::id(root, path, name)).is_some()
	}
}
