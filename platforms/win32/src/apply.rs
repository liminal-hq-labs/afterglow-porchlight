// Applying a choice that is the system's, not Porchlight's: a pointer scheme. (A colour scheme is a command in the pages file.)
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::string::String;

use crate::startup;
use crate::sys;

/// The pointer slots of a scheme string, in its order: the values under `HKCU\Control Panel\Cursors` that the Mouse applet writes.
const SLOTS: [&str; 15] = [
	"Arrow",
	"Help",
	"AppStarting",
	"Wait",
	"Crosshair",
	"IBeam",
	"NWPen",
	"No",
	"SizeNS",
	"SizeWE",
	"SizeNWSE",
	"SizeNESW",
	"SizeAll",
	"UpArrow",
	"Hand",
];

/// Switches the pointers to the first of `names` that the system lists as a scheme: it reads the scheme's slot paths from
/// `HKLM\...\Control Panel\Cursors\Schemes` (so no file name is written here), writes them under `HKCU\Control Panel\Cursors` with the
/// scheme's name and the "system scheme" source, and tells the system to reload its cursors. A slot the scheme leaves empty uses the
/// built-in pointer. Returns false when no name is a scheme or a value cannot be written.
pub fn cursor_scheme(names: &[&str]) -> bool {
	let Some((name, list)) = names
		.iter()
		.find_map(|name| startup::system_cursor_scheme(name).map(|list| (*name, list)))
	else {
		return false;
	};
	let list = list.trim().trim_matches('"');
	let mut ok = true;
	let mut paths = list.split(',');
	for slot in SLOTS {
		ok &= startup::set_user_cursor(slot, paths.next().unwrap_or("").trim(), true);
	}
	ok &= startup::set_user_cursor("", name, false);
	ok &= startup::set_user_cursor_source(2);
	// SAFETY: asks the system to reload the cursors from the values just written.
	unsafe {
		sys::SystemParametersInfoW(
			sys::SPI_SETCURSORS,
			0,
			core::ptr::null_mut(),
			sys::SPIF_SENDCHANGE | sys::SPIF_UPDATEINIFILE,
		)
	};
	ok
}

/// What is chosen now, from a chooser's `current` spec.
pub fn current(spec: &str) -> Option<String> {
	startup::registry_spec(spec)
}
