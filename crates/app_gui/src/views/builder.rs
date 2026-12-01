//! Builder screen.

use iced::widget::{button, column, pick_list, row, scrollable, text, text_input};
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;
use crate::state::OpKind;

/// Renders the builder screen.
pub fn view(app: &App) -> Element<'_, Message> {
    let mut col = column![
        text("Builder").size(28),
        text(&app.status),
        button("Add operation").on_press(Message::AddOperation),
    ]
    .spacing(12)
    .padding(24)
    .width(Length::Fill);

    for (i, op) in app.ops.iter().enumerate() {
        col = col.push(
            column![
                text(format!("Operation #{}", i + 1)).size(20),
                row![
                    text("Kind:"),
                    pick_list(OpKind::all(), Some(op.kind), move |k| Message::SetKind(
                        i,
                        OpKind::all().iter().position(|x| *x == k).unwrap_or(0)
                    ))
                ]
                .spacing(8),
                text("Columns (click to toggle):"),
                column(
                    app.columns
                        .iter()
                        .map(|c| {
                            let selected = op.columns.contains(&c.index);
                            let label = if selected {
                                format!("[x] {} ({})", c.name, c.data_type)
                            } else {
                                format!("[ ] {} ({})", c.name, c.data_type)
                            };
                            button(text(label))
                                .on_press(Message::ToggleColumn(i, c.index))
                                .into()
                        })
                        .collect::<Vec<iced::Element<'_, Message>>>()
                )
                .spacing(4),
                row![
                    text("Output name:"),
                    text_input("e.g. total_amount", &op.output_name)
                        .on_input(move |s| Message::SetOutputName(i, s))
                ]
                .spacing(8),
                button("Remove").on_press(Message::RemoveOperation(i)),
            ]
            .spacing(8)
            .padding(12),
        );
    }

    col = col.push(
        row![
            button("Back: Import").on_press(Message::GoToImport),
            button("Next: Run").on_press(Message::GoToRun),
        ]
        .spacing(8),
    );

    scrollable(col).into()
}
