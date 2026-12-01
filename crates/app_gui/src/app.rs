//! Iced application.

use std::path::PathBuf;
use std::sync::Arc;

use iced::{Element, Theme};

use crate::db::AppDb;
use crate::message::{LoadedFile, Message};
use crate::state::{ColumnInfo, OpKind, OperationSpec, Screen, WorkflowSummary};

/// Main application state.
pub struct App {
    /// Current screen.
    pub screen: Screen,
    /// Database handle (None until first use).
    pub db: Option<Arc<AppDb>>,
    /// Current upload id.
    pub upload_id: Option<String>,
    /// Current file.
    pub file: Option<PathBuf>,
    /// Discovered columns.
    pub columns: Vec<ColumnInfo>,
    /// Operations.
    pub ops: Vec<OperationSpec>,
    /// Output file path.
    pub output_path: Option<PathBuf>,
    /// Status text.
    pub status: String,
    /// Last result.
    pub last_result: Option<WorkflowSummary>,

    /// Available sheet names.
    pub sheets: Vec<String>,
    /// Currently selected sheet.
    pub selected_sheet: Option<String>,
}

impl App {
    /// Creates a new app.
    pub fn new() -> (Self, iced::Task<Message>) {
        (
            Self {
                screen: Screen::Import,
                db: None,
                upload_id: None,
                file: None,
                columns: Vec::new(),
                ops: Vec::new(),
                output_path: None,
                status: "Choose a file to begin.".to_string(),
                last_result: None,
                sheets: Vec::new(),
                selected_sheet: None,
            },
            iced::Task::none(),
        )
    }

    /// Handles a message.
    pub fn update(&mut self, msg: Message) -> iced::Task<Message> {
        match msg {
            // ─── Navigation ──────────────────────────────────────────
            Message::GoToImport => {
                self.screen = Screen::Import;
            }
            Message::GoToBuilder => {
                self.screen = Screen::Builder;
            }
            Message::GoToRun => {
                self.screen = Screen::Run;
            }

            // ─── File picking ────────────────────────────────────────
            Message::PickFile => {
                self.status = "Opening file dialog...".to_string();
                return iced::Task::perform(
                    async {
                        let picked = rfd::AsyncFileDialog::new()
                            .add_filter("Excel", &["xlsx", "xls"])
                            .pick_file()
                            .await;
                        let Some(handle) = picked else {
                            return Err("no file selected".to_string());
                        };
                        let path = handle.path().to_path_buf();
                        let (infos, sheets) =
                            crate::workflow::analyze_metadata(&path).map_err(|e| e.to_string())?;
                        let db_path = std::env::current_dir().unwrap_or_default().join("app.db");
                        let db = crate::db::open_shared(&db_path)
                            .await
                            .map_err(|e| e.to_string())?;
                        let filename = path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "unknown".into());
                        let upload_id = db
                            .save_upload(&filename, &infos)
                            .await
                            .map_err(|e| e.to_string())?;
                        Ok(LoadedFileWithDb {
                            loaded: LoadedFile {
                                path,
                                upload_id,
                                columns: infos,
                                sheets: sheets.clone(),
                                selected_sheet: sheets.first().cloned(),
                            },
                            db,
                        })
                    },
                    Message::FileLoadedWrapped,
                );
            }
            Message::FileLoadedWrapped(result) => match result {
                Ok(w) => {
                    self.db = Some(w.db);
                    self.file = Some(w.loaded.path.clone());
                    self.upload_id = Some(w.loaded.upload_id.clone());
                    self.columns = w.loaded.columns;
                    self.sheets = w.loaded.sheets;
                    self.selected_sheet = w.loaded.selected_sheet;
                    self.ops.clear();
                    self.status = format!(
                        "Loaded {} columns from sheet {:?}.",
                        self.columns.len(),
                        self.selected_sheet
                    );
                }
                Err(e) => {
                    self.status = format!("Load failed: {}", e);
                }
            },

            // ─── Sheet selection ─────────────────────────────────────
            Message::SelectSheet(name) => {
                self.selected_sheet = Some(name.clone());
                self.status = format!("Loading sheet {}...", name);
                let path = self.file.clone();
                let selected = Some(name.clone());
                return iced::Task::perform(
                    async move {
                        let path = path.ok_or_else(|| "no file".to_string())?;
                        let (_, _, infos, _) =
                            crate::workflow::analyze_sheet_by_name(&path, selected.as_deref())
                                .map_err(|e| e.to_string())?;
                        Ok::<_, String>(infos)
                    },
                    Message::SheetLoadedWrapped,
                );
            }
            Message::SheetLoadedWrapped(result) => match result {
                Ok(infos) => {
                    self.columns = infos;
                    self.ops.clear();
                    self.status = format!(
                        "Sheet {}: {} columns.",
                        self.selected_sheet.as_deref().unwrap_or("?"),
                        self.columns.len()
                    );
                }
                Err(e) => {
                    self.status = format!("Sheet load failed: {}", e);
                }
            },

            // ─── Operations builder ──────────────────────────────────
            Message::AddOperation => {
                self.ops.push(OperationSpec::new(OpKind::Sum));
            }
            Message::RemoveOperation(i) => {
                if i < self.ops.len() {
                    self.ops.remove(i);
                }
            }
            Message::ToggleColumn(op_i, col_i) => {
                if let Some(op) = self.ops.get_mut(op_i) {
                    if let Some(pos) = op.columns.iter().position(|&c| c == col_i) {
                        op.columns.remove(pos);
                    } else if op.columns.len() < op.kind.arity() {
                        op.columns.push(col_i);
                    }
                }
            }
            Message::SetKind(op_i, kind_i) => {
                if let Some(op) = self.ops.get_mut(op_i) {
                    if let Some(k) = OpKind::all().get(kind_i) {
                        op.kind = *k;
                        op.columns.clear();
                    }
                }
            }
            Message::SetOutputName(op_i, name) => {
                if let Some(op) = self.ops.get_mut(op_i) {
                    op.output_name = name;
                }
            }

            // ─── Run ─────────────────────────────────────────────────
            Message::SetOutputPath(p) => {
                self.output_path = if p.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(p))
                };
            }
            Message::RunWorkflow => {
                let (Some(input), Some(output)) = (self.file.clone(), self.output_path.clone())
                else {
                    self.status = "Need input file and output path.".to_string();
                    return iced::Task::none();
                };
                if self.ops.is_empty() {
                    self.status = "Add at least one operation.".to_string();
                    return iced::Task::none();
                }
                let ops = self.ops.clone();
                let db = self.db.clone();
                let upload_id = self.upload_id.clone();
                let selected_sheet = self.selected_sheet.clone();
                self.status = "Running...".to_string();
                return iced::Task::perform(
                    async move {
                        let summary = crate::workflow::run_ops(
                            &input,
                            &output,
                            &ops,
                            selected_sheet.as_deref(),
                        )
                        .await
                        .map_err(|e| e.to_string())?;
                        if let (Some(db), Some(upload_id)) = (db, upload_id) {
                            let _ = db.save_operations(&upload_id, &ops).await;
                        }
                        Ok::<_, String>(summary)
                    },
                    Message::WorkflowDone,
                );
            }
            Message::WorkflowDone(result) => match result {
                Ok(s) => {
                    self.status = format!(
                        "Done: {} rows, {} errors, {} unsupported.",
                        s.rows_out, s.errors, s.unsupported
                    );
                    self.last_result = Some(s);
                }
                Err(e) => {
                    self.status = format!("Failed: {}", e);
                }
            },
        }
        iced::Task::none()
    }

    /// Renders the current screen.
    pub fn view(&self) -> Element<'_, Message> {
        match self.screen {
            Screen::Import => crate::views::import::view(self),
            Screen::Builder => crate::views::builder::view(self),
            Screen::Run => crate::views::run::view(self),
        }
    }

    /// Theme.
    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    /// Entry point.
    pub fn run() -> iced::Result {
        iced::application("Excel Engine", App::update, App::view)
            .theme(App::theme)
            .run_with(App::new)
    }
}

/// Convenience.
pub fn run() -> iced::Result {
    App::run()
}

/// Payload for `FileLoadedWrapped`.
#[derive(Debug, Clone)]
pub struct LoadedFileWithDb {
    /// Loaded file info.
    pub loaded: LoadedFile,
    /// Database handle.
    pub db: Arc<AppDb>,
}
