// The Porchlight page model: a TOML subset parser, the page types, conditions, lints and descriptions, `no_std` with `alloc`.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The model of a Porchlight tour. The ReactOS program links it (it has no standard library), and the host checker `porchlight-pages`
//! and the tests use it with std.
//!
//! - [`toml`]: a strict TOML subset parser that keeps line numbers
//! - [`pages`]: the page types, validation (`Pages::parse`) and `describe`
//! - [`window`]: the arithmetic and text of the paged window, and the command-line switches
//! - [`art`]: the window's left band, the Dusk landscape drawn in code
//! - [`language`]: which language file to show for a system language and a saved choice
//! - [`lint`]: the checks that need the machine: whether an image exists, whether an action may run, whether the text will fit

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod art;
pub mod language;
pub mod lint;
pub mod pages;
pub mod toml;
pub mod window;

pub use pages::{Action, Page, Pages, Welcome, When, describe};
pub use toml::Problem;
