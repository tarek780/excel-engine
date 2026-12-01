//! Storage — SQLite repository and snapshot loader.
//!
//! Phase 8.
//!
//! Per D060 and ARCHITECTURE §14:
//! - `save_run_state` is atomic and enforces FK.
//! - `InMemory` is never persisted (it becomes `Repository`).
//! - `RepositorySnapshotLoader` rejects `InMemory` with `SchemaMismatch`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

mod encode;
pub mod error;
pub mod repo;
pub mod snapshot_loader;

pub use error::StorageError;
pub use repo::SqliteRepo;
pub use snapshot_loader::RepositorySnapshotLoader;