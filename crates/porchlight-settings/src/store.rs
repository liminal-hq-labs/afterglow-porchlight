// The file backend's logic, over a tiny file-system trait, so the ReactOS program (no standard library) and the host share it.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::string::String;

use crate::key::{Error, Key, Value};
use crate::layers::Backend;
use crate::textfile::SettingsFile;

/// The two things a settings file needs from a file system. Paths are text, in the host's own form.
pub trait TextFiles {
	/// The text of a file, `Ok(None)` when it is not there, `Err` for any other failure.
	fn read(&self, path: &str) -> Result<Option<String>, String>;
	/// Replaces the file's text so that a crash leaves the old file or the new one, makes its folders, and keeps the file it replaces once as
	/// `<path>.previous`.
	fn write_atomic(&mut self, path: &str, text: &str) -> Result<(), String>;
}

/// The settings in one file on a [`TextFiles`]. Opening a file that is not there gives empty settings.
pub struct StoreBackend<F: TextFiles> {
	files: F,
	path: String,
	file: SettingsFile,
}

impl<F: TextFiles> StoreBackend<F> {
	pub fn open(files: F, path: impl Into<String>) -> Result<StoreBackend<F>, Error> {
		let path = path.into();
		let file = match files.read(&path) {
			Ok(Some(text)) => SettingsFile::parse(&text)
				.map_err(|why| Error::Store(alloc::format!("{path}: {why}")))?,
			Ok(None) => SettingsFile {
				version: Key::CURRENT_VERSION,
				..SettingsFile::default()
			},
			Err(why) => return Err(Error::Store(alloc::format!("{path}: {why}"))),
		};
		Ok(StoreBackend { files, path, file })
	}

	pub fn path(&self) -> &str {
		&self.path
	}

	/// Every pair in the file, known keys first and then the unknown ones.
	pub fn entries(&self) -> alloc::vec::Vec<(String, Value)> {
		let mut out: alloc::vec::Vec<(String, Value)> = Key::ALL
			.into_iter()
			.filter_map(|key| {
				self.file
					.known
					.get(&key)
					.map(|value| (String::from(key.name()), value.clone()))
			})
			.collect();
		out.extend(self.file.unknown.iter().cloned());
		out
	}
}

impl<F: TextFiles> Backend for StoreBackend<F> {
	fn read(&self, key: Key) -> Option<Value> {
		self.file.known.get(&key).cloned()
	}

	fn write(&mut self, key: Key, value: Option<Value>) -> Result<(), Error> {
		if key == Key::Version || self.file.newer {
			return Err(Error::ReadOnly);
		}
		let before = self.file.clone();
		match value {
			Some(value) => {
				if value.kind() != key.kind() {
					return Err(Error::Type);
				}
				self.file.known.insert(key, value);
			}
			None => {
				self.file.known.remove(&key);
			}
		}
		self.file.version = Key::CURRENT_VERSION;
		if let Err(why) = self.files.write_atomic(&self.path, &self.file.render()) {
			self.file = before;
			return Err(Error::Store(alloc::format!("{}: {why}", self.path)));
		}
		Ok(())
	}
}

/// Routes keys to the right store: `Run` (the per-user autostart) to the registry, everything else to a file with the registry's old values as
/// a fallback. A value found only in the fallback is used (settings made before the file existed), and the next write to the file clears the
/// fallback's copy. If the file cannot be written (a read-only profile, as on the live disc), the write goes to the fallback instead.
pub struct RoutedBackend {
	autostart: alloc::boxed::Box<dyn Backend>,
	file: alloc::boxed::Box<dyn Backend>,
	fallback: alloc::boxed::Box<dyn Backend>,
}

impl RoutedBackend {
	pub fn new(
		autostart: alloc::boxed::Box<dyn Backend>,
		file: alloc::boxed::Box<dyn Backend>,
		fallback: alloc::boxed::Box<dyn Backend>,
	) -> RoutedBackend {
		RoutedBackend {
			autostart,
			file,
			fallback,
		}
	}
}

impl Backend for RoutedBackend {
	fn read(&self, key: Key) -> Option<Value> {
		if key == Key::ShowAtStartup {
			return self.autostart.read(key);
		}
		self.file.read(key).or_else(|| self.fallback.read(key))
	}

	fn write(&mut self, key: Key, value: Option<Value>) -> Result<(), Error> {
		if key == Key::ShowAtStartup {
			return self.autostart.write(key, value);
		}
		match self.file.write(key, value.clone()) {
			Ok(()) => {
				let _ = self.fallback.write(key, None);
				Ok(())
			}
			Err(_) => self.fallback.write(key, value),
		}
	}
}
