pub mod art;
mod dashboard;
mod deploy;
mod home;
pub mod image_studio;
mod language;
mod settings;
pub mod wizard;

use crate::app::{App, Screen};
use crate::i18n::Language;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    render_header(f, app, chunks[0]);

    match app.screen {
        Screen::Language => language::render(f, app, chunks[1]),
        Screen::Wizard => wizard::render(f, app, chunks[1]),
        Screen::Home => home::render(f, app, chunks[1]),
        Screen::Settings => settings::render(f, app, chunks[1]),
        Screen::Deploy => deploy::render(f, app, chunks[1]),
        Screen::Dashboard => dashboard::render(f, app, chunks[1]),
        Screen::ImageStudio => image_studio::render(f, app, chunks[1]),
    }

    render_footer(f, app, chunks[2]);

    if let Some(ref oauth) = app.oauth_modal {
        deploy::render_oauth_modal(f, app, oauth, area);
    } else if app.quit_modal {
        render_quit_modal(f, app.config.language, area);
    }
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let lang = app.config.language;
    let screen_label = match app.screen {
        Screen::Language => lang.pick("ВЫБОР ЯЗЫКА", "LANGUAGE"),
        Screen::Wizard => lang.pick("МАСТЕР НАСТРОЙКИ", "SETUP WIZARD"),
        Screen::Home => lang.pick("БЫСТРЫЙ ЗАПУСК", "QUICK LAUNCH"),
        Screen::Settings => lang.pick("НАСТРОЙКИ", "SETTINGS"),
        Screen::Deploy => lang.pick("РАЗВЁРТЫВАНИЕ", "DEPLOYING"),
        Screen::Dashboard => lang.pick("ДАШБОРД", "LIVE DASHBOARD"),
        Screen::ImageStudio => lang.pick("СТУДИЯ КАРТИНОК", "IMAGE STUDIO"),
    };

    let wave = art::pulse_wave(app.tick, 10);
    let status_dot = match app.screen {
        Screen::Dashboard | Screen::ImageStudio => Span::styled(
            lang.pick("● ОНЛАЙН ", "● LIVE "),
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        ),
        Screen::Deploy if app.deploy_running => Span::styled(
            format!("{} {} ", art::spinner(app.tick), lang.pick("ЗАНЯТ", "BUSY")),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        _ => Span::styled(
            lang.pick("○ ОЖИДАНИЕ ", "○ IDLE "),
            Style::default().fg(Color::DarkGray),
        ),
    };

    let sess_label = match lang {
        Language::Ru => format!("сессия: {}", app.config.session_name),
        Language::En => format!("session: {}", app.config.session_name),
    };
    let line = Line::from(vec![
        Span::styled("  colab-llm ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
        Span::styled(screen_label, Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
        Span::raw("   "),
        status_dot,
        Span::styled(wave, Style::default().fg(Color::Cyan)),
        Span::raw("   "),
        Span::styled(sess_label, Style::default().fg(Color::DarkGray)),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    let p = Paragraph::new(line).block(block).alignment(Alignment::Left);
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let content = if let Some(toast) = app.active_toast() {
        Line::from(vec![
            Span::styled("  ✦ ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(toast, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ])
    } else {
        let lang = app.config.language;
        let is_img = app.config.active_preset().kind == crate::config::PresetKind::Image;
        let hints: &[(&str, &str)] = match (lang, app.screen) {
            (Language::Ru, Screen::Language) => &[
                ("←/→", "выбор языка"),
                ("Enter", "продолжить"),
                ("q", "выход"),
            ],
            (Language::En, Screen::Language) => &[
                ("←/→", "choose language"),
                ("Enter", "continue"),
                ("q", "quit"),
            ],
            (Language::Ru, Screen::Wizard) => &[
                ("←/→", "выбор"),
                ("e", "изменить"),
                ("p/w/g", "перекл./ключ"),
                ("Enter", "далее/готово"),
                ("Esc", "назад"),
            ],
            (Language::En, Screen::Wizard) => &[
                ("←/→", "choose"),
                ("e", "edit"),
                ("p/w/g", "toggle/regen"),
                ("Enter", "next/finish"),
                ("Esc", "back"),
            ],
            (Language::Ru, Screen::Home) if is_img && app.base_url.is_some() => &[
                ("←/→", "пресет"),
                ("i", "студия"),
                ("d", "дашборд"),
                ("Enter", "перезапуск"),
                ("e", "настройки"),
                ("q", "выход"),
            ],
            (Language::En, Screen::Home) if is_img && app.base_url.is_some() => &[
                ("←/→", "preset"),
                ("i", "image studio"),
                ("d", "dashboard"),
                ("Enter", "redeploy"),
                ("e", "settings"),
                ("q", "quit"),
            ],
            (Language::Ru, Screen::Home) => &[
                ("←/→", "пресет"),
                ("Enter", "запуск"),
                ("d", "дашборд"),
                ("e", "настройки"),
                ("w", "мастер"),
                ("q", "выход"),
            ],
            (Language::En, Screen::Home) => &[
                ("←/→", "preset"),
                ("Enter", "launch"),
                ("d", "dashboard"),
                ("e", "settings"),
                ("w", "wizard"),
                ("q", "quit"),
            ],
            (Language::Ru, Screen::Settings) => &[
                ("↑/↓", "пункт"),
                ("←/→", "изменить"),
                ("Enter", "ввод"),
                ("g", "новый ключ"),
                ("Esc", "назад"),
            ],
            (Language::En, Screen::Settings) => &[
                ("↑/↓", "move"),
                ("←/→", "cycle/toggle"),
                ("Enter", "edit"),
                ("g", "regen key"),
                ("Esc", "back"),
            ],
            (Language::Ru, Screen::Deploy) => &[
                ("Esc", "назад (если остановлено)"),
                ("q", "выход"),
            ],
            (Language::En, Screen::Deploy) => &[
                ("Esc", "back (if stopped)"),
                ("q", "quit"),
            ],
            (Language::Ru, Screen::ImageStudio) => &[
                ("↑/↓", "поле"),
                ("←/→", "менять"),
                ("Enter", "ввод"),
                ("g", "генерация"),
                ("o", "открыть PNG"),
                ("y", "путь"),
                ("Esc", "дашборд"),
            ],
            (Language::En, Screen::ImageStudio) => &[
                ("↑/↓", "field"),
                ("←/→", "adjust"),
                ("Enter", "edit"),
                ("g", "generate"),
                ("o", "open PNG"),
                ("y", "copy path"),
                ("Esc", "dashboard"),
            ],
            (Language::Ru, Screen::Dashboard) if is_img => &[
                ("i", "студия"),
                ("c", "URL"),
                ("k", "ключ"),
                ("r", "перезапуск"),
                ("w", "keep-alive"),
                ("s", "стоп VM"),
                ("q", "выход"),
            ],
            (Language::En, Screen::Dashboard) if is_img => &[
                ("i", "image studio"),
                ("c", "copy URL"),
                ("k", "copy key"),
                ("r", "reconfigure"),
                ("w", "keep-alive"),
                ("s", "stop VM"),
                ("q", "quit"),
            ],
            (Language::Ru, Screen::Dashboard) => &[
                ("c", "URL"),
                ("k", "ключ"),
                ("p", "открыть pi"),
                ("r", "перезапуск"),
                ("w", "keep-alive"),
                ("s", "стоп VM"),
                ("q", "выход"),
            ],
            (Language::En, Screen::Dashboard) => &[
                ("c", "copy URL"),
                ("k", "copy key"),
                ("p", "open pi"),
                ("r", "reconfigure"),
                ("w", "keep-alive"),
                ("s", "stop VM"),
                ("q", "quit"),
            ],
        };
        let mut spans = vec![Span::raw("  ")];
        for (i, (k, label)) in hints.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled("   ", Style::default()));
            }
            spans.push(Span::styled(
                format!("[{k}]"),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(format!(" {label}"), Style::default().fg(Color::Gray)));
        }
        Line::from(spans)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(content).block(block), area);
}

fn render_quit_modal(f: &mut Frame, lang: Language, area: Rect) {
    let popup = centered_rect(58, 28, area);
    f.render_widget(Clear, popup);

    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            lang.pick(
                "Оставить Google Colab VM запущенной?",
                "Leave Google Colab VM running?",
            ),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [y] ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(lang.pick(
                "Оставить VM в фоне и выйти",
                "Keep VM running in background & quit",
            )),
        ]),
        Line::from(vec![
            Span::styled("  [s] ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw(lang.pick(
                "Остановить VM (colab stop) и выйти",
                "Stop VM (colab stop) & quit",
            )),
        ]),
        Line::from(vec![
            Span::styled("  [Esc] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(lang.pick("Отмена", "Cancel")),
        ]),
    ];

    let block = Block::default()
        .title(lang.pick(" Выход ", " Quit "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    f.render_widget(Paragraph::new(text).block(block).alignment(Alignment::Center), popup);
}

pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, OAuthModal, Screen};
    use crate::colab::VmMetrics;
    use crate::config::AppConfig;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    #[test]
    fn render_all_screens_without_panic() {
        for lang in [Language::Ru, Language::En] {
            for (w, h) in [(80, 24), (120, 35)] {
                let backend = TestBackend::new(w, h);
                let mut terminal = Terminal::new(backend).unwrap();
                let cfg = AppConfig {
                    language: lang,
                    ..Default::default()
                };
                let mut app = App::new(cfg);

                // Language picker (first launch)
                app.screen = Screen::Language;
                terminal.draw(|f| render(f, &app)).unwrap();

                // Wizard (all 4 steps)
                app.screen = Screen::Wizard;
                for step in 0..wizard::WIZARD_STEPS {
                    app.wizard_step = step;
                    terminal.draw(|f| render(f, &app)).unwrap();
                }

                // Home
                app.screen = Screen::Home;
                terminal.draw(|f| render(f, &app)).unwrap();

                // Settings (normal + editing)
                app.screen = Screen::Settings;
                terminal.draw(|f| render(f, &app)).unwrap();
                app.editing = true;
                app.edit_buf = "qwen4-test".into();
                terminal.draw(|f| render(f, &app)).unwrap();
                app.editing = false;

                // Deploy + OAuth modal
                app.begin_deploy();
                app.push_log("$ colab new -s qwen4 --gpu T4");
                terminal.draw(|f| render(f, &app)).unwrap();
                app.oauth_modal = Some(OAuthModal {
                    url: "https://accounts.google.com/o/oauth2/auth?example".into(),
                    input: "4/testcode".into(),
                });
                terminal.draw(|f| render(f, &app)).unwrap();
                app.oauth_modal = None;

                // Dashboard (with metrics) + Quit modal
                app.screen = Screen::Dashboard;
                app.base_url = Some("https://example.trycloudflare.com/v1".into());
                app.metrics = Some(VmMetrics {
                    gpu_name: "Tesla T4".into(),
                    vram_used_mb: 14017,
                    vram_total_mb: 15360,
                    ram_used_gb: 4.6,
                    ram_total_gb: 12.7,
                    llama_pid: Some(5334),
                    tunnel_pid: Some(3593),
                    llama_healthy: true,
                    base_url: Some("https://example.trycloudflare.com/v1".into()),
                    last_prompt_tps: Some(360.6),
                    last_gen_tps: Some(22.1),
                });
                app.pi_updated = true;
                terminal.draw(|f| render(f, &app)).unwrap();

                // Image Studio
                app.screen = Screen::ImageStudio;
                terminal.draw(|f| render(f, &app)).unwrap();

                app.screen = Screen::Dashboard;
                app.quit_modal = true;
                terminal.draw(|f| render(f, &app)).unwrap();
            }
        }
    }
}
