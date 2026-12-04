// AGPORCH.EXE, the Afterglow welcome tour: reads its pages, decides whether to start, and runs the paged window.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The program: the pages are the embedded tour, or files in `%ProgramFiles%\Afterglow\Porchlight\` that a remix put there (WLC-7). With
//! `/startup` it first leaves quietly when the machine switch, the live disc or safe mode says not to start (WLC-8). The window is in
//! [`ui`], what a button runs is in [`actions`], and the registry is in [`startup`].
//!
//! `/countpages` exits with the number of pages that were read, for tests of a remix's file.
//!
//! Exit codes: 0 fine, 3 the embedded pages did not read, 4 no window, 10 an automatic start was skipped (only with `/selftest`).

#![no_std]
#![no_main]

extern crate alloc;

mod actions;
mod apply;
mod rt;
#[cfg(target_arch = "x86")]
mod rt_x86;
mod startup;
mod sys;
mod ui;
mod util;

use alloc::string::String;

use alloc::vec::Vec;

use porchlight_model::Pages;
use porchlight_model::language;
use porchlight_model::window::{Switches, clamp_page, skip_startup};

/// The tours that ship in the program, one per language (WLC-7, WLC-30).
static EMBEDDED: [&str; 2] = [
	include_str!("../../../pages/afterglow/pages.en.toml"),
	include_str!("../../../pages/afterglow/pages.fr.toml"),
];

const EXIT_PAGES: u32 = 3;
const EXIT_WINDOW: u32 = 4;
const EXIT_SKIPPED: u32 = 10;

fn switches() -> Switches {
	// SAFETY: the process always has a NUL-terminated command line.
	let line = unsafe {
		let start = sys::GetCommandLineW();
		let mut length = 0;
		while *start.add(length) != 0 {
			length += 1;
		}
		core::slice::from_raw_parts(start, length)
	};
	Switches::parse(line)
}

/// The tour in every language there is: the pages files in `%ProgramFiles%\Afterglow\Porchlight\` (WLC-43) when any of them reads (a remix owns its
/// words, so its files replace the embedded ones, not add to them), else the embedded tours. Also the folder, when it was used.
fn load_pages() -> Option<(Vec<Pages>, Option<String>)> {
	let folder = startup::program_folder().unwrap_or_default();
	let remix: Vec<Pages> = util::list_files(&folder, "pages*.toml")
		.iter()
		.filter_map(|path| util::read_text(path))
		.filter_map(|text| Pages::parse(&text).ok())
		.collect();
	if !remix.is_empty() {
		return Some((remix, Some(folder)));
	}
	let embedded: Vec<Pages> = EMBEDDED.iter().filter_map(|text| Pages::parse(text).ok()).collect();
	if embedded.is_empty() { None } else { Some((embedded, None)) }
}

/// Brings the first window forward and returns true when another copy is running (WLC-9).
fn another_copy_is_running() -> bool {
	let name = util::utf16z(ui::CLASS_NAME);
	// SAFETY: a NUL-terminated name; the mutex handle is kept until the process ends, which is what holds the name.
	unsafe {
		sys::CreateMutexW(core::ptr::null(), 0, name.as_ptr());
		if sys::GetLastError() != sys::ERROR_ALREADY_EXISTS {
			return false;
		}
		let window = sys::FindWindowW(name.as_ptr(), core::ptr::null());
		if !window.is_null() {
			sys::SetForegroundWindow(window);
		}
		true
	}
}

fn run() -> u32 {
	let switches = switches();
	if switches.startup && skip_startup(startup::machine_autostart_off(), startup::live_disc(), startup::safe_mode()) {
		// With /selftest the skip says so in its exit code, so a test can tell it from a start that ran.
		return if switches.selftest { EXIT_SKIPPED } else { 0 };
	}
	if another_copy_is_running() {
		return 0;
	}
	let Some((sets, folder)) = load_pages() else {
		return EXIT_PAGES;
	};
	let tags: Vec<Option<alloc::string::String>> = sets.iter().map(|set| set.welcome.language.clone()).collect();
	// SAFETY: a plain query of the user's interface language.
	let langid = unsafe { sys::GetUserDefaultUILanguage() };
	let lang = language::choose(&tags, startup::language().as_deref(), langid);
	if switches.count_languages {
		return sets.len() as u32;
	}
	if switches.count_pages {
		return sets[lang].pages.len() as u32;
	}
	let first = if switches.startup || switches.selftest || switches.autoplay_ms.is_some() {
		0
	} else {
		startup::last_page().map_or(0, |saved| clamp_page(saved, sets[lang].pages.len()))
	};
	let window = ui::create(ui::new_app(sets, lang, folder, switches, first));
	if window.is_null() {
		return EXIT_WINDOW;
	}
	ui::run_loop(window);
	0
}

#[unsafe(no_mangle)]
pub extern "C" fn start() -> ! {
	let code = run();
	// SAFETY: ends the process.
	unsafe { sys::ExitProcess(code) }
}
