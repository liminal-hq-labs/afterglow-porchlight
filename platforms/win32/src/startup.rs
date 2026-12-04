// Starting and not starting, and what the program remembers: the registry behind the settings backend, the live disc and safe mode.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;

use porchlight_settings::{
	Backend, Key as SettingKey, MemoryBackend, Registry, RegistryBackend, Root, RoutedBackend, Settings, StoreBackend, TextFiles,
	Value,
};

use crate::sys;
use crate::util::{module_path, utf16z};

const MINI_NT: &str = "SYSTEM\\CurrentControlSet\\Control\\MiniNT";

/// An open key, closed when it goes out of scope.
struct Key(sys::Handle);

impl Key {
	fn open(root: sys::Handle, path: &str, access: u32) -> Option<Key> {
		let path = utf16z(path);
		let mut key = sys::NULL;
		// SAFETY: a NUL-terminated path and a place for the key.
		let status = unsafe { sys::RegOpenKeyExW(root, path.as_ptr(), 0, access, &mut key) };
		(status == sys::ERROR_SUCCESS).then_some(Key(key))
	}

	fn create(root: sys::Handle, path: &str) -> Option<Key> {
		let path = utf16z(path);
		let mut key = sys::NULL;
		let mut disposition = 0u32;
		// SAFETY: a NUL-terminated path and places for the key and the disposition.
		let status = unsafe {
			sys::RegCreateKeyExW(
				root,
				path.as_ptr(),
				0,
				core::ptr::null(),
				0,
				sys::KEY_SET_VALUE | sys::KEY_QUERY_VALUE,
				core::ptr::null(),
				&mut key,
				&mut disposition,
			)
		};
		(status == sys::ERROR_SUCCESS).then_some(Key(key))
	}

	/// A DWORD value, or a string value that reads as a number.
	fn number(&self, name: &str) -> Option<u32> {
		let name = utf16z(name);
		let mut kind = 0u32;
		let mut data = [0u8; 32];
		let mut size = data.len() as u32;
		// SAFETY: a NUL-terminated name and a buffer of the size passed.
		let status = unsafe {
			sys::RegQueryValueExW(
				self.0,
				name.as_ptr(),
				core::ptr::null(),
				&mut kind,
				data.as_mut_ptr(),
				&mut size,
			)
		};
		if status != sys::ERROR_SUCCESS {
			return None;
		}
		match kind {
			sys::REG_DWORD if size >= 4 => Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]])),
			sys::REG_SZ => {
				let units: alloc::vec::Vec<u16> = data[..size as usize]
					.as_chunks::<2>()
					.0
					.iter()
					.map(|pair| u16::from_le_bytes(*pair))
					.take_while(|&unit| unit != 0)
					.collect();
				crate::util::from_utf16(&units).trim().parse().ok()
			}
			_ => None,
		}
	}

	/// A string value, of any length (a pointer scheme is a line of 15 paths).
	fn text(&self, name: &str) -> Option<alloc::string::String> {
		let name = utf16z(name);
		let mut kind = 0u32;
		let mut size = 0u32;
		// SAFETY: a NUL-terminated name; only the size is asked for.
		let first = unsafe {
			sys::RegQueryValueExW(
				self.0,
				name.as_ptr(),
				core::ptr::null(),
				&mut kind,
				core::ptr::null_mut(),
				&mut size,
			)
		};
		if first != sys::ERROR_SUCCESS || (kind != sys::REG_SZ && kind != sys::REG_EXPAND_SZ) || size > 16384 {
			return None;
		}
		let mut data = alloc::vec![0u8; size as usize + 2];
		// SAFETY: a NUL-terminated name and a buffer of the size passed.
		let status = unsafe {
			sys::RegQueryValueExW(
				self.0,
				name.as_ptr(),
				core::ptr::null(),
				&mut kind,
				data.as_mut_ptr(),
				&mut size,
			)
		};
		if status != sys::ERROR_SUCCESS {
			return None;
		}
		let units: alloc::vec::Vec<u16> = data[..size as usize]
			.as_chunks::<2>()
			.0
			.iter()
			.map(|pair| u16::from_le_bytes(*pair))
			.take_while(|&unit| unit != 0)
			.collect();
		Some(crate::util::from_utf16(&units))
	}

	fn has_value(&self, name: &str) -> bool {
		let name = utf16z(name);
		let mut size = 0u32;
		// SAFETY: a NUL-terminated name; only the size is asked for.
		unsafe {
			sys::RegQueryValueExW(
				self.0,
				name.as_ptr(),
				core::ptr::null(),
				core::ptr::null_mut(),
				core::ptr::null_mut(),
				&mut size,
			) == sys::ERROR_SUCCESS
		}
	}

	fn set_text(&self, name: &str, value: &str) -> bool {
		let name = utf16z(name);
		let value = utf16z(value);
		// SAFETY: NUL-terminated strings; the size counts bytes including the terminator.
		unsafe {
			sys::RegSetValueExW(
				self.0,
				name.as_ptr(),
				0,
				sys::REG_SZ,
				value.as_ptr().cast(),
				(value.len() * 2) as u32,
			) == sys::ERROR_SUCCESS
		}
	}

	fn set_text_kind(&self, name: &str, value: &str, kind: u32) -> bool {
		let name = utf16z(name);
		let value = utf16z(value);
		// SAFETY: NUL-terminated strings; the size counts bytes including the terminator.
		unsafe {
			sys::RegSetValueExW(
				self.0,
				name.as_ptr(),
				0,
				kind,
				value.as_ptr().cast(),
				(value.len() * 2) as u32,
			) == sys::ERROR_SUCCESS
		}
	}

	fn set_number(&self, name: &str, value: u32) -> bool {
		let name = utf16z(name);
		let bytes = value.to_le_bytes();
		// SAFETY: a NUL-terminated name and four bytes of data.
		unsafe { sys::RegSetValueExW(self.0, name.as_ptr(), 0, sys::REG_DWORD, bytes.as_ptr(), 4) == sys::ERROR_SUCCESS }
	}

	fn delete(&self, name: &str) -> bool {
		let name = utf16z(name);
		// SAFETY: a NUL-terminated name.
		unsafe { sys::RegDeleteValueW(self.0, name.as_ptr()) == sys::ERROR_SUCCESS }
	}
}

impl Drop for Key {
	fn drop(&mut self) {
		// SAFETY: the key was opened by `open` or `create`.
		unsafe { sys::RegCloseKey(self.0) };
	}
}

fn root_handle(root: Root) -> sys::Handle {
	match root {
		Root::CurrentUser => sys::HKEY_CURRENT_USER,
		Root::LocalMachine => sys::HKEY_LOCAL_MACHINE,
	}
}

/// The real registry, behind the settings backend's trait.
struct WinRegistry;

impl Registry for WinRegistry {
	fn text(&self, root: Root, path: &str, name: &str) -> Option<String> {
		Key::open(root_handle(root), path, sys::KEY_QUERY_VALUE)?.text(name)
	}

	fn number(&self, root: Root, path: &str, name: &str) -> Option<u32> {
		Key::open(root_handle(root), path, sys::KEY_QUERY_VALUE)?.number(name)
	}

	fn exists(&self, root: Root, path: &str, name: &str) -> bool {
		Key::open(root_handle(root), path, sys::KEY_QUERY_VALUE).is_some_and(|key| key.has_value(name))
	}

	fn set_text(&mut self, root: Root, path: &str, name: &str, value: &str) -> bool {
		Key::create(root_handle(root), path).is_some_and(|key| key.set_text(name, value))
	}

	fn set_number(&mut self, root: Root, path: &str, name: &str, value: u32) -> bool {
		Key::create(root_handle(root), path).is_some_and(|key| key.set_number(name, value))
	}

	fn delete(&mut self, root: Root, path: &str, name: &str) -> bool {
		Key::open(root_handle(root), path, sys::KEY_SET_VALUE | sys::KEY_QUERY_VALUE).is_some_and(|key| key.delete(name))
	}
}

/// The value of an environment variable, or `None` when it is not set.
fn env(name: &str) -> Option<String> {
	let written = format!("%{name}%");
	let value = crate::util::expand(&written);
	if value == written || value.is_empty() {
		None
	} else {
		Some(value)
	}
}

/// The program's folder, `\\Afterglow\\Porchlight` under Program Files (WLC-43): where a remix puts its pages, images and `settings.toml`.
/// The folder the program runs from counts when it is named that way, whatever the drive and however Setup spelled Program Files (German
/// ReactOS says `Programme`); else `%ProgramFiles%` is used, and if that is not set (the live disc), the registry's `ProgramFilesDir`.
/// A system that has none of them has no such folder, and the program runs on what is inside it.
pub fn program_folder() -> Option<String> {
	const LEAF: &str = "\\Afterglow\\Porchlight";
	let own = module_path();
	if let Some(at) = own.rfind('\\') {
		let folder = &own[..at];
		if folder.len() > LEAF.len() && folder[folder.len() - LEAF.len()..].eq_ignore_ascii_case(LEAF) {
			return Some(String::from(folder));
		}
	}
	let base = env("ProgramFiles").or_else(|| {
		Key::open(
			sys::HKEY_LOCAL_MACHINE,
			"SOFTWARE\\Microsoft\\Windows\\CurrentVersion",
			sys::KEY_QUERY_VALUE,
		)?
		.text("ProgramFilesDir")
		.map(|dir| crate::util::expand(&dir))
	})?;
	Some(format!("{}{LEAF}", base.trim_end_matches('\\')))
}

/// The person's settings file, `%APPDATA%\Liminal HQ\Afterglow Porchlight\settings.toml` (WLC-38). ReactOS does not set `%APPDATA%`, so
/// `%USERPROFILE%\Application Data` is the second place.
fn user_settings_path() -> Option<String> {
	let base = env("APPDATA")
		.or_else(|| env("USERPROFILE").map(|profile| format!("{}\\Application Data", profile.trim_end_matches('\\'))))?;
	Some(format!(
		"{}\\Liminal HQ\\Afterglow Porchlight\\settings.toml",
		base.trim_end_matches('\\')
	))
}

/// Files for the store backend: read with `read_text`, written by a temporary file and a rename.
struct WinFiles;

impl TextFiles for WinFiles {
	fn read(&self, path: &str) -> Result<Option<String>, String> {
		if !crate::util::exists(path) {
			return Ok(None);
		}
		crate::util::read_text(path)
			.map(Some)
			.ok_or_else(|| String::from("the file cannot be read"))
	}

	fn write_atomic(&mut self, path: &str, text: &str) -> Result<(), String> {
		// the folders, one level at a time; each that is already there says so and is left
		for (at, _) in path.match_indices('\\').skip(1) {
			let folder = utf16z(&path[..at]);
			// SAFETY: a NUL-terminated path.
			unsafe { sys::CreateDirectoryW(folder.as_ptr(), core::ptr::null()) };
		}
		let temporary = format!("{path}.tmp");
		let wide_temporary = utf16z(&temporary);
		let wide_path = utf16z(path);
		// SAFETY: NUL-terminated paths; the write is of the bytes of `text`.
		let written = unsafe {
			let file = sys::CreateFileW(
				wide_temporary.as_ptr(),
				sys::GENERIC_WRITE,
				0,
				core::ptr::null(),
				sys::CREATE_ALWAYS,
				0,
				sys::NULL,
			);
			if file == sys::INVALID_HANDLE_VALUE {
				return Err(String::from("the folder cannot be written to"));
			}
			let mut count = 0u32;
			let ok = sys::WriteFile(file, text.as_ptr(), text.len() as u32, &mut count, core::ptr::null_mut()) != 0
				&& count as usize == text.len();
			sys::CloseHandle(file);
			ok
		};
		if !written {
			return Err(String::from("the file cannot be written"));
		}
		if crate::util::exists(path) {
			let previous = utf16z(&format!("{path}.previous"));
			// SAFETY: NUL-terminated paths.
			unsafe { sys::CopyFileW(wide_path.as_ptr(), previous.as_ptr(), 0) };
		}
		// SAFETY: NUL-terminated paths.
		let moved = unsafe {
			sys::MoveFileExW(
				wide_temporary.as_ptr(),
				wide_path.as_ptr(),
				sys::MOVEFILE_REPLACE_EXISTING | sys::MOVEFILE_WRITE_THROUGH,
			)
		};
		if moved == 0 {
			Err(String::from("the file cannot be replaced"))
		} else {
			Ok(())
		}
	}
}

/// The program's settings (WLC-37): the built-in defaults, a remix's `settings.toml` in the program's folder under Program Files, the
/// machine's registry switch, and the person's own values (WLC-40): their file under `%APPDATA%` where it can be written, the registry
/// values the program used before the file existed where it cannot (the live disc's profile is read-only), and the `Run` value for the
/// autostart. The only code that knows where a setting lives is here and in the backends.
pub fn settings() -> Settings {
	let file: Box<dyn Backend> = match user_settings_path().and_then(|path| StoreBackend::open(WinFiles, path).ok()) {
		Some(store) => Box::new(store),
		// no profile folder, or a file that does not read: nothing to write to, so the registry holds the values
		None => Box::new(MemoryBackend::from_text("")),
	};
	let command = format!("\"{}\" /startup", module_path());
	let user = RoutedBackend::new(
		Box::new(RegistryBackend::user(WinRegistry, command.clone())),
		file,
		Box::new(RegistryBackend::user(WinRegistry, command)),
	);
	let mut settings = Settings::new(Box::new(user));
	if let Some(text) = program_folder().and_then(|folder| crate::util::read_text(&format!("{folder}\\settings.toml"))) {
		settings = settings.with_machine_layer(Box::new(MemoryBackend::from_text(&text)));
	}
	settings.with_machine_layer(Box::new(RegistryBackend::machine(WinRegistry)))
}

/// Whether the tour starts by itself for this person: the single truth for the "Show this at startup" box.
pub fn run_value_present() -> bool {
	settings().flag(SettingKey::ShowAtStartup)
}

/// Writes or deletes the `Run` value. The value starts this program, by the path it is running from (which is
/// `%SystemRoot%\system32\AGPORCH.EXE` on an installed disc), with `/startup`.
pub fn set_run_value(on: bool) -> bool {
	settings().set(SettingKey::ShowAtStartup, Value::Flag(on)).is_ok()
}

/// The machine switch: automatic starts are off on this machine (the `Autostart` registry value is 0, or a remix's settings file says so).
pub fn machine_autostart_off() -> bool {
	!settings().flag(SettingKey::AutostartMachine)
}

/// Whether this is the live disc: its registry has the `MiniNT` key.
pub fn live_disc() -> bool {
	Key::open(sys::HKEY_LOCAL_MACHINE, MINI_NT, sys::KEY_QUERY_VALUE).is_some()
}

/// Whether Windows started in safe mode.
pub fn safe_mode() -> bool {
	// SAFETY: a plain metric query.
	unsafe { sys::GetSystemMetrics(sys::SM_CLEANBOOT) != 0 }
}

/// The page the tour was closed on, saved per user.
pub fn last_page() -> Option<u32> {
	let settings = settings();
	Some(settings.number(SettingKey::LastPage))
}

pub fn save_last_page(page: u32) {
	let _ = settings().set(SettingKey::LastPage, Value::Number(page));
}

/// The language the person chose last time, as the tag of its pages file. A remix's settings file can give a default.
pub fn language() -> Option<String> {
	Some(settings().text(SettingKey::Language)).filter(|tag| !tag.is_empty())
}

pub fn save_language(tag: &str) {
	let _ = settings().set(SettingKey::Language, Value::Text(String::from(tag)));
}

/// A registry text value by `HKCU\\path|Name` or `HKLM\\path|Name` (an empty name is the key's default), for the choosers' "what is chosen now".
pub fn registry_spec(spec: &str) -> Option<String> {
	let (location, name) = spec.split_once('|')?;
	let (hive, path) = location.split_once('\\')?;
	let root = match hive {
		"HKCU" => sys::HKEY_CURRENT_USER,
		"HKLM" => sys::HKEY_LOCAL_MACHINE,
		_ => return None,
	};
	Key::open(root, path, sys::KEY_QUERY_VALUE)?.text(name)
}

/// The pointer schemes' list: a scheme's 15 comma-separated cursor paths, from the system's own list (`hivesft.inf`).
pub fn system_cursor_scheme(name: &str) -> Option<String> {
	Key::open(
		sys::HKEY_LOCAL_MACHINE,
		"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Control Panel\\Cursors\\Schemes",
		sys::KEY_QUERY_VALUE,
	)?
	.text(name)
}

/// Writes a user pointer value under `HKCU\\Control Panel\\Cursors`: `expand` stores it as `REG_EXPAND_SZ`, as the Mouse applet does.
pub fn set_user_cursor(name: &str, value: &str, expand: bool) -> bool {
	Key::create(sys::HKEY_CURRENT_USER, "Control Panel\\Cursors")
		.is_some_and(|key| key.set_text_kind(name, value, if expand { sys::REG_EXPAND_SZ } else { sys::REG_SZ }))
}

pub fn set_user_cursor_source(source: u32) -> bool {
	Key::create(sys::HKEY_CURRENT_USER, "Control Panel\\Cursors").is_some_and(|key| key.set_number("Scheme Source", source))
}
