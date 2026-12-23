use crate::app::{App, SETTINGS_FIELDS};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(3)])
        .split(area);

    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        format!(
            "  Editing preset: {}  (saved to ~/.config/colab-llm/config.toml)",
            app.config.active_preset().name
        ),
        Style::default().fg(Color::DarkGray),
    )));
    lines.push(Line::from(""));

    for (i, field) in SETTINGS_FIELDS.iter().enumerate() {
        let selected = i == app.settings_idx;
        let pointer = if selected { "▸ " } else { "  " };
        let val = if selected && app.editing {
            format!("{}█", app.edit_buf)
        } else {
            app.field_value(field.kind)
        };
        let label_style = if selected {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        let val_style = if selected && app.editing {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else if selected {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        lines.push(Line::from(vec![
            Span::styled(format!("{pointer}{:<22}", field.label), label_style),
            Span::styled(val, val_style),
        ]));
    }

    let block = Block::default()
        .title(" Settings & Presets ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(lines).block(block), chunks[0]);

    let help = if app.editing {
        "  Editing mode: type value, [Enter] save, [Esc] cancel"
    } else {
        "  Tip: For friends, set llama-server URL to a GitHub Release so Colab downloads it in 2s instead of uploading 80 MB."
    };
    let tip_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            help,
            Style::default().fg(if app.editing { Color::Yellow } else { Color::DarkGray }),
        )))
        .block(tip_block),
        chunks[1],
    );
}
