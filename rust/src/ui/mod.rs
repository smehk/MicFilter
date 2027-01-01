//! Interface : fenêtre, menus, icône de notification, essai vocal et mise à jour.

pub mod art;
pub mod data;
pub mod gdi;
pub mod panel;
pub mod popup;
pub mod preview;
pub mod system;
mod window;

pub use window::{run, signal_quit};
