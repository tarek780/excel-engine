//! Schema screen.

use iced::widget::{button, column, text};
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;

/// Renders the schema screen.
pub fn view(_app: &App) -> Element<'_, Message> {
    column![
        text("Schema").size(28),
        text("Schema builder is wired in Phase 11 (post-MVP)."),
        button("Back").on_press(Message::GoHome),
        button("Next: Run").on_press(Message::GoToRun),
    ]
    .spacing(12)
    .padding(24)
    .width(Length::Fill)
    .into()
}
