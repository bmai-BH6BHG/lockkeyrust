//! 共享库：把 win32/config/devices/core/tray/cli 暴露给两个二进制入口。

pub mod cli;
pub mod config;
pub mod core;
pub mod devices;
pub mod tray;
pub mod win32;
