// The Win32 calls the program makes: Unicode (`W`) entry points imported by name (raw-dylib), nothing older than Windows NT 5.0 needed.
// Only 32-bit x86 decorates `stdcall` names, so the import name type is undecorated. `imports.allow` lists them, and
// `tools/check-imports.sh` keeps the executable to that list.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms, dead_code)]

use core::ffi::c_void;

pub type Handle = *mut c_void;
pub type WndProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

pub const NULL: Handle = core::ptr::null_mut();
pub const HEAP_ZERO_MEMORY: u32 = 8;

// Windows and styles.
pub const WS_OVERLAPPED: u32 = 0;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_DISABLED: u32 = 0x0800_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_GROUP: u32 = 0x0002_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_EX_CONTROLPARENT: u32 = 0x0001_0000;
pub const BS_PUSHBUTTON: u32 = 0;
pub const BS_DEFPUSHBUTTON: u32 = 1;
pub const BS_AUTOCHECKBOX: u32 = 3;
pub const CW_USEDEFAULT: i32 = i32::MIN;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const IDC_ARROW: usize = 32512;
pub const COLOR_WINDOW: usize = 5;
pub const COLOR_WINDOWTEXT: usize = 8;
pub const COLOR_HIGHLIGHT: usize = 13;
pub const COLOR_BTNFACE: usize = 15;
pub const COLOR_3DSHADOW: usize = 16;
pub const COLOR_GRAYTEXT: usize = 17;
pub const COLOR_BTNTEXT: usize = 18;
pub const COLOR_3DHILIGHT: usize = 20;
pub const SPI_GETHIGHCONTRAST: u32 = 0x0042;
pub const SPI_GETNONCLIENTMETRICS: u32 = 0x0029;

/// `LOGFONTW`: 92 bytes, with the face name as 32 UTF-16 units.
#[repr(C)]
pub struct LogFont {
	pub height: i32,
	pub width: i32,
	pub escapement: i32,
	pub orientation: i32,
	pub weight: i32,
	pub italic: u8,
	pub underline: u8,
	pub strike_out: u8,
	pub charset: u8,
	pub out_precision: u8,
	pub clip_precision: u8,
	pub quality: u8,
	pub pitch_and_family: u8,
	pub face: [u16; 32],
}

/// `NONCLIENTMETRICSW` as Windows NT 5.x and ReactOS 0.4.16 have it (500 bytes, no padded border); the message font is the last field.
#[repr(C)]
pub struct NonClientMetrics {
	pub size: u32,
	pub widths: [i32; 5],
	pub caption_font: LogFont,
	pub small_caption: [i32; 2],
	pub small_caption_font: LogFont,
	pub menu: [i32; 2],
	pub menu_font: LogFont,
	pub status_font: LogFont,
	pub message_font: LogFont,
}
const _: () = assert!(size_of::<LogFont>() == 92 && size_of::<NonClientMetrics>() == 500);

/// `HIGHCONTRASTW`: `flags` has `HCF_HIGHCONTRASTON` (1) when the system is in a high contrast scheme.
#[repr(C)]
pub struct HighContrast {
	pub size: u32,
	pub flags: u32,
	pub scheme: *mut u16,
}
pub const GWL_USERDATA: i32 = -21;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_CLEANBOOT: i32 = 67;
pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const IMAGE_ICON: u32 = 1;
pub const IMAGE_BITMAP: u32 = 0;
pub const LR_LOADFROMFILE: u32 = 0x0010;
pub const BS_OWNERDRAW: u32 = 0x000B;
pub const BS_AUTORADIOBUTTON: u32 = 0x0009;
pub const BS_PUSHLIKE: u32 = 0x1000;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_READONLY: u32 = 0x0800;
pub const WS_BORDER: u32 = 0x0080_0000;
pub const EM_SETLIMITTEXT: u32 = 0x00C5;
pub const WM_DRAWITEM: u32 = 0x002B;
pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_FOCUS: u32 = 0x0010;
pub const HALFTONE: i32 = 4;
pub const SPI_SETCURSORS: u32 = 0x0057;
pub const SPIF_UPDATEINIFILE: u32 = 1;
pub const SPIF_SENDCHANGE: u32 = 2;
pub const REG_EXPAND_SZ: u32 = 2;

/// `DRAWITEMSTRUCT`, which an owner-drawn button's parent receives with `WM_DRAWITEM`.
#[repr(C)]
pub struct DrawItem {
	pub control_type: u32,
	pub control_id: u32,
	pub item_id: u32,
	pub action: u32,
	pub state: u32,
	pub window: Handle,
	pub dc: Handle,
	pub rect: Rect,
	pub data: usize,
}

/// The start of a `BITMAP`, as `GetObjectW` fills it.
#[repr(C)]
pub struct BitmapHeader {
	pub kind: i32,
	pub width: i32,
	pub height: i32,
	pub width_bytes: i32,
	pub planes: u16,
	pub bits_pixel: u16,
	pub bits: *mut c_void,
}
pub const CBS_DROPDOWNLIST: u32 = 3;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_SETCURSEL: u32 = 0x014E;
pub const CBN_SELCHANGE: usize = 1;
pub const WM_APP: u32 = 0x8000;
pub const MB_OK: u32 = 0;
pub const MB_ICONERROR: u32 = 0x10;
pub const MB_ICONINFORMATION: u32 = 0x40;

// Messages.
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_SYSCOLORCHANGE: u32 = 0x0015;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BM_CLICK: u32 = 0x00F5;
pub const BST_CHECKED: usize = 1;
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_PRIOR: usize = 0x21;
pub const VK_NEXT: usize = 0x22;
pub const WM_VSCROLL: u32 = 0x0115;
pub const SB_PAGEUP: usize = 2;
pub const SB_PAGEDOWN: usize = 3;
pub const SB_TOP: usize = 6;
pub const SB_BOTTOM: usize = 7;
pub const VK_END: usize = 0x23;
pub const VK_HOME: usize = 0x24;
pub const VK_F1: usize = 0x70;

// Drawing.
pub const DT_WORDBREAK: u32 = 0x0010;
pub const DT_NOPREFIX: u32 = 0x0800;
pub const DT_CALCRECT: u32 = 0x0400;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_LEFT: u32 = 0;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_VCENTER: u32 = 0x0004;
pub const TRANSPARENT: i32 = 1;
pub const LOGPIXELSY: i32 = 90;
pub const FW_NORMAL: i32 = 400;
pub const FW_BOLD: i32 = 700;
pub const DEFAULT_CHARSET: u32 = 1;
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const DIB_RGB_COLORS: u32 = 0;
pub const BI_RGB: u32 = 0;

// Registry.
pub const HKEY_CURRENT_USER: Handle = 0x8000_0001usize as Handle;
pub const HKEY_LOCAL_MACHINE: Handle = 0x8000_0002usize as Handle;
pub const KEY_QUERY_VALUE: u32 = 0x0001;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;
pub const ERROR_SUCCESS: i32 = 0;

// Files and processes.
pub const GENERIC_READ: u32 = 0x8000_0000;
pub const FILE_SHARE_READ: u32 = 1;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const CREATE_ALWAYS: u32 = 2;
pub const OPEN_EXISTING: u32 = 3;
pub const MOVEFILE_REPLACE_EXISTING: u32 = 1;
pub const MOVEFILE_WRITE_THROUGH: u32 = 8;
pub const INVALID_HANDLE_VALUE: Handle = usize::MAX as Handle;
pub const INVALID_FILE_ATTRIBUTES: u32 = u32::MAX;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

#[repr(C)]
pub struct FindData {
	pub attributes: u32,
	pub times: [u32; 6],
	pub size_high: u32,
	pub size_low: u32,
	pub reserved: [u32; 2],
	pub name: [u16; 260],
	pub alternate: [u16; 14],
}

#[repr(C)]
pub struct BitmapInfoHeader {
	pub size: u32,
	pub width: i32,
	pub height: i32,
	pub planes: u16,
	pub bit_count: u16,
	pub compression: u32,
	pub size_image: u32,
	pub x_pels: i32,
	pub y_pels: i32,
	pub colours_used: u32,
	pub colours_important: u32,
}

#[repr(C)]
pub struct CreateStruct {
	pub create_params: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect {
	pub left: i32,
	pub top: i32,
	pub right: i32,
	pub bottom: i32,
}

#[repr(C)]
pub struct Point {
	pub x: i32,
	pub y: i32,
}

#[repr(C)]
pub struct Message {
	pub window: Handle,
	pub message: u32,
	pub wparam: usize,
	pub lparam: isize,
	pub time: u32,
	pub point: Point,
}

#[repr(C)]
pub struct PaintStruct {
	pub dc: Handle,
	pub erase: i32,
	pub paint: Rect,
	pub restore: i32,
	pub update: i32,
	pub reserved: [u8; 32],
}

#[repr(C)]
pub struct WindowClass {
	pub size: u32,
	pub style: u32,
	pub procedure: WndProc,
	pub class_extra: i32,
	pub window_extra: i32,
	pub instance: Handle,
	pub icon: Handle,
	pub cursor: Handle,
	pub background: Handle,
	pub menu: *const u16,
	pub class_name: *const u16,
	pub small_icon: Handle,
}

#[repr(C)]
pub struct StartupInfo {
	pub size: u32,
	pub reserved: *mut u16,
	pub desktop: *mut u16,
	pub title: *mut u16,
	pub x: u32,
	pub y: u32,
	pub x_size: u32,
	pub y_size: u32,
	pub x_chars: u32,
	pub y_chars: u32,
	pub fill: u32,
	pub flags: u32,
	pub show: u16,
	pub reserved2: u16,
	pub reserved2_pointer: *mut u8,
	pub input: Handle,
	pub output: Handle,
	pub error: Handle,
}

#[repr(C)]
pub struct ProcessInformation {
	pub process: Handle,
	pub thread: Handle,
	pub process_id: u32,
	pub thread_id: u32,
}

#[cfg_attr(
	target_arch = "x86",
	link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")
)]
#[cfg_attr(not(target_arch = "x86"), link(name = "kernel32", kind = "raw-dylib"))]
unsafe extern "system" {
	pub fn ExitProcess(code: u32) -> !;
	pub fn GetModuleHandleW(name: *const u16) -> Handle;
	pub fn GetModuleFileNameW(module: Handle, buffer: *mut u16, size: u32) -> u32;
	pub fn GetCommandLineW() -> *const u16;
	pub fn GetProcessHeap() -> Handle;
	pub fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut c_void;
	pub fn HeapReAlloc(heap: Handle, flags: u32, block: *mut c_void, bytes: usize) -> *mut c_void;
	pub fn HeapFree(heap: Handle, flags: u32, block: *mut c_void) -> i32;
	pub fn ExpandEnvironmentStringsW(source: *const u16, buffer: *mut u16, size: u32) -> u32;
	pub fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
	pub fn GetFileAttributesW(path: *const u16) -> u32;
	pub fn CreateFileW(
		path: *const u16,
		access: u32,
		share: u32,
		security: *const c_void,
		creation: u32,
		flags: u32,
		template: Handle,
	) -> Handle;
	pub fn GetFileSize(file: Handle, high: *mut u32) -> u32;
	pub fn ReadFile(file: Handle, buffer: *mut u8, count: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
	pub fn WriteFile(file: Handle, buffer: *const u8, count: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
	pub fn CreateDirectoryW(path: *const u16, security: *const c_void) -> i32;
	pub fn CopyFileW(from: *const u16, to: *const u16, fail_if_exists: i32) -> i32;
	pub fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
	pub fn CloseHandle(handle: Handle) -> i32;
	pub fn CreateProcessW(
		application: *const u16,
		command_line: *mut u16,
		process_attributes: *const c_void,
		thread_attributes: *const c_void,
		inherit: i32,
		flags: u32,
		environment: *const c_void,
		directory: *const u16,
		startup: *const StartupInfo,
		info: *mut ProcessInformation,
	) -> i32;
	pub fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> Handle;
	pub fn GetLastError() -> u32;
	pub fn FindFirstFileW(pattern: *const u16, data: *mut FindData) -> Handle;
	pub fn FindNextFileW(find: Handle, data: *mut FindData) -> i32;
	pub fn FindClose(find: Handle) -> i32;
	pub fn GetUserDefaultUILanguage() -> u16;
}

#[cfg_attr(
	target_arch = "x86",
	link(name = "user32", kind = "raw-dylib", import_name_type = "undecorated")
)]
#[cfg_attr(not(target_arch = "x86"), link(name = "user32", kind = "raw-dylib"))]
unsafe extern "system" {
	pub fn RegisterClassExW(class: *const WindowClass) -> u16;
	pub fn CreateWindowExW(
		ex_style: u32,
		class_name: *const u16,
		title: *const u16,
		style: u32,
		x: i32,
		y: i32,
		width: i32,
		height: i32,
		parent: Handle,
		menu: Handle,
		instance: Handle,
		param: *const c_void,
	) -> Handle;
	pub fn DestroyWindow(window: Handle) -> i32;
	pub fn AdjustWindowRectEx(rect: *mut Rect, style: u32, menu: i32, ex_style: u32) -> i32;
	pub fn DefWindowProcW(window: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
	pub fn ShowWindow(window: Handle, command: i32) -> i32;
	pub fn UpdateWindow(window: Handle) -> i32;
	pub fn EnableWindow(window: Handle, enable: i32) -> i32;
	pub fn SetFocus(window: Handle) -> Handle;
	pub fn SetForegroundWindow(window: Handle) -> i32;
	pub fn FindWindowW(class_name: *const u16, title: *const u16) -> Handle;
	pub fn SetWindowTextW(window: Handle, text: *const u16) -> i32;
	pub fn GetMessageW(message: *mut Message, window: Handle, min: u32, max: u32) -> i32;
	pub fn TranslateMessage(message: *const Message) -> i32;
	pub fn DispatchMessageW(message: *const Message) -> isize;
	pub fn IsDialogMessageW(dialog: Handle, message: *const Message) -> i32;
	pub fn PostQuitMessage(code: i32);
	pub fn PostMessageW(window: Handle, message: u32, wparam: usize, lparam: isize) -> i32;
	pub fn SendMessageW(window: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
	pub fn SetTimer(window: Handle, id: usize, milliseconds: u32, procedure: *const c_void) -> usize;
	pub fn KillTimer(window: Handle, id: usize) -> i32;
	pub fn SetWindowLongW(window: Handle, index: i32, value: isize) -> isize;
	pub fn GetWindowLongW(window: Handle, index: i32) -> isize;
	pub fn LoadImageW(instance: Handle, name: *const u16, kind: u32, width: i32, height: i32, flags: u32) -> Handle;
	pub fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
	pub fn BeginPaint(window: Handle, paint: *mut PaintStruct) -> Handle;
	pub fn EndPaint(window: Handle, paint: *const PaintStruct) -> i32;
	pub fn GetDC(window: Handle) -> Handle;
	pub fn ReleaseDC(window: Handle, dc: Handle) -> i32;
	pub fn GetClientRect(window: Handle, rect: *mut Rect) -> i32;
	pub fn InvalidateRect(window: Handle, rect: *const Rect, erase: i32) -> i32;
	pub fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
	pub fn DrawTextW(dc: Handle, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
	pub fn GetSysColorBrush(index: i32) -> Handle;
	pub fn DrawFocusRect(dc: Handle, rect: *const Rect) -> i32;
	pub fn FrameRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
	pub fn GetSysColor(index: i32) -> u32;
	pub fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, winini: u32) -> i32;
	pub fn GetSystemMetrics(index: i32) -> i32;
	pub fn MessageBoxW(window: Handle, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

#[cfg_attr(
	target_arch = "x86",
	link(name = "gdi32", kind = "raw-dylib", import_name_type = "undecorated")
)]
#[cfg_attr(not(target_arch = "x86"), link(name = "gdi32", kind = "raw-dylib"))]
unsafe extern "system" {
	pub fn CreateFontW(
		height: i32,
		width: i32,
		escapement: i32,
		orientation: i32,
		weight: i32,
		italic: u32,
		underline: u32,
		strike_out: u32,
		charset: u32,
		out_precision: u32,
		clip_precision: u32,
		quality: u32,
		pitch_and_family: u32,
		face: *const u16,
	) -> Handle;
	pub fn CreateSolidBrush(colour: u32) -> Handle;
	pub fn CreateCompatibleDC(dc: Handle) -> Handle;
	pub fn DeleteDC(dc: Handle) -> i32;
	pub fn SetStretchBltMode(dc: Handle, mode: i32) -> i32;
	pub fn GetObjectW(object: Handle, count: i32, buffer: *mut c_void) -> i32;
	#[allow(clippy::too_many_arguments)]
	pub fn StretchBlt(
		dst: Handle,
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		src: Handle,
		sx: i32,
		sy: i32,
		sw: i32,
		sh: i32,
		rop: u32,
	) -> i32;
	pub fn DeleteObject(object: Handle) -> i32;
	pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
	pub fn SetBkMode(dc: Handle, mode: i32) -> i32;
	pub fn SetTextColor(dc: Handle, colour: u32) -> u32;
	pub fn GetDeviceCaps(dc: Handle, index: i32) -> i32;
	pub fn Ellipse(dc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
	pub fn GetStockObject(index: i32) -> Handle;
	pub fn StretchDIBits(
		dc: Handle,
		x_dest: i32,
		y_dest: i32,
		width_dest: i32,
		height_dest: i32,
		x_src: i32,
		y_src: i32,
		width_src: i32,
		height_src: i32,
		bits: *const c_void,
		info: *const BitmapInfoHeader,
		usage: u32,
		rop: u32,
	) -> i32;
}

#[cfg_attr(
	target_arch = "x86",
	link(name = "advapi32", kind = "raw-dylib", import_name_type = "undecorated")
)]
#[cfg_attr(not(target_arch = "x86"), link(name = "advapi32", kind = "raw-dylib"))]
unsafe extern "system" {
	pub fn RegOpenKeyExW(key: Handle, sub_key: *const u16, options: u32, access: u32, result: *mut Handle) -> i32;
	pub fn RegCreateKeyExW(
		key: Handle,
		sub_key: *const u16,
		reserved: u32,
		class: *const u16,
		options: u32,
		access: u32,
		security: *const c_void,
		result: *mut Handle,
		disposition: *mut u32,
	) -> i32;
	pub fn RegQueryValueExW(
		key: Handle,
		name: *const u16,
		reserved: *const u32,
		kind: *mut u32,
		data: *mut u8,
		size: *mut u32,
	) -> i32;
	pub fn RegSetValueExW(key: Handle, name: *const u16, reserved: u32, kind: u32, data: *const u8, size: u32) -> i32;
	pub fn RegDeleteValueW(key: Handle, name: *const u16) -> i32;
	pub fn RegCloseKey(key: Handle) -> i32;
}
