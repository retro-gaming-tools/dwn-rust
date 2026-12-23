//! Written by the recompiler: the hand-written files in `mods/`.
#![allow(warnings)]

#[path = "../mods/restart_disc.rs"]
pub mod restart_disc;
pub use restart_disc::*;
#[path = "../mods/tinsel_processes.rs"]
pub mod tinsel_processes;
pub use tinsel_processes::*;
