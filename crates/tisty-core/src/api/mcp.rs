//! MCP: an agent's door, the hooks and skills around its turns, and git as this computer has it.

pub use crate::{agent, hook_ran, hook_runs, hook_table, local_git, skill_runs};

pub mod hook_meter {
    pub use crate::hook_meter::{
        DAYS, Declared, Graded, Meter, Signal, SignalKind, measured, measured_with, read, read_with,
    };
}
