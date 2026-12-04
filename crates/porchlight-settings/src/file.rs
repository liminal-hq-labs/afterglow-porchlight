// The file backend: the settings in a TOML file in the operating system's standard config folder, written atomically.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The standard places, as Tauri's path resolver and the `dirs` crate it uses give them for an app's config folder: on Linux
//! `$XDG_CONFIG_HOME` (when it is an absolute path) or `~/.config`, on Windows `%APPDATA%`, on macOS `~/Library/Application Support`, and the
//! app's own folder inside (`porchlight` on Linux, `Liminal HQ\Afterglow Porchlight` on Windows and macOS), then `settings.toml`.
//! A write goes to a temporary file in the same folder, is flushed, and replaces the real file by a rename, so a crash leaves the old
//! file or the new one and never half of one; the file it replaces is kept once as `settings.toml.previous`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::key::{Error, Key, Value};
use crate::layers::Backend;
use crate::store::{StoreBackend, TextFiles};

/// An operating system, for the config folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
	Linux,
	Windows,
	MacOs,
}

impl Os {
	pub fn current() -> Os {
		if cfg!(windows) {
			Os::Windows
		} else if cfg!(target_os = "macos") {
			Os::MacOs
		} else {
			Os::Linux
		}
	}
}

/// The folder holding `settings.toml` for an operating system, from an environment lookup (so tests need no real environment).
pub fn config_dir(os: Os, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
	let absolute = |value: String| Some(PathBuf::from(value)).filter(|path| path.is_absolute());
	match os {
		Os::Linux => {
			let base = env("XDG_CONFIG_HOME").and_then(absolute).or_else(|| {
				env("HOME")
					.and_then(absolute)
					.map(|home| home.join(".config"))
			})?;
			Some(base.join("porchlight"))
		}
		Os::Windows => {
			let base = env("APPDATA").and_then(absolute)?;
			Some(base.join("Liminal HQ").join("Afterglow Porchlight"))
		}
		Os::MacOs => {
			let home = env("HOME").and_then(absolute)?;
			Some(
				home.join("Library")
					.join("Application Support")
					.join("Liminal HQ")
					.join("Afterglow Porchlight"),
			)
		}
	}
}

/// The settings file of this machine's current user.
pub fn default_path() -> Option<PathBuf> {
	config_dir(Os::current(), &|name| std::env::var(name).ok()).map(|dir| dir.join("settings.toml"))
}

/// The host's file system: reads and atomic writes with `std::fs`.
pub struct StdFiles;

impl TextFiles for StdFiles {
	fn read(&self, path: &str) -> Result<Option<String>, String> {
		match fs::read_to_string(path) {
			Ok(text) => Ok(Some(text)),
			Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
			Err(error) => Err(error.to_string()),
		}
	}

	fn write_atomic(&mut self, path: &str, text: &str) -> Result<(), String> {
		let path = PathBuf::from(path);
		let fail = |error: std::io::Error| error.to_string();
		if let Some(folder) = path.parent() {
			fs::create_dir_all(folder).map_err(fail)?;
		}
		let mut temporary = path.clone().into_os_string();
		temporary.push(".tmp");
		let temporary = PathBuf::from(temporary);
		let mut handle = fs::File::create(&temporary).map_err(fail)?;
		handle.write_all(text.as_bytes()).map_err(fail)?;
		handle.sync_all().map_err(fail)?;
		drop(handle);
		// One previous copy stays beside the file, for the day a change turns out wrong.
		if path.exists() {
			let mut previous = path.clone().into_os_string();
			previous.push(".previous");
			let _ = fs::copy(&path, PathBuf::from(previous));
		}
		fs::rename(&temporary, &path).map_err(fail)
	}
}

/// The settings in a file on the host. Opening a file that is not there gives empty settings, and the first write makes it and its folder.
pub struct FileBackend {
	inner: StoreBackend<StdFiles>,
	path: PathBuf,
}

impl FileBackend {
	pub fn open(path: impl Into<PathBuf>) -> Result<FileBackend, Error> {
		let path = path.into();
		let inner = StoreBackend::open(StdFiles, path.to_string_lossy().into_owned())?;
		Ok(FileBackend { inner, path })
	}

	pub fn path(&self) -> &Path {
		&self.path
	}

	/// Every pair in the file, known keys first and then the unknown ones, for `settings list`.
	pub fn entries(&self) -> Vec<(String, Value)> {
		self.inner.entries()
	}
}

impl Backend for FileBackend {
	fn read(&self, key: Key) -> Option<Value> {
		self.inner.read(key)
	}

	fn write(&mut self, key: Key, value: Option<Value>) -> Result<(), Error> {
		self.inner.write(key, value)
	}
}
