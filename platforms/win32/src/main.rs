// AGPORCH.EXE, first light: reads the embedded tour with `porchlight-model`, shows a fixed-size window with the first page's words, and
// with `/selftest` closes itself after a moment and exits 0, so a test can run it under Wine or on ReactOS.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Not the tour yet: the paged window, the actions, the images and the autostart are the next packages. This proves the whole path
//! the finished program takes: the TOML subset parser and the page model run with no C library, the window class and window are made
//! through the Unicode Win32 calls, text is drawn, and the process exits with a code a script can read.
//!
//! Exit codes: 0 fine, 3 the embedded pages did not read, 4 no window.

#![no_std]
#![no_main]

extern crate alloc;

mod rt;
#[cfg(target_arch = "x86")]
mod rt_x86;
mod sys;

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_void;

use porchlight_model::Pages;

/// The tour that ships in the program (WLC-7); a remix's own file in `%SystemRoot%\Afterglow\Porchlight\` will win over it.
static EMBEDDED: &str = include_str!("../../../pages/afterglow/pages.en-CA.toml");

const EXIT_PAGES: u32 = 3;
const EXIT_WINDOW: u32 = 4;
/// The client area of the window at 96 DPI.
const CLIENT_WIDTH: i32 = 640;
const CLIENT_HEIGHT: i32 = 440;
/// How long `/selftest` keeps the window open, in milliseconds.
const SELFTEST_MS: u32 = 400;
const TIMER_ID: usize = 1;

// The program has no writable data section (`/MERGE:.data=.rdata` makes every static read-only), so the text the window paints is
// handed to it through `CreateWindowExW` and kept in the window's user data.

fn utf16(text: &str) -> Vec<u16> {
	text.encode_utf16().collect()
}

fn utf16z(text: &str) -> Vec<u16> {
	let mut units = utf16(text);
	units.push(0);
	units
}

/// Whether the command line has the switch, compared without regard to case.
fn has_switch(name: &str) -> bool {
	// SAFETY: the process always has a NUL-terminated command line.
	let line = unsafe {
		let start = sys::GetCommandLineW();
		let mut length = 0;
		while *start.add(length) != 0 {
			length += 1;
		}
		core::slice::from_raw_parts(start, length)
	};
	let wanted: Vec<u16> = name.encode_utf16().collect();
	line.windows(wanted.len())
		.any(|window| window.iter().zip(&wanted).all(|(&a, &b)| lower(a) == lower(b)))
}

fn lower(unit: u16) -> u16 {
	if (b'A' as u16..=b'Z' as u16).contains(&unit) {
		unit + 32
	} else {
		unit
	}
}

unsafe extern "system" fn window_procedure(window: sys::Handle, message: u32, wparam: usize, lparam: isize) -> isize {
	match message {
		sys::WM_CREATE => {
			// SAFETY: for WM_CREATE, lparam points to a CREATESTRUCTW, whose first field is the pointer `CreateWindowExW` was given.
			unsafe {
				let create = &*(lparam as *const sys::CreateStruct);
				sys::SetWindowLongW(window, sys::GWL_USERDATA, create.create_params as isize);
			}
			0
		}
		sys::WM_PAINT => {
			// SAFETY: a paint cycle on our own window with structures of the right layout; the text vector outlives the window.
			unsafe {
				let mut paint: sys::PaintStruct = core::mem::zeroed();
				let dc = sys::BeginPaint(window, &mut paint);
				let mut client = sys::Rect {
					left: 0,
					top: 0,
					right: 0,
					bottom: 0,
				};
				sys::GetClientRect(window, &mut client);
				sys::FillRect(dc, &client, (sys::COLOR_BTNFACE + 1) as sys::Handle);
				client.left += 16;
				client.top += 16;
				client.right -= 16;
				let text = sys::GetWindowLongW(window, sys::GWL_USERDATA) as *const Vec<u16>;
				if !text.is_null() {
					let text = &*text;
					sys::DrawTextW(
						dc,
						text.as_ptr(),
						text.len() as i32,
						&mut client,
						sys::DT_WORDBREAK | sys::DT_NOPREFIX | sys::DT_LEFT,
					);
				}
				sys::EndPaint(window, &paint);
			}
			0
		}
		sys::WM_TIMER | sys::WM_DESTROY => {
			// SAFETY: asks the message loop to end.
			unsafe { sys::PostQuitMessage(0) };
			0
		}
		sys::WM_KEYDOWN if wparam == sys::VK_ESCAPE => {
			// SAFETY: asks the message loop to end.
			unsafe { sys::PostQuitMessage(0) };
			0
		}
		// SAFETY: the default handling of a message this window does not take.
		_ => unsafe { sys::DefWindowProcW(window, message, wparam, lparam) },
	}
}

fn run() -> u32 {
	let pages = match Pages::parse(EMBEDDED) {
		Ok(pages) => pages,
		Err(_) => return EXIT_PAGES,
	};
	let first = &pages.pages[0];
	let mut text = String::new();
	text.push_str(&first.title);
	text.push_str("\r\n\r\n");
	text.push_str(first.body.trim_end());
	let text = utf16(&text);
	let title = utf16z(&pages.welcome.title);
	let class_name = utf16z("LiminalHQ.AfterglowPorchlight");

	// SAFETY: plain Win32 calls with NUL-terminated strings and structures of the right layout.
	unsafe {
		let instance = sys::GetModuleHandleW(core::ptr::null());
		let class = sys::WindowClass {
			size: core::mem::size_of::<sys::WindowClass>() as u32,
			style: 0,
			procedure: window_procedure,
			class_extra: 0,
			window_extra: 0,
			instance,
			icon: sys::NULL,
			cursor: sys::LoadCursorW(sys::NULL, sys::IDC_ARROW as *const u16),
			background: (sys::COLOR_BTNFACE + 1) as sys::Handle,
			menu: core::ptr::null(),
			class_name: class_name.as_ptr(),
			small_icon: sys::NULL,
		};
		if sys::RegisterClassExW(&class) == 0 {
			return EXIT_WINDOW;
		}
		let style = sys::WS_OVERLAPPED | sys::WS_CAPTION | sys::WS_SYSMENU | sys::WS_MINIMIZEBOX;
		let mut frame = sys::Rect {
			left: 0,
			top: 0,
			right: CLIENT_WIDTH,
			bottom: CLIENT_HEIGHT,
		};
		sys::AdjustWindowRectEx(&mut frame, style, 0, 0);
		let window = sys::CreateWindowExW(
			0,
			class_name.as_ptr(),
			title.as_ptr(),
			style,
			sys::CW_USEDEFAULT,
			sys::CW_USEDEFAULT,
			frame.right - frame.left,
			frame.bottom - frame.top,
			sys::NULL,
			sys::NULL,
			instance,
			&text as *const Vec<u16> as *const c_void,
		);
		if window.is_null() {
			return EXIT_WINDOW;
		}
		sys::ShowWindow(window, sys::SW_SHOW);
		sys::UpdateWindow(window);
		if has_switch("/selftest") {
			sys::SetTimer(window, TIMER_ID, SELFTEST_MS, core::ptr::null());
		}
		let mut message: sys::Message = core::mem::zeroed();
		while sys::GetMessageW(&mut message, sys::NULL, 0, 0) > 0 {
			sys::TranslateMessage(&message);
			sys::DispatchMessageW(&message);
		}
	}
	0
}

#[unsafe(no_mangle)]
pub extern "C" fn start() -> ! {
	let code = run();
	// SAFETY: ends the process.
	unsafe { sys::ExitProcess(code) }
}
