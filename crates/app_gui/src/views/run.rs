//! Run screen.

use iced::widget::{button, column, row, scrollable, text, text_input};
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;

/// Renders the run screen.
pub fn view(app: &App) -> Element<'_, Message> {
    let output_display = app
        .output_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let mut col = column![
        text("Run").size(28),
        text(&app.status),
        text("Output file path:"),
        text_input("/tmp/out.xlsx", &output_display).on_input(|s| { Message::SetOutputPath(s) }),
        row![
            button("Run").on_press(Message::RunWorkflow),
            button("Back: Builder").on_press(Message::GoToBuilder),
        ]
        .spacing(8),
    ]
    .spacing(12)
    .padding(24)
    .width(Length::Fill);

    if let Some(s) = &app.last_result {
        col = col.push(text(format!("Output: {}", s.output_path.display())));
        for (i, line) in s.step_outputs.iter().enumerate() {
            col = col.push(text(format!("step {}: {}", i, line)));
        }
    }
    scrollable(col).into()
}
