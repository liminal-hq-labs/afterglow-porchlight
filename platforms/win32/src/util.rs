// Small helpers over the Win32 calls: UTF-16 text, environment expansion, the system folder, this program's path and file checks.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::sys;

/// UTF-16 units without a terminator.
pub fn utf16(text: &str) -> Vec<u16> {
	text.encode_utf16().collect()
}

/// UTF-16 units with the terminating NUL Windows wants.
pub fn utf16z(text: &str) -> Vec<u16> {
	let mut units = utf16(text);
	units.push(0);
	units
}

/// Text from UTF-16 units; anything that is not valid becomes `?`.
pub fn from_utf16(units: &[u16]) -> String {
	char::decode_utf16(units.iter().copied())
		.map(|unit| unit.unwrap_or('?'))
		.collect()
}

/// Replaces `%NAME%` with its value, as the system does. A name that is not set stays as written.
pub fn expand(text: &str) -> String {
	let source = utf16z(text);
	// SAFETY: a NUL-terminated string and a buffer of the size passed; the first call asks how many units the result needs.
	unsafe {
		let needed = sys::ExpandEnvironmentStringsW(source.as_ptr(), core::ptr::null_mut(), 0) as usize;
		if needed == 0 {
			return String::from(text);
		}
		let mut buffer = vec![0u16; needed];
		let written = sys::ExpandEnvironmentStringsW(source.as_ptr(), buffer.as_mut_ptr(), needed as u32) as usize;
		if written == 0 || written > needed {
			return String::from(text);
		}
		from_utf16(&buffer[..written - 1])
	}
}

/// `%SystemRoot%\system32`, as the system reports it.
pub fn system_directory() -> String {
	let mut buffer = [0u16; 260];
	// SAFETY: a buffer of the size passed.
	let length = unsafe { sys::GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
	if length == 0 || length >= buffer.len() {
		expand("%SystemRoot%\\system32")
	} else {
		from_utf16(&buffer[..length])
	}
}

/// The full path of this program.
pub fn module_path() -> String {
	let mut buffer = [0u16; 520];
	// SAFETY: a null module handle names this program; a buffer of the size passed.
	let length = unsafe { sys::GetModuleFileNameW(sys::NULL, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
	from_utf16(&buffer[..length.min(buffer.len())])
}

/// Whether a file or folder exists.
pub fn exists(path: &str) -> bool {
	let path = utf16z(path);
	// SAFETY: a NUL-terminated path.
	unsafe { sys::GetFileAttributesW(path.as_ptr()) != sys::INVALID_FILE_ATTRIBUTES }
}

/// A whole file as text, without a byte order mark; `None` when it cannot be read or is not UTF-8.
pub fn read_text(path: &str) -> Option<String> {
	let path = utf16z(path);
	// SAFETY: a NUL-terminated path, then reads into a buffer of the size the file reports.
	unsafe {
		let file = sys::CreateFileW(
			path.as_ptr(),
			sys::GENERIC_READ,
			sys::FILE_SHARE_READ,
			core::ptr::null(),
			sys::OPEN_EXISTING,
			0,
			sys::NULL,
		);
		if file == sys::INVALID_HANDLE_VALUE {
			return None;
		}
		let size = sys::GetFileSize(file, core::ptr::null_mut()) as usize;
		let mut bytes = vec![0u8; if size > 1 << 20 { 0 } else { size }];
		let mut read = 0u32;
		let ok = !bytes.is_empty()
			&& sys::ReadFile(file, bytes.as_mut_ptr(), bytes.len() as u32, &mut read, core::ptr::null_mut()) != 0;
		sys::CloseHandle(file);
		if !ok || read as usize != bytes.len() {
			return None;
		}
		let text = String::from_utf8(bytes).ok()?;
		Some(match text.strip_prefix('\u{feff}') {
			Some(rest) => String::from(rest),
			None => text,
		})
	}
}

/// A message box with an error or information icon.
pub fn message(window: sys::Handle, text: &str, caption: &str, kind: u32) {
	let text = utf16z(text);
	let caption = utf16z(caption);
	// SAFETY: NUL-terminated strings.
	unsafe { sys::MessageBoxW(window, text.as_ptr(), caption.as_ptr(), kind) };
}

/// The full paths of the files in a folder that match a pattern such as `pages*.toml`, sorted by name. Empty when the folder is not there.
pub fn list_files(folder: &str, pattern: &str) -> Vec<String> {
	let search = utf16z(&alloc::format!("{folder}\\{pattern}"));
	let mut data: sys::FindData = sys::FindData {
		attributes: 0,
		times: [0; 6],
		size_high: 0,
		size_low: 0,
		reserved: [0; 2],
		name: [0; 260],
		alternate: [0; 14],
	};
	let mut names = Vec::new();
	// SAFETY: a NUL-terminated pattern and a find-data record of the right layout; the search is closed at the end.
	unsafe {
		let find = sys::FindFirstFileW(search.as_ptr(), &mut data);
		if find == sys::INVALID_HANDLE_VALUE {
			return names;
		}
		loop {
			let length = data.name.iter().position(|&unit| unit == 0).unwrap_or(data.name.len());
			if data.attributes & 0x10 == 0 {
				names.push(alloc::format!("{folder}\\{}", from_utf16(&data.name[..length])));
			}
			if sys::FindNextFileW(find, &mut data) == 0 {
				break;
			}
		}
		sys::FindClose(find);
	}
	names.sort();
	names
}
