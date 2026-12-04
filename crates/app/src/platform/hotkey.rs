//! A key that works in every program (#293): [`Chord`], why it can fail ([`HotkeyError`]) and,
//! on Windows, registering one. The registration is dropped to give the key back.

pub(crate) use arke_platform::hotkey::{Chord, HotkeyError};

#[cfg(all(windows, feature = "plugins"))]
pub(crate) use super::windows::hotkey::Registration;
#[cfg(windows)]
pub(crate) use super::windows::hotkey::register;
