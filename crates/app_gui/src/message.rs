// //! UI messages.

// use std::path::PathBuf;

// /// UI messages.
// #[derive(Debug, Clone)]
// pub enum Message {
//     /// Navigate to import.
//     GoToImport,
//     /// Navigate to builder.
//     GoToBuilder,
//     /// Navigate to run.
//     GoToRun,

//     /// Open-file button pressed → pick + analyze.
//     PickFile,
//     /// File analysis finished.
//     FileLoaded(Result<LoadedFile, String>),

//     /// Add a new (empty) operation.
//     AddOperation,
//     /// Remove operation at index.
//     RemoveOperation(usize),
//     /// Toggle column selection on operation.
//     ToggleColumn(usize, usize),
//     /// Change operation kind.
//     SetKind(usize, usize), // op index, OpKind as usize
//     /// Change output name.
//     SetOutputName(usize, String),

//     /// Start the run.
//     RunWorkflow,
//     /// Run finished.
//     WorkflowDone(Result<crate::state::WorkflowSummary, String>),

//     /// File loaded + DB ready.
//     FileLoadedWrapped(Result<crate::app::LoadedFileWithDb, String>),

//     /// Set output file path.
//     SetOutputPath(String),
//     /// Select a sheet.
//     SelectSheet(String),
//     /// Sheet loaded payload (after selection).
//     SheetLoaded(Result<LoadedSheet, String>),

//     SheetLoadedWrapped(Result<Vec<crate::state::ColumnInfo>, String>),
// }

// /// File loaded payload.
// #[derive(Debug, Clone)]
// pub struct LoadedFile {
//     pub path: PathBuf,
//     pub upload_id: String,
//     pub columns: Vec<crate::state::ColumnInfo>,
//     pub sheets: Vec<String>,
//     pub selected_sheet: Option<String>,
// }

//! UI messages.

use std::path::PathBuf;

/// UI messages.
#[derive(Debug, Clone)]
pub enum Message {
    GoToImport,
    GoToBuilder,
    GoToRun,

    PickFile,
    FileLoadedWrapped(Result<crate::app::LoadedFileWithDb, String>),

    AddOperation,
    RemoveOperation(usize),
    ToggleColumn(usize, usize),
    SetKind(usize, usize),
    SetOutputName(usize, String),

    SetOutputPath(String),
    SelectSheet(String),
    SheetLoadedWrapped(Result<Vec<crate::state::ColumnInfo>, String>),

    RunWorkflow,
    WorkflowDone(Result<crate::state::WorkflowSummary, String>),
}

/// File loaded payload.
#[derive(Debug, Clone)]
pub struct LoadedFile {
    pub path: PathBuf,
    pub upload_id: String,
    pub columns: Vec<crate::state::ColumnInfo>,
    pub sheets: Vec<String>,
    pub selected_sheet: Option<String>,
}
