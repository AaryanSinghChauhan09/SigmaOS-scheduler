#![deny(unsafe_code)]
//! SigmaOS Scheduler
//!
//! CPU scheduling implementation inspired by Linux kernel CFS and EEVDF

pub mod affinity;
pub mod cfs;
pub mod deadline;
pub mod eevdf;
pub mod load_balance;
pub mod policy;
pub mod realtime;
pub mod runqueue;
#[allow(unsafe_code)] // lock-free MPSC queue + raw ptr copies
pub mod scheduler;
pub mod sigmataskscheduler;
pub mod task;

pub use affinity::*;
pub use load_balance::*;
pub use policy::*;
pub use realtime::*;
pub use runqueue::*;
pub use scheduler::*;
pub use task::*;

/// Module extracted from the SigmaOS-system monolith.
pub mod scheduler_manager;

/// Module extracted from the SigmaOS-system monolith.
pub mod task_scheduler;
