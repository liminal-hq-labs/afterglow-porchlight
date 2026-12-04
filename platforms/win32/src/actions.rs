// What a button does: decide whether an action is shown, and start the program it names.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::format;
use alloc::string::String;
use alloc::vec;

use porchlight_model::lint::run_allowed;
use porchlight_model::pages::{Action, When};
use porchlight_model::window::{command_line, program_path};

use crate::startup;
use crate::sys;
use crate::util::{exists, expand, message, system_directory, utf16z};

/// Whether an action's `when` lets it show.
pub fn shown(action: &Action) -> bool {
	match &action.when {
		None => true,
		Some(When::Exists(path)) => exists(&expand(path)),
		Some(When::NotExists(path)) => !exists(&expand(path)),
		Some(When::Live) => startup::live_disc(),
		Some(When::Installed) => !startup::live_disc(),
	}
}

/// Starts an action's program. On any failure, a message box says which button and why, and nothing else happens.
pub fn run(window: sys::Handle, action: &Action, pages_folder: Option<&str>, allow_external: bool, caption: &str) {
	let run = expand(&action.run);
	let mut roots = vec![expand("%SystemRoot%")];
	if let Some(folder) = pages_folder {
		roots.push(String::from(folder));
	}
	if !run_allowed(&run, &roots, allow_external) {
		message(
			window,
			&format!(
				"\u{201c}{}\u{201d} is set up to run \u{201c}{run}\u{201d}, which is outside the system folder and the tour's own folder, so it was not started.",
				action.label
			),
			caption,
			sys::MB_OK | sys::MB_ICONERROR,
		);
		return;
	}
	let program = program_path(&run, &system_directory());
	let line = command_line(&program, &expand(&action.args));
	let mut line = utf16z(&line);
	let startup = sys::StartupInfo {
		size: core::mem::size_of::<sys::StartupInfo>() as u32,
		reserved: core::ptr::null_mut(),
		desktop: core::ptr::null_mut(),
		title: core::ptr::null_mut(),
		x: 0,
		y: 0,
		x_size: 0,
		y_size: 0,
		x_chars: 0,
		y_chars: 0,
		fill: 0,
		flags: 0,
		show: 0,
		reserved2: 0,
		reserved2_pointer: core::ptr::null_mut(),
		input: sys::NULL,
		output: sys::NULL,
		error: sys::NULL,
	};
	let mut info = sys::ProcessInformation {
		process: sys::NULL,
		thread: sys::NULL,
		process_id: 0,
		thread_id: 0,
	};
	// SAFETY: a writable, NUL-terminated command line and structures of the right layout; the handles are closed at once.
	let (started, error) = unsafe {
		let ok = sys::CreateProcessW(
			core::ptr::null(),
			line.as_mut_ptr(),
			core::ptr::null(),
			core::ptr::null(),
			0,
			0,
			core::ptr::null(),
			core::ptr::null(),
			&startup,
			&mut info,
		) != 0;
		let error = if ok { 0 } else { sys::GetLastError() };
		if ok {
			sys::CloseHandle(info.process);
			sys::CloseHandle(info.thread);
		}
		(ok, error)
	};
	if !started {
		message(
			window,
			&format!(
				"\u{201c}{}\u{201d} could not be opened.\n\n{program}\nWindows error {error}.",
				action.label
			),
			caption,
			sys::MB_OK | sys::MB_ICONERROR,
		);
	}
}
