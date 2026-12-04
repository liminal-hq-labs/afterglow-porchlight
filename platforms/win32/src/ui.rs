// The paged window: the band, the title, the body, the action buttons and the bar, and the keys that move through the pages.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_void;

use porchlight_model::Pages;
use porchlight_model::window::{self, Box2, PlayStep, Switches, parse_play};

use crate::sys::{self, Handle};
use crate::util::{message, utf16, utf16z};
use crate::{actions, startup};

/// The id of the icon group in the program's resources (`build.rs` writes it from `res/agporch.ico`).
const ICON_GROUP: usize = 1;
pub const CLASS_NAME: &str = "LiminalHQ.AfterglowPorchlight";

const ID_BACK: usize = 101;
const ID_NEXT: usize = 102;
const ID_CLOSE: usize = 103;
const ID_CHECK: usize = 104;
const ID_LANG: usize = 105;
const ID_LANG_LABEL: usize = 106;
/// Posted to the window when a language is picked, so the list is not destroyed from inside its own notification.
const WM_LANGUAGE: u32 = sys::WM_APP + 1;
const ID_ACTION: usize = 200;
const TIMER_SELFTEST: usize = 1;
const TIMER_AUTOPLAY: usize = 2;
const TIMER_PLAY: usize = 3;
const PLAY_MS: u32 = 700;
pub const SELFTEST_MS: u32 = 400;

// Colours of the page dots, as 0xRRGGBB.
const GOLD: u32 = 0xffaa40;
const CREAM: u32 = 0xfff3de;
const DIM: u32 = 0x523d6c;

/// Everything the window needs. It lives on the heap and the window keeps a pointer to it, because the program has no writable statics.
pub struct App {
	/// The tour in the language on show, and every language there is (the language list shows when there is more than one).
	pub pages: Pages,
	sets: Vec<Pages>,
	lang: usize,
	/// The folder the pages file came from, when it is not the embedded one.
	pub folder: Option<String>,
	pub switches: Switches,
	index: usize,
	dpi: i32,
	body_font: Handle,
	title_font: Handle,
	/// The child windows of the current page, in Tab order: the actions, the checkbox and the three buttons.
	children: Vec<Handle>,
	/// Each visible action's index into the page's actions, in the order of its button.
	shown: Vec<usize>,
	/// The steps of a `/play` script and how many have run.
	play: Vec<PlayStep>,
	played: usize,
	/// Where the language list, its button and its note sit on the page on show, when it has them, and how many children come before the actions.
	picker: Option<window::PickerBoxes>,
	lead: usize,
	/// The art of the left band at this DPI, as 0x00RRGGBB.
	band: Vec<u32>,
	/// True while a `/play` script has steps left: Esc and the window's own close are then ignored, so a key meant for a settings window
	/// that has not opened yet cannot close the tour under test.
	playing: bool,
}

/// An RGB colour as the 0x00BBGGRR the GDI wants.
fn colour(rgb: u32) -> u32 {
	((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

/// Whether the system is in a high contrast scheme right now.
fn high_contrast() -> bool {
	let mut data = sys::HighContrast {
		size: core::mem::size_of::<sys::HighContrast>() as u32,
		flags: 0,
		scheme: core::ptr::null_mut(),
	};
	// SAFETY: a structure of the right size for the call to fill.
	let ok = unsafe { sys::SystemParametersInfoW(sys::SPI_GETHIGHCONTRAST, data.size, (&raw mut data).cast(), 0) };
	ok != 0 && window::is_high_contrast(data.flags)
}

/// A system colour as a `COLORREF`.
fn system(index: usize) -> u32 {
	// SAFETY: a plain colour query.
	unsafe { sys::GetSysColor(index as i32) }
}

fn px(app: &App, value: i32) -> i32 {
	window::scale(value, app.dpi)
}

fn app_of(window: Handle) -> *mut App {
	// SAFETY: the user data is the pointer stored at WM_CREATE, or null before and after.
	unsafe { sys::GetWindowLongW(window, sys::GWL_USERDATA) as *mut App }
}

/// The screen's vertical DPI, 96 when it cannot be read.
fn screen_dpi() -> i32 {
	// SAFETY: the screen's device context, released at once.
	unsafe {
		let dc = sys::GetDC(sys::NULL);
		if dc.is_null() {
			return 96;
		}
		let dpi = sys::GetDeviceCaps(dc, sys::LOGPIXELSY);
		sys::ReleaseDC(sys::NULL, dc);
		if dpi < 72 { 96 } else { dpi }
	}
}

fn font(points: i32, weight: i32, face: &str, dpi: i32) -> Handle {
	let face = utf16z(face);
	// SAFETY: a NUL-terminated face name.
	unsafe {
		sys::CreateFontW(
			window::font_height(points, dpi),
			0,
			0,
			0,
			weight,
			0,
			0,
			0,
			sys::DEFAULT_CHARSET,
			0,
			0,
			0,
			0,
			face.as_ptr(),
		)
	}
}

/// Makes the window class and the window, shows it and returns it, or null when either fails.
pub fn create(app: Box<App>) -> Handle {
	let class_name = utf16z(CLASS_NAME);
	let dpi = screen_dpi();
	let mut app = app;
	app.dpi = dpi;
	app.body_font = font(8, sys::FW_NORMAL, "Tahoma", dpi);
	app.title_font = font(14, sys::FW_BOLD, "Trebuchet MS", dpi);
	app.band = porchlight_model::art::band(
		window::scale(window::BAND_WIDTH, dpi) as usize,
		window::scale(window::CLIENT_HEIGHT, dpi) as usize,
	);
	let title = utf16z(&window::window_title(&app.pages, app.index));
	let state = Box::into_raw(app);
	// SAFETY: plain Win32 calls with NUL-terminated strings and structures of the right layout; `state` stays valid until WM_DESTROY.
	unsafe {
		let instance = sys::GetModuleHandleW(core::ptr::null());
		let class = sys::WindowClass {
			size: core::mem::size_of::<sys::WindowClass>() as u32,
			style: 0,
			procedure,
			class_extra: 0,
			window_extra: 0,
			instance,
			icon: sys::LoadImageW(
				instance,
				ICON_GROUP as *const u16,
				sys::IMAGE_ICON,
				sys::GetSystemMetrics(sys::SM_CXICON),
				sys::GetSystemMetrics(sys::SM_CYICON),
				0,
			),
			cursor: sys::LoadCursorW(sys::NULL, sys::IDC_ARROW as *const u16),
			background: (sys::COLOR_BTNFACE + 1) as Handle,
			menu: core::ptr::null(),
			class_name: class_name.as_ptr(),
			small_icon: sys::LoadImageW(
				instance,
				ICON_GROUP as *const u16,
				sys::IMAGE_ICON,
				sys::GetSystemMetrics(sys::SM_CXSMICON),
				sys::GetSystemMetrics(sys::SM_CYSMICON),
				0,
			),
		};
		if sys::RegisterClassExW(&class) == 0 {
			drop(Box::from_raw(state));
			return sys::NULL;
		}
		let style = sys::WS_OVERLAPPED | sys::WS_CAPTION | sys::WS_SYSMENU | sys::WS_MINIMIZEBOX | sys::WS_CLIPCHILDREN;
		let mut frame = sys::Rect {
			left: 0,
			top: 0,
			right: window::scale(window::CLIENT_WIDTH, dpi),
			bottom: window::scale(window::CLIENT_HEIGHT, dpi),
		};
		sys::AdjustWindowRectEx(&mut frame, style, 0, sys::WS_EX_CONTROLPARENT);
		let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
		let x = ((sys::GetSystemMetrics(sys::SM_CXSCREEN) - width) / 2).max(0);
		let y = ((sys::GetSystemMetrics(sys::SM_CYSCREEN) - height) / 2).max(0);
		let handle = sys::CreateWindowExW(
			sys::WS_EX_CONTROLPARENT,
			class_name.as_ptr(),
			title.as_ptr(),
			style,
			x,
			y,
			width,
			height,
			sys::NULL,
			sys::NULL,
			instance,
			state as *const c_void,
		);
		if handle.is_null() {
			// WM_DESTROY never ran for a window that was never made, so the state is still ours.
			drop(Box::from_raw(state));
			return sys::NULL;
		}
		sys::ShowWindow(handle, sys::SW_SHOW);
		sys::UpdateWindow(handle);
		handle
	}
}

/// A new `App` for `create`.
pub fn new_app(sets: Vec<Pages>, lang: usize, folder: Option<String>, switches: Switches, first_page: usize) -> Box<App> {
	Box::new(App {
		pages: sets[lang].clone(),
		sets,
		lang,
		folder,
		switches,
		index: first_page,
		dpi: 96,
		body_font: sys::NULL,
		title_font: sys::NULL,
		children: Vec::new(),
		shown: Vec::new(),
		play: Vec::new(),
		played: 0,
		band: Vec::new(),
		picker: None,
		lead: 0,
		playing: false,
	})
}

fn child(app: &mut App, window: Handle, class: &str, text: &str, style: u32, rect: Box2, id: usize) -> Handle {
	let class = utf16z(class);
	let text = utf16z(text);
	let (x, y, w, h) = (px(app, rect.x), px(app, rect.y), px(app, rect.width), px(app, rect.height));
	// SAFETY: NUL-terminated strings; the parent is this window.
	unsafe {
		let handle = sys::CreateWindowExW(
			0,
			class.as_ptr(),
			text.as_ptr(),
			sys::WS_CHILD | sys::WS_VISIBLE | style,
			x,
			y,
			w,
			h,
			window,
			id as Handle,
			sys::GetModuleHandleW(core::ptr::null()),
			core::ptr::null(),
		);
		sys::SendMessageW(handle, sys::WM_SETFONT, app.body_font as usize, 1);
		handle
	}
}

/// The height the body takes at the page's width, in pixels at the current DPI.
fn body_bottom(app: &App, window: Handle, text: &[u16]) -> i32 {
	// SAFETY: the window's own device context, released at once.
	unsafe {
		let dc = sys::GetDC(window);
		let old = sys::SelectObject(dc, app.body_font);
		let mut rect = body_rect(app);
		sys::DrawTextW(
			dc,
			text.as_ptr(),
			text.len() as i32,
			&mut rect,
			sys::DT_WORDBREAK | sys::DT_NOPREFIX | sys::DT_CALCRECT,
		);
		sys::SelectObject(dc, old);
		sys::ReleaseDC(window, dc);
		rect.bottom
	}
}

fn body_rect(app: &App) -> sys::Rect {
	sys::Rect {
		left: px(app, window::BAND_WIDTH + window::MARGIN),
		top: px(app, window::BODY_TOP),
		right: px(app, window::CLIENT_WIDTH - window::MARGIN),
		bottom: px(app, window::CLIENT_HEIGHT - window::BAR_HEIGHT),
	}
}

/// Shows a page: its title, and a fresh set of children in Tab order.
fn show_page(app: &mut App, window: Handle, index: usize) {
	app.index = index;
	let page = &app.pages.pages[index];
	let body = utf16(&window::body_text(&page.body));
	let bottom = body_bottom(app, window, &body);
	// SAFETY: destroys only windows this program made.
	unsafe {
		for handle in app.children.drain(..) {
			sys::DestroyWindow(handle);
		}
		let title = utf16z(&window::window_title(&app.pages, index));
		sys::SetWindowTextW(window, title.as_ptr());
	}
	let page = &app.pages.pages[index];
	let visible: Vec<usize> = (0..page.actions.len())
		.filter(|&i| actions::shown(&page.actions[i]))
		.collect();
	let body_bottom_96 = (bottom * 96 + app.dpi / 2) / app.dpi;
	let picker = page.language_picker && app.sets.len() > 1;
	let mut grid = Vec::new();
	app.picker = None;
	app.lead = 0;
	if picker {
		let boxes = window::picker_boxes(body_bottom_96);
		app.picker = Some(boxes);
		if !visible.is_empty() {
			grid.push(boxes.button);
		}
		grid.extend(window::action_grid(
			visible.len().saturating_sub(1),
			boxes.below - window::MARGIN,
		));
	} else {
		grid = window::action_grid(visible.len(), body_bottom_96);
	}
	let labels: Vec<String> = visible.iter().map(|&i| page.actions[i].label.clone()).collect();
	let total = app.pages.pages.len();
	if let Some(boxes) = app.picker {
		let label = String::from(app.pages.welcome.language_label_text());
		let label_window = child(app, window, "STATIC", &label, 0, boxes.label, ID_LANG_LABEL);
		let list = child(
			app,
			window,
			"COMBOBOX",
			"",
			sys::WS_TABSTOP | sys::WS_GROUP | sys::WS_VSCROLL | sys::CBS_DROPDOWNLIST,
			boxes.list,
			ID_LANG,
		);
		let names: Vec<String> = app
			.sets
			.iter()
			.map(|set| set.welcome.language_name.clone().unwrap_or_else(|| String::from("?")))
			.collect();
		for name in &names {
			let name = utf16z(name);
			// SAFETY: a NUL-terminated string for the list to copy.
			unsafe { sys::SendMessageW(list, sys::CB_ADDSTRING, 0, name.as_ptr() as isize) };
		}
		// SAFETY: the list was just made.
		unsafe { sys::SendMessageW(list, sys::CB_SETCURSEL, app.lang, 0) };
		app.children.extend([label_window, list]);
		app.lead = 2;
	}
	for (slot, label) in labels.iter().enumerate() {
		let first = if slot == 0 && app.lead == 0 {
			sys::WS_TABSTOP | sys::WS_GROUP
		} else {
			sys::WS_TABSTOP
		};
		let handle = child(
			app,
			window,
			"BUTTON",
			label,
			first | sys::BS_PUSHBUTTON,
			grid[slot],
			ID_ACTION + slot,
		);
		app.children.push(handle);
	}
	let (startup_text, back_text, next_text, close_text) = (
		String::from(app.pages.welcome.startup_text()),
		String::from(app.pages.welcome.back_text()),
		String::from(app.pages.welcome.next_text()),
		String::from(app.pages.welcome.close_text()),
	);
	let [back, next, close] = window::bar_buttons();
	let check = child(
		app,
		window,
		"BUTTON",
		&startup_text,
		sys::WS_TABSTOP | sys::BS_AUTOCHECKBOX,
		window::checkbox(),
		ID_CHECK,
	);
	let back = child(
		app,
		window,
		"BUTTON",
		&back_text,
		sys::WS_TABSTOP | sys::BS_PUSHBUTTON,
		back,
		ID_BACK,
	);
	let next = child(
		app,
		window,
		"BUTTON",
		&next_text,
		sys::WS_TABSTOP | sys::BS_DEFPUSHBUTTON,
		next,
		ID_NEXT,
	);
	let close = child(
		app,
		window,
		"BUTTON",
		&close_text,
		sys::WS_TABSTOP | sys::BS_PUSHBUTTON,
		close,
		ID_CLOSE,
	);
	app.children.extend([check, back, next, close]);
	app.shown = visible;
	// SAFETY: the handles were just made.
	unsafe {
		sys::SendMessageW(
			check,
			sys::BM_SETCHECK,
			if startup::run_value_present() { sys::BST_CHECKED } else { 0 },
			0,
		);
		sys::EnableWindow(back, i32::from(index > 0));
		sys::EnableWindow(next, i32::from(index + 1 < total));
		sys::SetFocus(if index + 1 < total { next } else { close });
		sys::InvalidateRect(window, core::ptr::null(), 1);
	}
}

fn go(window: Handle, to: usize) {
	let app = app_of(window);
	if app.is_null() {
		return;
	}
	// SAFETY: the pointer is the live state of this window.
	let app = unsafe { &mut *app };
	let to = to.min(app.pages.pages.len() - 1);
	if to != app.index {
		show_page(app, window, to);
	}
}

fn close(window: Handle) {
	// SAFETY: destroys this window; WM_DESTROY ends the loop.
	unsafe { sys::DestroyWindow(window) };
}

fn paint(app: &App, window: Handle) {
	// SAFETY: a paint cycle on our own window with structures of the right layout; the fonts and the pages outlive it.
	unsafe {
		let mut paint: sys::PaintStruct = core::mem::zeroed();
		let dc = sys::BeginPaint(window, &mut paint);
		let band = px(app, window::BAND_WIDTH);
		let height = px(app, window::CLIENT_HEIGHT);
		let bar_top = px(app, window::CLIENT_HEIGHT - window::BAR_HEIGHT);
		// The band: the Dusk landscape, drawn in code once for the screen's DPI.
		let info = sys::BitmapInfoHeader {
			size: core::mem::size_of::<sys::BitmapInfoHeader>() as u32,
			width: band,
			height: -height,
			planes: 1,
			bit_count: 32,
			compression: sys::BI_RGB,
			size_image: 0,
			x_pels: 0,
			y_pels: 0,
			colours_used: 0,
			colours_important: 0,
		};
		let contrast = app.switches.contrast || high_contrast();
		if contrast {
			// High contrast: no art, the band is a window-coloured panel, so the scheme's own contrast holds.
			let panel = sys::Rect {
				left: 0,
				top: 0,
				right: band,
				bottom: height,
			};
			sys::FillRect(dc, &panel, sys::GetSysColorBrush(sys::COLOR_WINDOW as i32));
		} else if app.band.len() == (band * height) as usize {
			sys::StretchDIBits(
				dc,
				0,
				0,
				band,
				height,
				0,
				0,
				band,
				height,
				app.band.as_ptr().cast(),
				&info,
				sys::DIB_RGB_COLORS,
				sys::SRCCOPY,
			);
		}
		// The band's words and the page dots.
		sys::SetBkMode(dc, sys::TRANSPARENT);
		sys::SetTextColor(
			dc,
			if contrast {
				system(sys::COLOR_WINDOWTEXT)
			} else {
				colour(CREAM)
			},
		);
		let old_font = sys::SelectObject(dc, app.title_font);
		let name = utf16("Afterglow");
		let mut rect = sys::Rect {
			left: px(app, 16),
			top: px(app, 24),
			right: band - px(app, 8),
			bottom: px(app, 64),
		};
		sys::DrawTextW(
			dc,
			name.as_ptr(),
			name.len() as i32,
			&mut rect,
			sys::DT_SINGLELINE | sys::DT_NOPREFIX,
		);
		sys::SelectObject(dc, app.body_font);
		let step = utf16(&window::step_text(
			app.pages.welcome.step_template(),
			app.index,
			app.pages.pages.len(),
		));
		let mut rect = sys::Rect {
			left: px(app, 16),
			top: px(app, 64),
			right: band - px(app, 8),
			bottom: px(app, 84),
		};
		sys::DrawTextW(
			dc,
			step.as_ptr(),
			step.len() as i32,
			&mut rect,
			sys::DT_SINGLELINE | sys::DT_NOPREFIX,
		);
		let total = app.pages.pages.len() as i32;
		let size = px(app, 7);
		let gap = px(app, 5);
		let top = px(app, 92);
		for page in 0..total {
			let left = px(app, 16) + page * (size + gap);
			let rect = sys::Rect {
				left,
				top,
				right: left + size,
				bottom: top + size,
			};
			let lit = page as usize == app.index;
			let brush = sys::CreateSolidBrush(if contrast {
				system(if lit { sys::COLOR_HIGHLIGHT } else { sys::COLOR_GRAYTEXT })
			} else {
				colour(if lit { GOLD } else { DIM })
			});
			sys::FillRect(dc, &rect, brush);
			sys::DeleteObject(brush);
		}
		// The page's title and body, in the system's text colour.
		sys::SetTextColor(dc, system(sys::COLOR_BTNTEXT));
		sys::SelectObject(dc, app.title_font);
		let page = &app.pages.pages[app.index];
		let title = utf16(&page.title);
		let mut rect = sys::Rect {
			left: px(app, window::BAND_WIDTH + window::MARGIN),
			top: px(app, window::TITLE_TOP),
			right: px(app, window::CLIENT_WIDTH - window::MARGIN),
			bottom: px(app, window::TITLE_TOP + window::TITLE_HEIGHT),
		};
		sys::DrawTextW(
			dc,
			title.as_ptr(),
			title.len() as i32,
			&mut rect,
			sys::DT_SINGLELINE | sys::DT_VCENTER | sys::DT_NOPREFIX,
		);
		sys::SelectObject(dc, app.body_font);
		let body = utf16(&window::body_text(&page.body));
		let mut rect = body_rect(app);
		sys::DrawTextW(
			dc,
			body.as_ptr(),
			body.len() as i32,
			&mut rect,
			sys::DT_WORDBREAK | sys::DT_NOPREFIX,
		);
		// The note under the language list.
		if let Some(boxes) = app.picker {
			let note = utf16(app.pages.welcome.language_note_text());
			if !note.is_empty() {
				sys::SetTextColor(dc, if contrast { system(sys::COLOR_BTNTEXT) } else { 0x0060_6060 });
				let mut rect = sys::Rect {
					left: px(app, boxes.note.x),
					top: px(app, boxes.note.y),
					right: px(app, boxes.note.x + boxes.note.width),
					bottom: px(app, boxes.note.y + boxes.note.height),
				};
				sys::DrawTextW(
					dc,
					note.as_ptr(),
					note.len() as i32,
					&mut rect,
					sys::DT_WORDBREAK | sys::DT_NOPREFIX,
				);
				sys::SetTextColor(dc, system(sys::COLOR_BTNTEXT));
			}
		}
		// The bar's rule.
		let rule = sys::Rect {
			left: band,
			top: bar_top,
			right: px(app, window::CLIENT_WIDTH),
			bottom: bar_top + 1,
		};
		sys::FillRect(dc, &rule, sys::GetSysColorBrush(sys::COLOR_3DSHADOW as i32));
		let rule = sys::Rect {
			left: band,
			top: bar_top + 1,
			right: px(app, window::CLIENT_WIDTH),
			bottom: bar_top + 2,
		};
		sys::FillRect(dc, &rule, sys::GetSysColorBrush(sys::COLOR_3DHILIGHT as i32));
		sys::SelectObject(dc, old_font);
		sys::EndPaint(window, &paint);
	}
}

fn command(window: Handle, app: &mut App, id: usize) {
	match id {
		ID_BACK => go(window, window::previous_page(app.index)),
		ID_NEXT => go(window, window::next_page(app.index, app.pages.pages.len())),
		ID_CLOSE | 2 => close(window),
		ID_CHECK => {
			let Some(&check) = app.children.get(app.lead + app.shown.len()) else {
				return;
			};
			// SAFETY: the checkbox is a child of this window.
			let on = unsafe { sys::SendMessageW(check, sys::BM_GETCHECK, 0, 0) } as usize == sys::BST_CHECKED;
			if !startup::set_run_value(on) {
				// SAFETY: as above.
				unsafe { sys::SendMessageW(check, sys::BM_SETCHECK, if on { 0 } else { sys::BST_CHECKED }, 0) };
				message(
					window,
					"The startup setting could not be saved.",
					&window_caption(app),
					sys::MB_OK | sys::MB_ICONERROR,
				);
			}
		}
		_ if id >= ID_ACTION && id - ID_ACTION < app.shown.len() => {
			let action = app.pages.pages[app.index].actions[app.shown[id - ID_ACTION]].clone();
			actions::run(
				window,
				&action,
				app.folder.as_deref(),
				app.pages.welcome.allow_external_run,
				&window_caption(app),
			);
		}
		_ => {}
	}
}

fn window_caption(app: &App) -> String {
	app.pages.welcome.title.clone()
}

unsafe extern "system" fn procedure(window: Handle, message_id: u32, wparam: usize, lparam: isize) -> isize {
	match message_id {
		sys::WM_CREATE => {
			// SAFETY: for WM_CREATE, lparam points to a CREATESTRUCTW, whose first field is the pointer `CreateWindowExW` was given.
			unsafe {
				let create = &*(lparam as *const sys::CreateStruct);
				sys::SetWindowLongW(window, sys::GWL_USERDATA, create.create_params as isize);
				let app = &mut *(create.create_params as *mut App);
				let first = app.index;
				app.index = usize::MAX;
				show_page(app, window, first);
				if app.switches.selftest {
					sys::SetTimer(window, TIMER_SELFTEST, SELFTEST_MS, core::ptr::null());
				}
				if let Some(ms) = app.switches.autoplay_ms {
					sys::SetTimer(window, TIMER_AUTOPLAY, ms, core::ptr::null());
				}
				if let Some(script) = app.switches.play.as_deref() {
					app.play = parse_play(script).unwrap_or_default();
					app.playing = !app.play.is_empty();
					sys::SetTimer(window, TIMER_PLAY, app.switches.play_ms.unwrap_or(PLAY_MS), core::ptr::null());
				}
			}
			0
		}
		sys::WM_CLOSE
			if {
				let app = app_of(window);
				// SAFETY: the live state of this window, when there is one.
				!app.is_null() && unsafe { (*app).playing }
			} =>
		{
			0
		}
		WM_LANGUAGE => {
			let app = app_of(window);
			if !app.is_null() {
				// SAFETY: the live state of this window.
				let app = unsafe { &mut *app };
				if wparam < app.sets.len() && wparam != app.lang {
					app.lang = wparam;
					app.pages = app.sets[wparam].clone();
					if let Some(tag) = app.pages.welcome.language.as_deref() {
						startup::save_language(tag);
					}
					let page = app.index.min(app.pages.pages.len() - 1);
					show_page(app, window, page);
				}
			}
			0
		}
		sys::WM_SYSCOLORCHANGE | sys::WM_SETTINGCHANGE => {
			// SAFETY: asks for a repaint of our own window, so a scheme change shows at once.
			unsafe { sys::InvalidateRect(window, core::ptr::null(), 1) };
			0
		}
		sys::WM_PAINT => {
			let app = app_of(window);
			if !app.is_null() {
				// SAFETY: the live state of this window.
				paint(unsafe { &*app }, window);
			}
			0
		}
		sys::WM_COMMAND => {
			let app = app_of(window);
			if !app.is_null() {
				let (notice, id) = (wparam >> 16, wparam & 0xFFFF);
				if notice == 0 {
					// SAFETY: the live state of this window.
					command(window, unsafe { &mut *app }, id);
				} else if id == ID_LANG && notice == sys::CBN_SELCHANGE {
					// SAFETY: the list is a child of this window; the choice is read and acted on after the notification returns.
					unsafe {
						let picked = sys::SendMessageW(lparam as Handle, sys::CB_GETCURSEL, 0, 0);
						sys::PostMessageW(window, WM_LANGUAGE, picked as usize, 0);
					}
				}
			}
			0
		}
		sys::WM_TIMER => {
			let app = app_of(window);
			if app.is_null() {
				return 0;
			}
			// SAFETY: the live state of this window.
			let app = unsafe { &mut *app };
			if wparam == TIMER_SELFTEST {
				close(window);
			} else if wparam == TIMER_PLAY {
				match app.play.get(app.played).copied() {
					Some(PlayStep::Close) => close(window),
					// A script that does not end in `close` leaves the window open, so a test can look at it or wait on a box.
					None => {
						app.playing = false;
						// SAFETY: stops this window's own timer.
						unsafe { sys::KillTimer(window, TIMER_PLAY) };
					}
					Some(step) => {
						app.played += 1;
						match step {
							PlayStep::Next => command(window, app, ID_NEXT),
							PlayStep::Back => command(window, app, ID_BACK),
							PlayStep::Action(n) => command(window, app, ID_ACTION + n),
							PlayStep::Check => {
								if let Some(&check) = app.children.get(app.lead + app.shown.len()) {
									// SAFETY: the checkbox is a child of this window; BM_CLICK toggles it and sends the command.
									unsafe { sys::SendMessageW(check, sys::BM_CLICK, 0, 0) };
								}
							}
							PlayStep::Close => {}
						}
					}
				}
			} else if app.index + 1 < app.pages.pages.len() {
				go(window, app.index + 1);
			} else {
				close(window);
			}
			0
		}
		sys::WM_DESTROY => {
			let app = app_of(window);
			if !app.is_null() {
				// SAFETY: the state `create` leaked; no later message reaches it because the user data is cleared first.
				unsafe {
					sys::SetWindowLongW(window, sys::GWL_USERDATA, 0);
					let app = Box::from_raw(app);
					if app.switches.autoplay_ms.is_none()
						&& !app.switches.selftest
						&& (app.switches.play.is_none() || app.switches.remember)
						&& app.index != usize::MAX
					{
						startup::save_last_page(app.index as u32);
					}
					drop(app);
				}
			}
			// SAFETY: asks the message loop to end.
			unsafe { sys::PostQuitMessage(0) };
			0
		}
		// SAFETY: the default handling of a message this window does not take.
		_ => unsafe { sys::DefWindowProcW(window, message_id, wparam, lparam) },
	}
}

/// Runs the message loop until the window closes. Page Up and Page Down page, Esc closes and F1 lists the keys; the rest (Tab, Enter and the
/// Alt mnemonics) is the system's dialog handling.
pub fn run_loop(window: Handle) {
	// SAFETY: a message loop on this thread's own window.
	unsafe {
		let mut message_record: sys::Message = core::mem::zeroed();
		while sys::GetMessageW(&mut message_record, sys::NULL, 0, 0) > 0 {
			if message_record.message == sys::WM_KEYDOWN {
				let app = app_of(window);
				if !app.is_null() {
					match message_record.wparam {
						sys::VK_NEXT => {
							go(window, window::next_page((*app).index, (*app).pages.pages.len()));
							continue;
						}
						sys::VK_PRIOR => {
							go(window, window::previous_page((*app).index));
							continue;
						}
						sys::VK_ESCAPE => {
							if !(*app).playing {
								close(window);
							}
							continue;
						}
						sys::VK_F1 => {
							message(
								window,
								"Tab and Shift+Tab move between the buttons.\nEnter presses the button that has the focus.\nAlt+N and Alt+B go to the next and the previous page; so do Page Down and Page Up.\nEsc closes the tour.",
								&window_caption(&*app),
								sys::MB_OK | sys::MB_ICONINFORMATION,
							);
							continue;
						}
						_ => {}
					}
				}
			}
			if sys::IsDialogMessageW(window, &message_record) == 0 {
				sys::TranslateMessage(&message_record);
				sys::DispatchMessageW(&message_record);
			}
		}
	}
}
