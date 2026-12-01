//! Welcome screen.

use iced::widget::{button, column, text};
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;

/// Renders the welcome screen.
pub fn view(_app: &App) -> Element<'_, Message> {
    column![
        text("Excel Engine").size(32),
        text("Generic, user-driven Excel processing.").size(16),
        button("Import").on_press(Message::GoToImport),
        button("Schema").on_press(Message::GoToSchema),
        button("Run").on_press(Message::GoToRun),
    ]
    .spacing(12)
    .padding(24)
    .width(Length::Fill)
    .into()
}
