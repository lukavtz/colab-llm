use crate::app::{App, OAuthModal};
use crate::pipeline::StepState;
use crate::ui::{art, centered_rect};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(11), Constraint::Min(6)])
        .split(area);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(26)])
        .split(cols[0]);

    let lang = app.config.language;
    // Step list
    let elapsed = app
        .deploy_started
        .map(|s| match lang {
            crate::i18n::Language::Ru => format!("{}с", s.elapsed().as_secs()),
            crate::i18n::Language::En => format!("{}s", s.elapsed().as_secs()),
        })
        .unwrap_or_default();

    let mut step_lines = Vec::new();
    for step in &app.steps {
        let (icon, color) = match step.state {
            StepState::Pending => ("○", Color::DarkGray),
            StepState::Running => (art::spinner(app.tick), Color::Yellow),
            StepState::Done => ("✓", Color::Green),
            StepState::Failed => ("✗", Color::Red),
            StepState::Skipped => ("–", Color::DarkGray),
        };
        let mut spans = vec![
            Span::styled(format!("  {icon} "), Style::default().fg(color).add_modifier(Modifier::BOLD)),
            Span::styled(
                step.title,
                Style::default().fg(match step.state {
                    StepState::Running => Color::White,
                    StepState::Done => Color::Green,
                    StepState::Failed => Color::Red,
                    _ => Color::Gray,
                }),
            ),
        ];
        if let Some(ref d) = step.detail {
            spans.push(Span::styled(format!("  ({d})"), Style::default().fg(Color::DarkGray)));
        }
        step_lines.push(Line::from(spans));
    }

    if let Some(ref err) = app.deploy_failed {
        step_lines.push(Line::from(""));
        step_lines.push(Line::from(Span::styled(
            match lang {
                crate::i18n::Language::Ru => format!("  Ошибка: {err}"),
                crate::i18n::Language::En => format!("  Failed: {err}"),
            },
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));
    }

    let steps_block = Block::default()
        .title(format!(
            " {}  [{elapsed}] ",
            lang.pick("Пайплайн развёртывания", "Deploy Pipeline")
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if app.deploy_failed.is_some() {
            Color::Red
        } else {
            Color::Cyan
        }));
    f.render_widget(Paragraph::new(step_lines).block(steps_block), top[0]);

    // Animated Orbit ASCII Art
    let frame = art::ORBIT_FRAMES[(app.tick as usize / 2) % art::ORBIT_FRAMES.len()];
    let mut orb_lines: Vec<Line> = vec![Line::from("")];
    for l in frame {
        orb_lines.push(Line::from(Span::styled(
            *l,
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )));
    }
    let shimmer = art::shimmer_text(
        lang.pick("Выделяю GPU...", "Provisioning GPU..."),
        app.tick,
    );
    let shimmer_spans: Vec<Span> = shimmer
        .into_iter()
        .map(|(ch, bright)| {
            Span::styled(
                ch.to_string(),
                Style::default().fg(if bright { Color::White } else { Color::DarkGray }),
            )
        })
        .collect();
    orb_lines.push(Line::from(""));
    orb_lines.push(Line::from(shimmer_spans));

    let orb_block = Block::default()
        .title(" Colab VM ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(
        Paragraph::new(orb_lines).block(orb_block).alignment(Alignment::Center),
        top[1],
    );

    // Live scrollable tail of logs
    let log_height = cols[1].height.saturating_sub(2) as usize;
    let total = app.logs.len();
    let start = total.saturating_sub(log_height);
    let log_lines: Vec<Line> = app
        .logs
        .iter()
        .skip(start)
        .map(|l| {
            let color = if l.contains("ERROR") || l.contains("Error") || l.contains("failed") {
                Color::Red
            } else if l.starts_with("$ ") {
                Color::Cyan
            } else if l.contains("READY") || l.contains("Done") || l.contains("OK") {
                Color::Green
            } else {
                Color::Gray
            };
            Line::from(Span::styled(format!(" {l}"), Style::default().fg(color)))
        })
        .collect();

    let log_block = Block::default()
        .title(lang.pick(" Живой вывод ", " Live Output "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(
        Paragraph::new(log_lines).block(log_block).wrap(Wrap { trim: false }),
        cols[1],
    );
}

pub fn render_oauth_modal(f: &mut Frame, app: &App, oauth: &OAuthModal, area: Rect) {
    let popup = centered_rect(80, 48, area);
    f.render_widget(Clear, popup);

    let lang = app.config.language;
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            lang.pick(
                "Требуется авторизация Google Colab OAuth",
                "Google Colab OAuth Authorization Required",
            ),
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            lang.pick(
                "1. Открой эту ссылку в браузере (жми [Ctrl+Y] чтобы скопировать):",
                "1. Open this URL in your browser (press [Ctrl+Y] to copy URL):",
            ),
            Style::default().fg(Color::Gray),
        )),
        Line::from(Span::styled(
            oauth.url.clone(),
            Style::default().fg(Color::Blue),
        )),
        Line::from(""),
        Line::from(Span::styled(
            lang.pick(
                "2. Вставь код авторизации ниже и нажми [Enter]:",
                "2. Paste the authorization code below and press [Enter]:",
            ),
            Style::default().fg(Color::Gray),
        )),
        Line::from(Span::styled(
            format!("> {}{}", oauth.input, if (app.tick / 4).is_multiple_of(2) { "█" } else { " " }),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
    ];

    let block = Block::default()
        .title(lang.pick(" Вход в Google ", " Google Sign-In "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    f.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: false }),
        popup,
    );
}
