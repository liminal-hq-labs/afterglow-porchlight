// Starting and not starting: the per-user `Run` value behind "Show this at startup", the machine switch, the live disc and safe mode, and
// the page the tour reopens at.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::format;

use crate::sys;
use crate::util::{module_path, utf16z};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "AfterglowPorchlight";
const APP_KEY: &str = "Software\\Liminal HQ\\Afterglow Porchlight";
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

	/// A string value.
	fn text(&self, name: &str) -> Option<alloc::string::String> {
		let name = utf16z(name);
		let mut kind = 0u32;
		let mut data = [0u8; 128];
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
		if status != sys::ERROR_SUCCESS || kind != sys::REG_SZ {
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

/// Whether the per-user `Run` value is there: the single truth for the "Show this at startup" box.
pub fn run_value_present() -> bool {
	Key::open(sys::HKEY_CURRENT_USER, RUN_KEY, sys::KEY_QUERY_VALUE).is_some_and(|key| key.has_value(RUN_VALUE))
}

/// Writes or deletes the `Run` value. The value starts this program, by the path it is running from (which is
/// `%SystemRoot%\system32\AGPORCH.EXE` on an installed disc), with `/startup`.
pub fn set_run_value(on: bool) -> bool {
	if on {
		let Some(key) = Key::create(sys::HKEY_CURRENT_USER, RUN_KEY) else {
			return false;
		};
		key.set_text(RUN_VALUE, &format!("\"{}\" /startup", module_path()))
	} else {
		match Key::open(sys::HKEY_CURRENT_USER, RUN_KEY, sys::KEY_SET_VALUE | sys::KEY_QUERY_VALUE) {
			Some(key) => !key.has_value(RUN_VALUE) || key.delete(RUN_VALUE),
			None => true,
		}
	}
}

/// The machine switch: `HKLM\Software\Liminal HQ\Afterglow Porchlight` `Autostart` is 0.
pub fn machine_autostart_off() -> bool {
	Key::open(sys::HKEY_LOCAL_MACHINE, APP_KEY, sys::KEY_QUERY_VALUE).and_then(|key| key.number("Autostart")) == Some(0)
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
	Key::open(sys::HKEY_CURRENT_USER, APP_KEY, sys::KEY_QUERY_VALUE).and_then(|key| key.number("LastPage"))
}

pub fn save_last_page(page: u32) {
	if let Some(key) = Key::create(sys::HKEY_CURRENT_USER, APP_KEY) {
		key.set_number("LastPage", page);
	}
}

/// The language the person chose last time, as the tag of its pages file.
pub fn language() -> Option<alloc::string::String> {
	let key = Key::open(sys::HKEY_CURRENT_USER, APP_KEY, sys::KEY_QUERY_VALUE)?;
	key.text("Language")
}

pub fn save_language(tag: &str) {
	if let Some(key) = Key::create(sys::HKEY_CURRENT_USER, APP_KEY) {
		key.set_text("Language", tag);
	}
}
