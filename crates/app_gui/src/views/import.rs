//! Import screen.

use iced::widget::{button, column, text};
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;

/// Renders the import screen.
pub fn view(app: &App) -> Element<'_, Message> {
    let mut col = column![
        text("Import").size(28),
        text(&app.status),
        button("Open Excel file").on_press(Message::PickFile),
    ]
    .spacing(12)
    .padding(24)
    .width(Length::Fill);

    if !app.columns.is_empty() {
        col = col.push(text("Discovered columns:").size(20));
        for c in &app.columns {
            col = col.push(text(format!(
                "  [{}] {} ({})",
                c.index, c.name, c.data_type
            )));
        }
        col = col.push(button("Next: Builder").on_press(Message::GoToBuilder));
    }
    col.into()
}
