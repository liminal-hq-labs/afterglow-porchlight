// Typed settings for Porchlight: the keys, a backend trait, the registry and file backends, layering and migrations.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A standard settings backend in the shape of Tauri's config and store plugins: a per-app file in the operating system's own config folder
//! (on Linux `$XDG_CONFIG_HOME` or `~/.config`, on Windows `%APPDATA%`, on macOS `~/Library/Application Support`), typed `get` and `set`, defaults,
//! change events, a version with migrations and atomic writes. ReactOS's own convention is the registry, so the program uses a registry
//! backend that keeps the value names Porchlight has always used; both backends sit behind one trait, and [`Settings`] layers a machine
//! default or policy under a person's own values. No secrets and no telemetry: a key is one of a short list in [`Key`].
//!
//! - [`Key`], [`Value`]: the known keys, their types, scopes and defaults
//! - [`Backend`]: read and write one key; [`MemoryBackend`] and [`FileBackend`] (feature `std`) and [`RegistryBackend`]
//! - [`Settings`]: the layers, typed access, change events
//! - [`textfile`]: the settings file's format, its version and migrations

#![cfg_attr(not(any(test, feature = "std")), no_std)]

extern crate alloc;

pub mod key;
pub mod layers;
pub mod registry;
pub mod store;
pub mod textfile;

#[cfg(feature = "std")]
pub mod file;

pub use key::{Error, Key, Kind, Scope, Value};
pub use layers::{Backend, MemoryBackend, Settings};
pub use registry::{FakeRegistry, Registry, RegistryBackend, Root};
pub use store::{RoutedBackend, StoreBackend, TextFiles};
