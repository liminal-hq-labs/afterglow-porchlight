// The paged window: the band, the title, the body, the action buttons and the bar, and the keys that move through the pages.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_void;

use porchlight_model::Pages;
use porchlight_model::pages::{Action, Apply};
use porchlight_model::window::{self, Box2, PlayStep, Switches, parse_play};

use crate::sys::{self, Handle};
use crate::util::{message, utf16, utf16z};
use crate::{actions, apply, startup};

/// The id of the icon group in the program's resources (`build.rs` writes it from `res/agporch.ico`).
const ICON_GROUP: usize = 1;
pub const CLASS_NAME: &str = "LiminalHQ.AfterglowPorchlight";

const ID_BACK: usize = 101;
const ID_NEXT: usize = 102;
const ID_CLOSE: usize = 103;
const ID_CHECK: usize = 104;
const ID_LANG: usize = 105;
const ID_LANG_LABEL: usize = 106;
const ID_MODE_DARK: usize = 107;
const ID_MODE_LIGHT: usize = 108;
const ID_VIEW_NOTEPAD: usize = 109;
const ID_VIEW_BACK: usize = 110;
const ID_VIEW_EDIT: usize = 111;
const ID_CHOOSER_LABEL: usize = 112;
/// The first id of a page's choices: `ID_CHOICE + n` is the n-th `[[page.choice]]` of the page.
const ID_CHOICE: usize = 300;
/// Posted to the window when a language is picked, so the list is not destroyed from inside its own notification.
const WM_LANGUAGE: u32 = sys::WM_APP + 1;
const ID_ACTION: usize = 200;
const TIMER_SELFTEST: usize = 1;
const TIMER_AUTOPLAY: usize = 2;
const TIMER_PLAY: usize = 3;
/// A choice applies alone: a click meanwhile waits until this fires (the latest one applies then), and the choosers read the system again
/// when the second timer does.
const TIMER_UNBUSY: usize = 4;
const TIMER_REFRESH: usize = 5;
const BUSY_MS: u32 = 1800;
/// After `BUSY_MS` the next choice also waits for the system to say the last one took, asking again this often, at most `MAX_POLLS` times
/// (a command that never shows in the registry holds the queue for six seconds, not for ever).
const POLL_MS: u32 = 300;
const MAX_POLLS: u32 = 20;
const REFRESH_MS: u32 = 3000;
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
	/// The "Show this at startup" box of the page on show.
	check: Handle,
	/// The Dark and Light pair is on Light: the pictures and values of the choosers are their light ones.
	light: bool,
	/// For each choice of the page on show: its picture and its light picture, or null when the file is not there.
	images: Vec<(Handle, Handle)>,
	/// For each chooser of the page on show: what the system says is chosen now, as read or as just applied.
	current: Vec<Option<String>>,
	/// One choice at a time applies; a click meanwhile waits here for it to settle.
	gate: window::ChoiceGate,
	/// The chooser and value that were last applied, until the system reports it, and how many times it was asked.
	applying: Option<(usize, String)>,
	polls: u32,
	/// A text file is on show in place of the page's body and buttons: its text and its path.
	viewing: Option<(String, String)>,
	/// The read-only text of that file.
	view_edit: Handle,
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

/// The face name and character set of the system message font, the one dialogs and message boxes use, or `None` when it cannot be read.
fn system_face() -> Option<([u16; 32], u32)> {
	// SAFETY: an all-zero `NonClientMetrics` is plain integers; the call fills it, and `size` tells Windows how much it may write.
	unsafe {
		let mut metrics: sys::NonClientMetrics = core::mem::zeroed();
		metrics.size = core::mem::size_of::<sys::NonClientMetrics>() as u32;
		let size = metrics.size;
		let data = (&raw mut metrics).cast::<c_void>();
		if sys::SystemParametersInfoW(sys::SPI_GETNONCLIENTMETRICS, size, data, 0) == 0 {
			return None;
		}
		let mut face = metrics.message_font.face;
		face[31] = 0;
		if face[0] == 0 {
			return None;
		}
		Some((face, u32::from(metrics.message_font.charset)))
	}
}

/// A font of `points` and `weight` in `face` at `dpi`. A named face goes through the font mapper as is.
fn font(points: i32, weight: i32, face: &[u16], charset: u32, dpi: i32) -> Handle {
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
			charset,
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
	// The system message font (WLC-60), not a named face: Tahoma has bitmap strikes at 8 pt, which Windows draws without smoothing, and
	// "Trebuchet MS" is substituted by a CJK face. The message font is the face the rest of the desktop uses, so the tour matches it.
	let (face, charset) = match system_face() {
		Some((face, charset)) => (face.to_vec(), charset),
		None => (utf16z("Tahoma"), sys::DEFAULT_CHARSET),
	};
	app.body_font = font(8, sys::FW_NORMAL, &face, charset, dpi);
	app.title_font = font(14, sys::FW_BOLD, &face, charset, dpi);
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
		check: sys::NULL,
		light: false,
		images: Vec::new(),
		current: Vec::new(),
		gate: window::ChoiceGate::new(),
		applying: None,
		polls: 0,
		viewing: None,
		view_edit: sys::NULL,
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

/// The words of a message, with its placeholders filled in.
fn say(app: &App, key: &str, values: &[(&str, &str)]) -> String {
	window::fill(app.pages.messages.get(key), values)
}

/// Frees the pictures of the page that was on show.
fn free_images(app: &mut App) {
	for (dark, light) in app.images.drain(..) {
		for bitmap in [dark, light] {
			if !bitmap.is_null() {
				// SAFETY: a bitmap this program loaded and no control uses any more.
				unsafe { sys::DeleteObject(bitmap) };
			}
		}
	}
}

/// Loads a BMP from the program's `images` folder; null when there is none, and the choice then shows its words.
fn load_image(name: Option<&String>) -> Handle {
	let (Some(name), Some(folder)) = (name, startup::program_folder()) else {
		return sys::NULL;
	};
	let path = utf16z(&alloc::format!("{folder}\\images\\{name}"));
	// SAFETY: a NUL-terminated path; the bitmap is ours to delete.
	unsafe { sys::LoadImageW(sys::NULL, path.as_ptr(), sys::IMAGE_BITMAP, 0, 0, sys::LR_LOADFROMFILE) }
}

/// The index of the choice of a chooser that the system's current value names, if any (either mode's value, or the alternative name).
fn active_choice(app: &App, chooser: usize) -> Option<usize> {
	let page = &app.pages.pages[app.index];
	let current = app.current.get(chooser)?.as_deref()?;
	let id = &page.choosers[chooser].id;
	page.choices.iter().position(|choice| {
		choice.chooser == *id
			&& [Some(&choice.value), choice.value_light.as_ref(), choice.value_alt.as_ref()]
				.into_iter()
				.flatten()
				.any(|value| value.eq_ignore_ascii_case(current))
	})
}

/// Reads what the system says is chosen now for each chooser of the page, and whether it is a light value.
fn read_current(app: &mut App) {
	let page = &app.pages.pages[app.index];
	let current: Vec<Option<String>> = page
		.choosers
		.iter()
		.map(|chooser| chooser.current.as_deref().and_then(apply::current))
		.collect();
	app.current = current;
	for chooser in 0..app.pages.pages[app.index].choosers.len() {
		if let Some(index) = active_choice(app, chooser) {
			let choice = &app.pages.pages[app.index].choices[index];
			let value = app.current[chooser].as_deref().unwrap_or("");
			if choice
				.value_light
				.as_deref()
				.is_some_and(|light| light.eq_ignore_ascii_case(value))
			{
				app.light = true;
			}
		}
	}
}

/// Shows a page: its title, and a fresh set of children in Tab order.
fn show_page(app: &mut App, window: Handle, index: usize) {
	app.index = index;
	app.gate.forget();
	app.applying = None;
	let page = &app.pages.pages[index];
	let viewing = app.viewing.is_some();
	let body = utf16(&window::body_text(&page.body));
	let bottom = if viewing { 0 } else { body_bottom(app, window, &body) };
	// SAFETY: destroys only windows this program made.
	unsafe {
		for handle in app.children.drain(..) {
			sys::DestroyWindow(handle);
		}
		let title = utf16z(&window::window_title(&app.pages, index));
		sys::SetWindowTextW(window, title.as_ptr());
	}
	free_images(app);
	let page = &app.pages.pages[index];
	let visible: Vec<usize> = (0..page.actions.len())
		.filter(|&i| actions::shown(&page.actions[i]) && !viewing)
		.collect();
	let body_bottom_96 = (bottom * 96 + app.dpi / 2) / app.dpi;
	let language_list = page.language_picker && app.sets.len() > 1 && !viewing;
	let mut first_stop = None;
	let total = app.pages.pages.len();
	if !viewing {
		read_current(app);
	}
	let page = app.pages.pages[index].clone();
	// The choosers, stacked under the body: a label, the Dark and Light pair, and a row of pictures.
	let mut below = body_bottom_96 + 4;
	for chooser in page.choosers.iter().filter(|_| !viewing) {
		let own: Vec<usize> = (0..page.choices.len())
			.filter(|&i| page.choices[i].chooser == chooser.id)
			.collect();
		let boxes = window::chooser_layout(below + 8, own.len());
		let label = child(app, window, "STATIC", &chooser.label, 0, boxes.label, ID_CHOOSER_LABEL);
		app.children.push(label);
		if chooser.modes {
			let dark_text = say(app, "mode_dark", &[]);
			let light_text = say(app, "mode_light", &[]);
			let style = sys::BS_AUTORADIOBUTTON | sys::BS_PUSHLIKE | sys::WS_TABSTOP;
			let dark = child(
				app,
				window,
				"BUTTON",
				&dark_text,
				style | sys::WS_GROUP,
				boxes.dark,
				ID_MODE_DARK,
			);
			let light = child(app, window, "BUTTON", &light_text, style, boxes.light, ID_MODE_LIGHT);
			// SAFETY: the buttons were just made.
			unsafe { sys::SendMessageW(if app.light { light } else { dark }, sys::BM_SETCHECK, sys::BST_CHECKED, 0) };
			app.children.extend([dark, light]);
		}
		for (slot, &choice) in own.iter().enumerate() {
			let item = &page.choices[choice];
			let handle = child(
				app,
				window,
				"BUTTON",
				&item.label,
				sys::BS_OWNERDRAW | sys::WS_TABSTOP | if slot == 0 && !chooser.modes { sys::WS_GROUP } else { 0 },
				boxes.items[slot],
				ID_CHOICE + choice,
			);
			app.children.push(handle);
		}
		below = boxes.below;
	}
	app.images = page
		.choices
		.iter()
		.map(|choice| (load_image(choice.image.as_ref()), load_image(choice.image_light.as_ref())))
		.collect();
	let grid = window::action_grid(visible.len(), below + if page.choosers.is_empty() { 0 } else { 2 });
	for (slot, &action) in visible.iter().enumerate() {
		let style = if slot == 0 && page.choosers.is_empty() {
			sys::WS_TABSTOP | sys::WS_GROUP
		} else {
			sys::WS_TABSTOP
		};
		let handle = child(
			app,
			window,
			"BUTTON",
			&page.actions[action].label,
			style | sys::BS_PUSHBUTTON,
			grid[slot],
			ID_ACTION + slot,
		);
		app.children.push(handle);
	}
	if viewing {
		let (text, _) = app.viewing.clone().unwrap_or_default();
		let area = Box2 {
			x: window::BAND_WIDTH + window::MARGIN,
			y: window::BODY_TOP,
			width: window::CLIENT_WIDTH - window::MARGIN - (window::BAND_WIDTH + window::MARGIN),
			height: 268,
		};
		let edit = child(
			app,
			window,
			"EDIT",
			"",
			sys::WS_TABSTOP | sys::WS_BORDER | sys::WS_VSCROLL | sys::ES_MULTILINE | sys::ES_READONLY | sys::ES_AUTOVSCROLL,
			area,
			ID_VIEW_EDIT,
		);
		let units = utf16z(&text);
		// SAFETY: the edit was just made; the text is copied.
		unsafe {
			sys::SendMessageW(edit, sys::EM_SETLIMITTEXT, 0x7FFF_FFFE, 0);
			sys::SetWindowTextW(edit, units.as_ptr());
		}
		let row = window::BODY_TOP + 268 + 8;
		let notepad_text = say(app, "view_notepad", &[]);
		let back_text = say(app, "view_back", &[]);
		let notepad = child(
			app,
			window,
			"BUTTON",
			&notepad_text,
			sys::WS_TABSTOP | sys::BS_PUSHBUTTON,
			Box2 {
				x: area.x,
				y: row,
				width: window::ACTION_WIDTH,
				height: window::ACTION_HEIGHT,
			},
			ID_VIEW_NOTEPAD,
		);
		let back = child(
			app,
			window,
			"BUTTON",
			&back_text,
			sys::WS_TABSTOP | sys::BS_PUSHBUTTON,
			Box2 {
				x: area.x + window::ACTION_WIDTH + window::ACTION_GAP,
				y: row,
				width: window::ACTION_WIDTH,
				height: window::ACTION_HEIGHT,
			},
			ID_VIEW_BACK,
		);
		app.children.extend([edit, notepad, back]);
		app.view_edit = edit;
		first_stop = Some(edit);
	}
	app.shown = visible;
	// The tour's language list: a small label and the list in a strip above the bar's rule, after the page's own controls in Tab order.
	if language_list {
		let boxes = window::language_strip();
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
	app.check = check;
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
		sys::SetFocus(first_stop.unwrap_or(if index + 1 < total { next } else { close }));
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
	if to != app.index || app.viewing.is_some() {
		app.viewing = None;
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
		if app.viewing.is_none() {
			let body = utf16(&window::body_text(&page.body));
			let mut rect = body_rect(app);
			sys::DrawTextW(
				dc,
				body.as_ptr(),
				body.len() as i32,
				&mut rect,
				sys::DT_WORDBREAK | sys::DT_NOPREFIX,
			);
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
			let check = app.check;
			// SAFETY: the checkbox is a child of this window.
			let on = unsafe { sys::SendMessageW(check, sys::BM_GETCHECK, 0, 0) } as usize == sys::BST_CHECKED;
			if !startup::set_run_value(on) {
				// SAFETY: as above.
				unsafe { sys::SendMessageW(check, sys::BM_SETCHECK, if on { 0 } else { sys::BST_CHECKED }, 0) };
				let text = say(app, "startup_not_saved", &[]);
				message(window, &text, &window_caption(app), sys::MB_OK | sys::MB_ICONERROR);
			}
		}
		ID_MODE_DARK | ID_MODE_LIGHT => {
			app.light = id == ID_MODE_LIGHT;
			// SAFETY: asks for a repaint of the pictures.
			unsafe { sys::InvalidateRect(window, core::ptr::null(), 0) };
			redraw_choices(app);
		}
		ID_VIEW_BACK => leave_view(window, app),
		ID_VIEW_NOTEPAD => {
			if let Some((_, path)) = app.viewing.clone() {
				run_notepad(window, app, &path);
			}
		}
		_ if id >= ID_CHOICE && id - ID_CHOICE < app.pages.pages[app.index].choices.len() => choose(window, app, id - ID_CHOICE),
		_ if id >= ID_ACTION && id - ID_ACTION < app.shown.len() => {
			let action = app.pages.pages[app.index].actions[app.shown[id - ID_ACTION]].clone();
			if let Some(path) = &action.view {
				open_view(window, app, &crate::util::expand(path));
				return;
			}
			actions::run(
				window,
				&action,
				app.folder.as_deref(),
				app.pages.welcome.allow_external_run,
				&window_caption(app),
				&app.pages.messages,
			);
		}
		_ => {}
	}
}

/// Repaints every choice button (the pictures change with the mode and the marked one with what was chosen).
fn redraw_choices(app: &App) {
	for &handle in &app.children {
		// SAFETY: our own children; a repaint only.
		unsafe { sys::InvalidateRect(handle, core::ptr::null(), 0) };
	}
}

/// The n-th choice of the page: the number of its chooser and the value it sets in the mode on show.
fn choice_value(app: &App, n: usize) -> Option<(usize, String)> {
	let page = &app.pages.pages[app.index];
	let choice = page.choices.get(n)?;
	let number = page.choosers.iter().position(|chooser| chooser.id == choice.chooser)?;
	let value = match (&choice.value_light, app.light && page.choosers[number].modes) {
		(Some(light), true) => light.clone(),
		_ => choice.value.clone(),
	};
	Some((number, value))
}

/// Whether the system reports the last applied choice as the one in force (true when it has no way to say, or nothing is applying).
fn system_settled(app: &App) -> bool {
	let Some((number, value)) = &app.applying else {
		return true;
	};
	app.pages.pages[app.index]
		.choosers
		.get(*number)
		.and_then(|chooser| chooser.current.as_deref())
		.is_none_or(|spec| apply::current(spec).is_some_and(|read| read.eq_ignore_ascii_case(value)))
}

/// A click on the n-th choice of the page. One applies at a time; a click while one is applying is marked at once and applies when that one
/// settles (the latest wins), so no click is lost.
fn choose(window: Handle, app: &mut App, n: usize) {
	if let Some(n) = app.gate.click(n) {
		apply_choice(window, app, n);
	} else if let Some((number, value)) = choice_value(app, n)
		&& let Some(slot) = app.current.get_mut(number)
	{
		*slot = Some(value);
		redraw_choices(app);
	}
}

/// Carries out the n-th choice of the page, by the chooser's command or by switching the pointer scheme, and marks it at once; the system
/// is read again a few seconds later.
fn apply_choice(window: Handle, app: &mut App, n: usize) {
	// SAFETY: this window's own timers; they end the wait and read the system again, whatever follows.
	unsafe {
		sys::SetTimer(window, TIMER_UNBUSY, BUSY_MS, core::ptr::null());
		sys::SetTimer(window, TIMER_REFRESH, REFRESH_MS, core::ptr::null());
	}
	let Some((number, value)) = choice_value(app, n) else {
		return;
	};
	let page = app.pages.pages[app.index].clone();
	let choice = &page.choices[n];
	let chooser = &page.choosers[number];
	app.applying = Some((number, value.clone()));
	app.polls = 0;
	let done = match chooser.apply {
		Apply::Cursors => {
			let mut names: Vec<&str> = alloc::vec![value.as_str()];
			if let Some(alt) = &choice.value_alt {
				names.push(alt);
			}
			if apply::cursor_scheme(&names) {
				true
			} else {
				let text = say(app, "not_applied", &[("label", &choice.label)]);
				message(window, &text, &window_caption(app), sys::MB_OK | sys::MB_ICONERROR);
				false
			}
		}
		Apply::Command => {
			let action = Action {
				id: choice.id.clone(),
				label: choice.label.clone(),
				icon: None,
				run: chooser.run.clone(),
				args: chooser.args.replace("{value}", &value),
				when: None,
				view: None,
				line: choice.line,
			};
			actions::run(
				window,
				&action,
				app.folder.as_deref(),
				app.pages.welcome.allow_external_run,
				&window_caption(app),
				&app.pages.messages,
			);
			true
		}
	};
	if done && let Some(slot) = app.current.get_mut(number) {
		*slot = Some(value);
	}
	redraw_choices(app);
}

/// Shows a text file in the window; if it will not read, Notepad is asked to open it instead.
fn open_view(window: Handle, app: &mut App, path: &str) {
	match crate::util::read_text(path) {
		Some(text) => {
			app.viewing = Some((text, String::from(path)));
			let index = app.index;
			show_page(app, window, index);
		}
		None => run_notepad(window, app, path),
	}
}

fn leave_view(window: Handle, app: &mut App) {
	if app.viewing.take().is_some() {
		let index = app.index;
		show_page(app, window, index);
	}
}

fn run_notepad(window: Handle, app: &App, path: &str) {
	let action = Action {
		id: String::from("notepad"),
		label: String::from(path),
		icon: None,
		run: String::from("notepad.exe"),
		args: String::from(path),
		when: None,
		view: None,
		line: 0,
	};
	actions::run(
		window,
		&action,
		app.folder.as_deref(),
		app.pages.welcome.allow_external_run,
		&window_caption(app),
		&app.pages.messages,
	);
}

/// Draws one choice: its picture (or its words when the file is missing) with its caption under it, the marked one framed, the focused
/// one with the focus rectangle.
fn draw_choice(app: &App, item: &sys::DrawItem) {
	let index = item.control_id as usize - ID_CHOICE;
	let page = &app.pages.pages[app.index];
	let Some(choice) = page.choices.get(index) else {
		return;
	};
	let dc = item.dc;
	let rect = item.rect;
	let width = rect.right - rect.left;
	let picture_height = width * 163 / 180;
	let contrast = app.switches.contrast || high_contrast();
	// SAFETY: the dc is the one the button was asked to draw on; the bitmaps are ours; every object selected is put back.
	unsafe {
		sys::FillRect(dc, &rect, sys::GetSysColorBrush(sys::COLOR_BTNFACE as i32));
		let area = sys::Rect {
			left: rect.left,
			top: rect.top,
			right: rect.right,
			bottom: rect.top + picture_height,
		};
		let pair = app.images.get(index).copied().unwrap_or((sys::NULL, sys::NULL));
		let bitmap = if app.light && !pair.1.is_null() { pair.1 } else { pair.0 };
		let old_font = sys::SelectObject(dc, app.body_font);
		sys::SetBkMode(dc, sys::TRANSPARENT);
		sys::SetTextColor(dc, system(sys::COLOR_BTNTEXT));
		if bitmap.is_null() {
			sys::FillRect(dc, &area, sys::GetSysColorBrush(sys::COLOR_WINDOW as i32));
			sys::FrameRect(dc, &area, sys::GetSysColorBrush(sys::COLOR_3DSHADOW as i32));
			let mut text_area = area;
			let label = utf16(&choice.label);
			sys::DrawTextW(
				dc,
				label.as_ptr(),
				label.len() as i32,
				&mut text_area,
				sys::DT_SINGLELINE | sys::DT_VCENTER | sys::DT_CENTER | sys::DT_NOPREFIX,
			);
		} else {
			let source = sys::CreateCompatibleDC(dc);
			let old = sys::SelectObject(source, bitmap);
			let mut header: sys::BitmapHeader = core::mem::zeroed();
			sys::GetObjectW(
				bitmap,
				core::mem::size_of::<sys::BitmapHeader>() as i32,
				(&raw mut header).cast(),
			);
			sys::SetStretchBltMode(dc, sys::HALFTONE);
			sys::StretchBlt(
				dc,
				area.left,
				area.top,
				width,
				picture_height,
				source,
				0,
				0,
				header.width,
				header.height,
				sys::SRCCOPY,
			);
			sys::SelectObject(source, old);
			sys::DeleteDC(source);
		}
		// the marked choice: a frame of two pixels around the picture
		let chooser = page.choosers.iter().position(|c| c.id == choice.chooser).unwrap_or(0);
		if active_choice(app, chooser) == Some(index) {
			let brush = if contrast {
				sys::GetSysColorBrush(sys::COLOR_HIGHLIGHT as i32)
			} else {
				sys::CreateSolidBrush(colour(GOLD))
			};
			let mut frame = area;
			for _ in 0..2 {
				sys::FrameRect(dc, &frame, brush);
				frame = sys::Rect {
					left: frame.left + 1,
					top: frame.top + 1,
					right: frame.right - 1,
					bottom: frame.bottom - 1,
				};
			}
			if !contrast {
				sys::DeleteObject(brush);
			}
		}
		let mut caption = sys::Rect {
			left: rect.left,
			top: area.bottom + 1,
			right: rect.right,
			bottom: rect.bottom,
		};
		let label = utf16(&choice.label);
		sys::DrawTextW(
			dc,
			label.as_ptr(),
			label.len() as i32,
			&mut caption,
			sys::DT_SINGLELINE | sys::DT_CENTER | sys::DT_NOPREFIX,
		);
		sys::SelectObject(dc, old_font);
		if item.state & sys::ODS_FOCUS != 0 {
			let focus = sys::Rect {
				left: rect.left,
				top: rect.top,
				right: rect.right,
				bottom: rect.bottom,
			};
			sys::DrawFocusRect(dc, &focus);
		}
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
		sys::WM_DRAWITEM => {
			let app = app_of(window);
			if !app.is_null() {
				// SAFETY: for WM_DRAWITEM, lparam points to a DRAWITEMSTRUCT; the state is this window's own.
				draw_choice(unsafe { &*app }, unsafe { &*(lparam as *const sys::DrawItem) });
			}
			1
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
			if wparam == TIMER_UNBUSY {
				if app.polls < MAX_POLLS && !system_settled(app) {
					app.polls += 1;
					// SAFETY: this window's own timer, set again to the shorter wait.
					unsafe { sys::SetTimer(window, TIMER_UNBUSY, POLL_MS, core::ptr::null()) };
					return 0;
				}
				// SAFETY: stops this window's own timer.
				unsafe { sys::KillTimer(window, TIMER_UNBUSY) };
				app.applying = None;
				if let Some(n) = app.gate.settle() {
					apply_choice(window, app, n);
				}
			} else if wparam == TIMER_REFRESH {
				if app.gate.busy() {
					// a choice is still applying or waiting: the system would answer with the one before it
					// SAFETY: this window's own timer, set again.
					unsafe { sys::SetTimer(window, TIMER_REFRESH, POLL_MS, core::ptr::null()) };
					return 0;
				}
				// SAFETY: stops this window's own timer.
				unsafe { sys::KillTimer(window, TIMER_REFRESH) };
				// what the system says now, where it says anything; what was just applied stays marked otherwise
				let page = &app.pages.pages[app.index];
				for (number, chooser) in page.choosers.iter().enumerate() {
					if let Some(read) = chooser.current.as_deref().and_then(apply::current)
						&& let Some(slot) = app.current.get_mut(number)
					{
						*slot = Some(read);
					}
				}
				redraw_choices(app);
			} else if wparam == TIMER_SELFTEST {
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
								// SAFETY: the checkbox is a child of this window; BM_CLICK toggles it and sends the command.
								unsafe { sys::SendMessageW(app.check, sys::BM_CLICK, 0, 0) };
							}
							PlayStep::Choose(n) => command(window, app, ID_CHOICE + n),
							PlayStep::Mode(light) => command(window, app, if light { ID_MODE_LIGHT } else { ID_MODE_DARK }),
							PlayStep::Escape => leave_view(window, app),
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
					let viewing = (*app).viewing.is_some();
					match message_record.wparam {
						// in a shown file the keys belong to its scrolling text: Page Up and Down, Home, End and the arrows
						// the shown file scrolls by page, to the top and to the bottom on these keys, whatever has the focus; the edit's own
						// handling of them differs between systems, so the program sends the scroll itself
						sys::VK_NEXT | sys::VK_PRIOR | sys::VK_HOME | sys::VK_END if viewing => {
							let how = match message_record.wparam {
								sys::VK_NEXT => sys::SB_PAGEDOWN,
								sys::VK_PRIOR => sys::SB_PAGEUP,
								sys::VK_HOME => sys::SB_TOP,
								_ => sys::SB_BOTTOM,
							};
							sys::SendMessageW((*app).view_edit, sys::WM_VSCROLL, how, 0);
							continue;
						}
						sys::VK_ESCAPE if viewing && !(*app).playing => {
							leave_view(window, &mut *app);
							continue;
						}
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
								(*app).pages.messages.get("keys_help"),
								(*app).pages.messages.get("keys_caption"),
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
