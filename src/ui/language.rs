use crate::app::App;
use crate::i18n::Language;
use crate::ui::art;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let lang = app.config.language;
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(2),
            Constraint::Length(8),
            Constraint::Min(3),
        ])
        .split(area);

    // Animated logo
    let shimmer_colors = [Color::Cyan, Color::LightBlue, Color::Magenta, Color::LightCyan];
    let logo_lines: Vec<Line> = art::LOGO
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let color = shimmer_colors[((app.tick as usize / 5) + idx) % shimmer_colors.len()];
            Line::from(Span::styled(
                *line,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ))
        })
        .collect();
    f.render_widget(
        Paragraph::new(logo_lines).alignment(Alignment::Center),
        rows[0],
    );

    // Bilingual prompt title
    let title = Line::from(vec![
        Span::styled(
            "Выберите язык интерфейса",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   │   ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            "Choose your language",
            Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
        ),
    ]);
    f.render_widget(
        Paragraph::new(title).alignment(Alignment::Center),
        rows[1],
    );

    // Centered two-card selector
    let outer = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(15),
            Constraint::Percentage(33),
            Constraint::Length(4),
            Constraint::Percentage(33),
            Constraint::Percentage(15),
        ])
        .split(rows[2]);

    let options = [
        (
            Language::Ru,
            "🇷🇺  Русский",
            "Весь интерфейс, мастер настройки,\nпресеты, подсказки и уведомления",
            "ВЫБРАНО",
        ),
        (
            Language::En,
            "🇬🇧  English",
            "Full UI, setup wizard, presets,\nhints, and status notifications",
            "SELECTED",
        ),
    ];

    for (idx, (opt_lang, heading, desc, sel_title)) in options.iter().enumerate() {
        let selected = lang == *opt_lang;
        let area_idx = if idx == 0 { 1 } else { 3 };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(if selected {
                BorderType::Double
            } else {
                BorderType::Rounded
            })
            .border_style(Style::default().fg(if selected {
                Color::Cyan
            } else {
                Color::DarkGray
            }))
            .title(if selected {
                format!(" ✦ {sel_title} ")
            } else {
                String::new()
            });

        let mut lines = vec![Line::from("")];
        lines.push(Line::from(Span::styled(
            format!("{} {}", if selected { "▸" } else { " " }, heading),
            Style::default()
                .fg(if selected { Color::Cyan } else { Color::Gray })
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        for d in desc.split('\n') {
            lines.push(Line::from(Span::styled(
                d,
                Style::default().fg(if selected { Color::White } else { Color::DarkGray }),
            )));
        }

        f.render_widget(
            Paragraph::new(lines).block(block).alignment(Alignment::Center),
            outer[area_idx],
        );
    }

    let hint = Line::from(vec![
        Span::styled(
            lang.pick(
                "Можно изменить в любой момент в Настройках ([e] → Язык)",
                "You can change this anytime in Settings ([e] → Language)",
            ),
            Style::default().fg(Color::DarkGray),
        ),
    ]);
    f.render_widget(
        Paragraph::new(vec![Line::from(""), hint]).alignment(Alignment::Center),
        rows[3],
    );
}
