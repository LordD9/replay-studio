//! The Windows desktop app: the Studio window, a tray icon and the first-run wizard, around the agent and,
//! in all-in-one mode, the server.

pub mod app;
pub mod services;
pub mod settings;
pub mod token;
pub mod tray;
pub mod upstream;
mod window;

pub use window::run;
