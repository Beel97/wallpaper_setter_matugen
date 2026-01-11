mod app;
mod commands;
mod config;
mod file_system;
mod ui;

use app::App;
use commands::{get_matugen_colors, set_wallpaper};
use config::load_config;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // load config and wallpapers
    let config = load_config()?;

    // setup terminal
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let mut app = App::new(&config);
    run_app(&mut terminal, &mut app)?;

    // restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen,)?;
    terminal.show_cursor()?;

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                app.last_error = None;

                if app.show_colors {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Char('d') | KeyCode::Esc => {
                            app.show_colors = false;
                        }
                        KeyCode::Char('j') | KeyCode::Down => {
                            app.color_scroll = app.color_scroll.saturating_add(1);
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            app.color_scroll = app.color_scroll.saturating_sub(1);
                        }
                        KeyCode::Char('g') => {
                            app.color_scroll = 0;
                        }
                        KeyCode::Char('G') => {
                            app.color_scroll = u16::MAX;
                        }
                        _ => {}
                    }
                } else {
                    // Handle 'gg' combo
                    if key.code != KeyCode::Char('g') {
                        app.last_g_press = None;
                    }

                    match key.code {
                        KeyCode::Char('q') => app.running = false,
                        KeyCode::Char('j') => app.key_down(),
                        KeyCode::Char('k') => app.key_up(),
                        KeyCode::Char('h') => app.key_left(),
                        KeyCode::Char('l') => {
                            if let Some(selected_path) = app.tree_state.selected().last() {
                                if std::path::Path::new(selected_path).is_file() {
                                    if let Err(e) = set_wallpaper(selected_path, "dark") {
                                        app.last_error = Some(e.to_string());
                                    }
                                } else {
                                    app.toggle_expand();
                                }
                            }
                        }
                        KeyCode::Char('G') => app.key_end(),
                        KeyCode::Char('g') => {
                            if let Some(last_press) = app.last_g_press {
                                if last_press.elapsed() < Duration::from_millis(400) {
                                    app.key_home();
                                    app.last_g_press = None; // Reset after double press
                                } else {
                                    app.last_g_press = Some(Instant::now());
                                }
                            } else {
                                app.last_g_press = Some(Instant::now());
                            }
                        }
                        KeyCode::Char('d') => {
                            if let Some(selected_path) = app.tree_state.selected().last() {
                                if std::path::Path::new(selected_path).is_file() {
                                    app.show_colors = true;
                                    app.color_scroll = 0;
                                    match get_matugen_colors(selected_path) {
                                        Ok(colors) => app.matugen_colors = Some(colors),
                                        Err(e) => app.last_error = Some(e.to_string()),
                                    }
                                }
                            }
                        }
                        KeyCode::Char(' ') => {
                            if let Some(selected_path) = app.tree_state.selected().last() {
                                if std::path::Path::new(selected_path).is_file() {
                                    if let Err(e) = set_wallpaper(selected_path, "light") {
                                        app.last_error = Some(e.to_string());
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }

            }
        }

        if !app.running {
            break;
        }
    }
    Ok(())
}
