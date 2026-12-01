//! GUI (Iced) — Import → Builder → Run.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod app;
pub mod db;
pub mod message;
pub mod state;
pub mod views;
pub mod workflow;

pub use app::{App, run};
pub use message::Message;
pub use state::{ColumnInfo, OpKind, OperationSpec, Screen, WorkflowSummary};
