mod app;
mod clients;
mod clipboard;
mod colab;
mod config;
mod i18n;
mod image_studio;
mod pipeline;
mod platform;
mod ui;
mod updater;

use anyhow::Result;
use app::{App, FieldKind, Screen, SETTINGS_FIELDS};
use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use futures_util::StreamExt;
use pipeline::PipelineEvent;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::process::Command;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(arg) = args.get(1).map(|s| s.as_str()) {
        match arg {
            "update" | "--update" => return updater::run_self_update(),
            "-V" | "--version" | "version" => {
                println!("colab-llm v{}", updater::CURRENT_VERSION);
                return Ok(());
            }
            "-h" | "--help" | "help" => {
                println!("colab-llm v{} — One-button Rust TUI for Google Colab LLM & Image Studio", updater::CURRENT_VERSION);
                println!("\nUsage:\n  colab-llm            Launch interactive TUI\n  colab-llm update     Update to the latest GitHub release\n  colab-llm --version  Print version");
                return Ok(());
            }
            _ => {}
        }
    }

    let cfg = config::AppConfig::load()?;
    let mut app = App::new(cfg);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_loop(&mut terminal, &mut app).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

async fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<PipelineEvent>();
    let mut oauth_tx: Option<mpsc::Sender<String>> = None;
    let mut reader = EventStream::new();
    let mut ticker = tokio::time::interval(Duration::from_millis(120));
    let mut last_keepalive_sent = Instant::now() - Duration::from_secs(600);

    // Non-blocking background check for newer GitHub releases
    let (upd_tx, mut upd_rx) = mpsc::channel::<String>(1);
    tokio::spawn(async move {
        if let Some(tag) = updater::check_for_update().await {
            let _ = upd_tx.send(tag).await;
        }
    });

    loop {
        terminal.draw(|f| ui::render(f, app))?;

        // Dispatch requested async jobs
        if app.start_deploy_requested {
            app.start_deploy_requested = false;
            app.begin_deploy();
            let (otx, orx) = mpsc::channel::<String>(4);
            oauth_tx = Some(otx);
            let cfg_clone = app.config.clone();
            let tx_clone = ev_tx.clone();
            tokio::spawn(async move {
                pipeline::run_deploy_pipeline(cfg_clone, tx_clone, orx).await;
            });
        }

        if app.start_reconfigure_requested {
            app.start_reconfigure_requested = false;
            app.begin_deploy();
            let cfg_clone = app.config.clone();
            let tx_clone = ev_tx.clone();
            tokio::spawn(async move {
                pipeline::run_reconfigure_server(cfg_clone, tx_clone).await;
            });
        }

        if app.stop_vm_requested {
            app.stop_vm_requested = false;
            app.stop_in_progress = true;
            app.set_toast(app.config.language.pick(
                "Останавливаю Colab VM...",
                "Stopping Colab VM...",
            ));
            let session = app.config.session_name.clone();
            let tx_clone = ev_tx.clone();
            tokio::spawn(async move {
                pipeline::run_stop_session(session, tx_clone).await;
            });
        }

        if let Some(code) = app.submit_oauth_code.take()
            && let Some(ref otx) = oauth_tx
        {
            let _ = otx.send(code).await;
        }

        if app.studio.generate_requested {
            app.studio.generate_requested = false;
            if let Some(base_url) = app.base_url.clone() {
                app.studio.generating = true;
                app.studio.gen_started = Some(Instant::now());
                app.studio.last_error = None;
                let (w, h) = app.studio.resolution();
                let req = image_studio::ImageGenRequest {
                    raw_base_url: base_url,
                    api_key: app.config.api_key.clone(),
                    prompt: app.studio.full_prompt(),
                    negative_prompt: app.studio.negative.clone(),
                    width: w,
                    height: h,
                    steps: app.studio.steps,
                    cfg: app.studio.cfg,
                    seed: app.studio.seed,
                };
                let tx_clone = ev_tx.clone();
                tokio::spawn(async move {
                    image_studio::run_generate_image(req, tx_clone).await;
                });
            } else {
                app.set_toast(app.config.language.pick(
                    "Нет активного URL сервера!",
                    "No active server URL yet!",
                ));
            }
        }

        if app.launch_pi_requested {
            app.launch_pi_requested = false;
            disable_raw_mode()?;
            execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
            terminal.show_cursor()?;

            let status = Command::new("pi").status();

            enable_raw_mode()?;
            execute!(terminal.backend_mut(), EnterAlternateScreen)?;
            terminal.clear()?;

            match status {
                Ok(_) => app.set_toast(app.config.language.pick(
                    "Вернулись из pi.",
                    "Returned from pi.",
                )),
                Err(e) => app.set_toast(match app.config.language {
                    i18n::Language::Ru => format!("Не удалось запустить pi: {e}"),
                    i18n::Language::En => format!("Failed to launch pi: {e}"),
                }),
            }
        }

        if app.should_quit {
            break;
        }

        tokio::select! {
            _ = ticker.tick() => {
                app.tick = app.tick.wrapping_add(1);
                if (app.screen == Screen::Dashboard || app.screen == Screen::ImageStudio)
                    && app.config.keep_alive
                    && !app.stop_in_progress
                    && last_keepalive_sent.elapsed().as_secs() >= app.config.keep_alive_secs
                {
                    last_keepalive_sent = Instant::now();
                    if let Some(colab_bin) = colab::find_colab_bin() {
                        let session = app.config.session_name.clone();
                        let tx_clone = ev_tx.clone();
                        tokio::spawn(async move {
                            match colab::poll_metrics(&colab_bin, &session).await {
                                Ok(m) => { let _ = tx_clone.send(PipelineEvent::Metrics(m)); }
                                Err(e) => { let _ = tx_clone.send(PipelineEvent::MetricsError(e.to_string())); }
                            }
                        });
                    }
                }
            }
            Some(tag) = upd_rx.recv() => {
                app.set_toast(match app.config.language {
                    i18n::Language::Ru => format!("Доступно обновление: {tag} — выполните: colab-llm update"),
                    i18n::Language::En => format!("Update available: {tag} — run: colab-llm update"),
                });
            }
            Some(pe) = ev_rx.recv() => {
                app.handle_pipeline_event(pe);
            }
            Some(Ok(term_ev)) = reader.next() => {
                if let Event::Key(key) = term_ev
                    && key.kind == KeyEventKind::Press
                {
                    handle_key(app, key);
                }
            }
        }
    }

    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    // Ctrl+C quits cleanly
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
        return;
    }

    // OAuth modal takes priority
    if let Some(ref mut oauth) = app.oauth_modal {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('y') {
            let url = oauth.url.clone();
            match clipboard::copy_to_clipboard(&url) {
                Ok(tool) => app.set_toast(match app.config.language {
                    i18n::Language::Ru => format!("OAuth-ссылка скопирована ({tool})"),
                    i18n::Language::En => format!("OAuth URL copied ({tool})"),
                }),
                Err(e) => app.set_toast(match app.config.language {
                    i18n::Language::Ru => format!("Ошибка копирования: {e}"),
                    i18n::Language::En => format!("Copy failed: {e}"),
                }),
            }
            return;
        }
        match key.code {
            KeyCode::Enter => {
                let code = oauth.input.trim().to_string();
                if !code.is_empty() {
                    app.submit_oauth_code = Some(code);
                    app.oauth_modal = None;
                    app.push_log(app.config.language.pick(
                        "Отправлен код авторизации OAuth...",
                        "Submitted OAuth authorization code...",
                    ));
                }
            }
            KeyCode::Backspace => {
                oauth.input.pop();
            }
            KeyCode::Char(c) => {
                oauth.input.push(c);
            }
            _ => {}
        }
        return;
    }

    // Quit confirmation modal when VM is active
    if app.quit_modal {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                app.quit_modal = false;
                app.should_quit = true;
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                app.quit_modal = false;
                if let Some(colab_bin) = colab::find_colab_bin() {
                    let _ = Command::new(colab_bin)
                        .args(["stop", "-s", &app.config.session_name])
                        .status();
                }
                app.should_quit = true;
            }
            KeyCode::Esc => {
                app.quit_modal = false;
            }
            _ => {}
        }
        return;
    }

    match app.screen {
        Screen::Language => match key.code {
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Right | KeyCode::Char('l') | KeyCode::Tab => {
                app.config.language = app.config.language.toggle();
            }
            KeyCode::Enter => {
                app.config.language_selected = true;
                let _ = app.config.save();
                app.screen = if app.config.setup_completed {
                    Screen::Home
                } else {
                    Screen::Wizard
                };
            }
            KeyCode::Char('q') => app.should_quit = true,
            _ => {}
        },

        Screen::Wizard => {
            if app.wizard_editing {
                match key.code {
                    KeyCode::Enter => {
                        let val = app.wizard_buf.trim().to_string();
                        if app.wizard_step == 0 && !val.is_empty() {
                            app.config.session_name = val;
                        } else if app.wizard_step == 2 {
                            app.config.server_binary_url = val;
                        }
                        let _ = app.config.save();
                        app.wizard_editing = false;
                    }
                    KeyCode::Esc => {
                        app.wizard_editing = false;
                    }
                    KeyCode::Backspace => {
                        app.wizard_buf.pop();
                    }
                    KeyCode::Char(c) => {
                        app.wizard_buf.push(c);
                    }
                    _ => {}
                }
                return;
            }
            match key.code {
                KeyCode::Esc => {
                    if app.wizard_step > 0 {
                        app.wizard_step -= 1;
                    }
                }
                KeyCode::Enter => {
                    if app.wizard_step + 1 < ui::wizard::WIZARD_STEPS {
                        app.wizard_step += 1;
                    } else {
                        app.config.setup_completed = true;
                        let _ = app.config.save();
                        app.screen = Screen::Home;
                        app.set_toast(app.config.language.pick(
                            "Настройки сохранены! Нажми Enter для запуска.",
                            "Setup saved! Press Enter to launch.",
                        ));
                    }
                }
                KeyCode::Left | KeyCode::Char('h') if app.wizard_step == 1 => {
                    let len = app.config.presets.len();
                    app.config.selected_preset = (app.config.selected_preset + len - 1) % len;
                    let _ = app.config.save();
                }
                KeyCode::Right | KeyCode::Char('l') if app.wizard_step == 1 => {
                    let len = app.config.presets.len();
                    app.config.selected_preset = (app.config.selected_preset + 1) % len;
                    let _ = app.config.save();
                }
                KeyCode::Char('e') if app.wizard_step == 0 => {
                    app.wizard_buf = app.config.session_name.clone();
                    app.wizard_editing = true;
                }
                KeyCode::Char('e') if app.wizard_step == 2 => {
                    app.wizard_buf = app.config.server_binary_url.clone();
                    app.wizard_editing = true;
                }
                KeyCode::Char('p') if app.wizard_step == 3 => {
                    app.config.auto_update_pi = !app.config.auto_update_pi;
                    let _ = app.config.save();
                }
                KeyCode::Char('w') if app.wizard_step == 3 => {
                    app.config.keep_alive = !app.config.keep_alive;
                    let _ = app.config.save();
                }
                KeyCode::Char('g') if app.wizard_step == 3 => {
                    app.config.api_key = config::generate_api_key();
                    let _ = app.config.save();
                    app.set_toast(app.config.language.pick(
                        "Сгенерирован новый API-ключ!",
                        "Generated new API key!",
                    ));
                }
                KeyCode::Char('q') => app.should_quit = true,
                _ => {}
            }
        }

        Screen::Home => match key.code {
            KeyCode::Char('q') => app.should_quit = true,
            KeyCode::Left | KeyCode::Char('h') => {
                let len = app.config.presets.len();
                app.config.selected_preset = (app.config.selected_preset + len - 1) % len;
                let _ = app.config.save();
            }
            KeyCode::Right | KeyCode::Char('l') => {
                let len = app.config.presets.len();
                app.config.selected_preset = (app.config.selected_preset + 1) % len;
                let _ = app.config.save();
            }
            KeyCode::Enter => {
                app.start_deploy_requested = true;
            }
            KeyCode::Char('i') => {
                if image_studio::is_image_mode(app.config.active_preset().kind) && app.base_url.is_some() {
                    app.screen = Screen::ImageStudio;
                } else {
                    app.set_toast(app.config.language.pick(
                        "Сначала запусти пресет изображений через [Enter]",
                        "Start an image preset first with [Enter]",
                    ));
                }
            }
            KeyCode::Char('d') => {
                if app.base_url.is_some() {
                    app.screen = Screen::Dashboard;
                } else {
                    app.set_toast(app.config.language.pick(
                        "Нет активного URL — нажми [Enter] для запуска",
                        "No active URL yet — press [Enter] to launch",
                    ));
                }
            }
            KeyCode::Char('e') => {
                app.return_screen = Screen::Home;
                app.screen = Screen::Settings;
            }
            KeyCode::Char('w') => {
                app.wizard_step = 0;
                app.wizard_editing = false;
                app.screen = Screen::Wizard;
            }
            _ => {}
        },

        Screen::Settings => {
            if app.editing {
                match key.code {
                    KeyCode::Enter => {
                        let kind = SETTINGS_FIELDS[app.settings_idx].kind;
                        let val = app.edit_buf.clone();
                        app.apply_text_edit(kind, val);
                        app.editing = false;
                        app.set_toast(app.config.language.pick("Сохранено!", "Saved!"));
                    }
                    KeyCode::Esc => {
                        app.editing = false;
                    }
                    KeyCode::Backspace => {
                        app.edit_buf.pop();
                    }
                    KeyCode::Char(c) => {
                        app.edit_buf.push(c);
                    }
                    _ => {}
                }
                return;
            }

            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    app.screen = app.return_screen;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    app.settings_idx = app.settings_idx.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if app.settings_idx + 1 < SETTINGS_FIELDS.len() {
                        app.settings_idx += 1;
                    }
                }
                KeyCode::Left | KeyCode::Char('h') => {
                    let kind = SETTINGS_FIELDS[app.settings_idx].kind;
                    app.cycle_or_toggle_field(kind, -1);
                }
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') => {
                    let kind = SETTINGS_FIELDS[app.settings_idx].kind;
                    app.cycle_or_toggle_field(kind, 1);
                }
                KeyCode::Char('g') => {
                    app.config.api_key = config::generate_api_key();
                    let _ = app.config.save();
                    app.set_toast(app.config.language.pick(
                        "Сгенерирован новый API-ключ!",
                        "Generated new API key!",
                    ));
                }
                KeyCode::Enter => {
                    let kind = SETTINGS_FIELDS[app.settings_idx].kind;
                    if matches!(
                        kind,
                        FieldKind::Language | FieldKind::KvUnified | FieldKind::AutoPi | FieldKind::KeepAlive
                    ) {
                        app.cycle_or_toggle_field(kind, 1);
                    } else {
                        app.edit_buf = app.raw_edit_value(kind);
                        app.editing = true;
                    }
                }
                _ => {}
            }
        }

        Screen::Deploy => match key.code {
            KeyCode::Esc if !app.deploy_running => {
                app.screen = Screen::Home;
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            _ => {}
        },

        Screen::Dashboard => match key.code {
            KeyCode::Char('q') => app.quit_modal = true,
            KeyCode::Char('i') => {
                if image_studio::is_image_mode(app.config.active_preset().kind) {
                    app.screen = Screen::ImageStudio;
                } else {
                    app.set_toast(app.config.language.pick(
                        "Сначала переключись на пресет изображений",
                        "Switch to an image preset first",
                    ));
                }
            }
            KeyCode::Char('c') => {
                if let Some(ref url) = app.base_url {
                    match clipboard::copy_to_clipboard(url) {
                        Ok(tool) => app.set_toast(match app.config.language {
                            i18n::Language::Ru => format!("URL скопирован ({tool})"),
                            i18n::Language::En => format!("Base URL copied ({tool})"),
                        }),
                        Err(e) => app.set_toast(match app.config.language {
                            i18n::Language::Ru => format!("Ошибка копирования: {e}"),
                            i18n::Language::En => format!("Copy failed: {e}"),
                        }),
                    }
                }
            }
            KeyCode::Char('k') => {
                let key = app.config.api_key.clone();
                match clipboard::copy_to_clipboard(&key) {
                    Ok(tool) => app.set_toast(match app.config.language {
                        i18n::Language::Ru => format!("API-ключ скопирован ({tool})"),
                        i18n::Language::En => format!("API key copied ({tool})"),
                    }),
                    Err(e) => app.set_toast(match app.config.language {
                        i18n::Language::Ru => format!("Ошибка копирования: {e}"),
                        i18n::Language::En => format!("Copy failed: {e}"),
                    }),
                }
            }
            KeyCode::Char('p') => {
                app.launch_pi_requested = true;
            }
            KeyCode::Char('w') => {
                app.config.keep_alive = !app.config.keep_alive;
                let _ = app.config.save();
                app.set_toast(if app.config.keep_alive {
                    app.config.language.pick("Keep-Alive включён", "Keep-alive enabled")
                } else {
                    app.config.language.pick("Keep-Alive выключен", "Keep-alive disabled")
                });
            }
            KeyCode::Char('e') => {
                app.return_screen = Screen::Dashboard;
                app.screen = Screen::Settings;
            }
            KeyCode::Char('r') => {
                app.start_reconfigure_requested = true;
            }
            KeyCode::Char('s') => {
                app.stop_vm_requested = true;
            }
            _ => {}
        },

        Screen::ImageStudio => {
            if app.studio.editing {
                match key.code {
                    KeyCode::Enter => {
                        let val = app.studio.edit_buf.trim().to_string();
                        match app.studio.focus {
                            0 if !val.is_empty() => app.studio.prompt = val,
                            1 => app.studio.negative = val,
                            5 => {
                                if let Ok(s) = val.parse::<i64>() {
                                    app.studio.seed = s;
                                }
                            }
                            _ => {}
                        }
                        app.studio.editing = false;
                    }
                    KeyCode::Esc => {
                        app.studio.editing = false;
                    }
                    KeyCode::Backspace => {
                        app.studio.edit_buf.pop();
                    }
                    KeyCode::Char(c) => {
                        app.studio.edit_buf.push(c);
                    }
                    _ => {}
                }
                return;
            }

            match key.code {
                KeyCode::Esc | KeyCode::Char('b') => app.screen = Screen::Dashboard,
                KeyCode::Char('q') => app.quit_modal = true,
                KeyCode::Up | KeyCode::Char('k') => {
                    app.studio.focus = app.studio.focus.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if app.studio.focus + 1 < ui::image_studio::STUDIO_FIELDS {
                        app.studio.focus += 1;
                    }
                }
                KeyCode::Left | KeyCode::Char('h') => match app.studio.focus {
                    2 => {
                        let n = image_studio::RATIOS.len();
                        app.studio.ratio_idx = (app.studio.ratio_idx + n - 1) % n;
                    }
                    3 => app.studio.steps = app.studio.steps.saturating_sub(2).max(12),
                    4 => app.studio.cfg = (app.studio.cfg - 0.5).max(2.0),
                    6 => app.studio.chips[0] = !app.studio.chips[0],
                    _ => {}
                },
                KeyCode::Right | KeyCode::Char('l') => match app.studio.focus {
                    2 => {
                        let n = image_studio::RATIOS.len();
                        app.studio.ratio_idx = (app.studio.ratio_idx + 1) % n;
                    }
                    3 => app.studio.steps = (app.studio.steps + 2).min(40),
                    4 => app.studio.cfg = (app.studio.cfg + 0.5).min(10.0),
                    6 => app.studio.chips[1] = !app.studio.chips[1],
                    _ => {}
                },
                KeyCode::Char(' ') if app.studio.focus == 6 => {
                    // Toggle next quality chip
                    let idx = (app.tick as usize) % 4;
                    app.studio.chips[idx] = !app.studio.chips[idx];
                }
                KeyCode::Char('1') => app.studio.chips[0] = !app.studio.chips[0],
                KeyCode::Char('2') => app.studio.chips[1] = !app.studio.chips[1],
                KeyCode::Char('3') => app.studio.chips[2] = !app.studio.chips[2],
                KeyCode::Char('4') => app.studio.chips[3] = !app.studio.chips[3],
                KeyCode::Enter => match app.studio.focus {
                    0 => {
                        app.studio.edit_buf = app.studio.prompt.clone();
                        app.studio.editing = true;
                    }
                    1 => {
                        app.studio.edit_buf = app.studio.negative.clone();
                        app.studio.editing = true;
                    }
                    5 => {
                        app.studio.edit_buf = app.studio.seed.to_string();
                        app.studio.editing = true;
                    }
                    _ => {}
                },
                KeyCode::Char('g') if !app.studio.generating => {
                    app.studio.generate_requested = true;
                }
                KeyCode::Char('o') => {
                    if let Some(item) = app.studio.gallery.get(app.studio.gallery_idx) {
                        image_studio::open_image_file(&item.path);
                        app.set_toast(app.config.language.pick(
                            "Открываю картинку...",
                            "Opening image in system viewer...",
                        ));
                    } else {
                        app.set_toast(app.config.language.pick(
                            "Картинок пока нет",
                            "No image generated yet",
                        ));
                    }
                }
                KeyCode::Char('y') => {
                    if let Some(item) = app.studio.gallery.get(app.studio.gallery_idx) {
                        let p = item.path.to_string_lossy().to_string();
                        match clipboard::copy_to_clipboard(&p) {
                            Ok(tool) => app.set_toast(match app.config.language {
                                i18n::Language::Ru => format!("Путь скопирован ({tool})"),
                                i18n::Language::En => format!("Path copied ({tool})"),
                            }),
                            Err(e) => app.set_toast(match app.config.language {
                                i18n::Language::Ru => format!("Ошибка копирования: {e}"),
                                i18n::Language::En => format!("Copy failed: {e}"),
                            }),
                        }
                    }
                }
                KeyCode::Char('[') => {
                    app.studio.gallery_idx = app.studio.gallery_idx.saturating_sub(1);
                }
                KeyCode::Char(']') if app.studio.gallery_idx + 1 < app.studio.gallery.len() => {
                    app.studio.gallery_idx += 1;
                }
                _ => {}
            }
        }
    }
}
