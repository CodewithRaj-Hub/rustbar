//! Windows calls for Rust Bar. Draws nothing, decides nothing pure.
//! Only DLLs that ship with Windows are linked; there is no network code.

pub mod apps;
pub mod audio;
pub mod clipboard;
pub mod configio;
pub mod ffi;
pub mod store;
pub mod sysmon;
pub mod taskbar;
pub mod util;
