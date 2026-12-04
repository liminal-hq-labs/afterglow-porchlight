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

// Windows.
pub const WS_OVERLAPPED: u32 = 0;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const CW_USEDEFAULT: i32 = i32::MIN;
pub const SW_SHOW: i32 = 5;
pub const IDC_ARROW: usize = 32512;
pub const COLOR_BTNFACE: usize = 15;
pub const GWL_USERDATA: i32 = -21;

// Messages.
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const VK_ESCAPE: usize = 0x1B;

// DrawText.
pub const DT_WORDBREAK: u32 = 0x0010;
pub const DT_NOPREFIX: u32 = 0x0800;
pub const DT_LEFT: u32 = 0;

/// The start of a `CREATESTRUCTW`, which is all `WM_CREATE` needs: the pointer given to `CreateWindowExW`.
#[repr(C)]
pub struct CreateStruct {
	pub create_params: *const c_void,
}

#[repr(C)]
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

#[cfg_attr(
	target_arch = "x86",
	link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")
)]
#[cfg_attr(not(target_arch = "x86"), link(name = "kernel32", kind = "raw-dylib"))]
unsafe extern "system" {
	pub fn ExitProcess(code: u32) -> !;
	pub fn GetModuleHandleW(name: *const u16) -> Handle;
	pub fn GetCommandLineW() -> *const u16;
	pub fn GetProcessHeap() -> Handle;
	pub fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut c_void;
	pub fn HeapReAlloc(heap: Handle, flags: u32, block: *mut c_void, bytes: usize) -> *mut c_void;
	pub fn HeapFree(heap: Handle, flags: u32, block: *mut c_void) -> i32;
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
	pub fn AdjustWindowRectEx(rect: *mut Rect, style: u32, menu: i32, ex_style: u32) -> i32;
	pub fn DefWindowProcW(window: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
	pub fn ShowWindow(window: Handle, command: i32) -> i32;
	pub fn UpdateWindow(window: Handle) -> i32;
	pub fn GetMessageW(message: *mut Message, window: Handle, min: u32, max: u32) -> i32;
	pub fn TranslateMessage(message: *const Message) -> i32;
	pub fn DispatchMessageW(message: *const Message) -> isize;
	pub fn PostQuitMessage(code: i32);
	pub fn SetTimer(window: Handle, id: usize, milliseconds: u32, procedure: *const c_void) -> usize;
	pub fn SetWindowLongW(window: Handle, index: i32, value: isize) -> isize;
	pub fn GetWindowLongW(window: Handle, index: i32) -> isize;
	pub fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
	pub fn BeginPaint(window: Handle, paint: *mut PaintStruct) -> Handle;
	pub fn EndPaint(window: Handle, paint: *const PaintStruct) -> i32;
	pub fn GetClientRect(window: Handle, rect: *mut Rect) -> i32;
	pub fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
	pub fn DrawTextW(dc: Handle, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
}
