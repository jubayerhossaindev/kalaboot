//! KalaBoot — Bootable USB Creator (native Windows GUI).
//!
//! The GUI is Windows-only. On any other OS the binary explains that and
//! exits — it never pretends the Win32 GUI runs on Linux.
//!
//! `state` / `theme` are the platform-independent GUI logic (unit-tested
//! on Linux); they are only compiled on Windows or for tests, so the
//! Linux stub binary does not carry them as dead code.
//!
//! GUI subsystem: double-clicking the exe must not open a console
//! window (Rufus behaves the same). Tests keep the console so
//! test output stays visible.
//! The attribute is Windows-only; other targets ignore it.
#![cfg_attr(not(test), windows_subsystem = "windows")]

#[cfg(any(windows, test))]
mod darkmode_ext;
#[cfg(any(windows, test))]
mod dialogs_ext;
#[cfg(windows)]
mod dism;
#[cfg(any(windows, test))]
mod dwm;
#[cfg(any(windows, test))]
mod i18n;
#[cfg(any(windows, test))]
mod locales;
#[cfg(any(windows, test))]
mod state;
#[cfg(windows)]
mod subclass;
#[cfg(any(windows, test))]
mod taskbar;
#[cfg(any(windows, test))]
mod theme;
#[cfg(any(windows, test))]
mod uia;
#[cfg(any(windows, test))]
mod wue_ext;

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod dialogs;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod winutil;

#[cfg(windows)]
fn main() {
    std::process::exit(app::run());
}

#[cfg(not(windows))]
fn main() {
    println!("KalaBoot GUI needs Windows.");
    println!("This binary is the native Win32 GUI (kalaboot-windows).");
    println!("Build it on Windows with: cargo build --release");
    println!("The Windows GUI does not run on Linux.");
}
