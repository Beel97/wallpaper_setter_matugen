use crate::app::App;
use crate::commands;
use ansi_to_tui::IntoText;
use ratatui::{
    prelude::{Constraint, Direction, Frame, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{Block, Borders, Clear, Paragraph},
};
use std::fs;
use tui_tree_widget::Tree;

pub fn draw(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)].as_ref())
        .split(f.area());

    let tree_widget = Tree::new(&app.wallpaper_items)
        .unwrap()
        .block(Block::default().title("Wallpapers").borders(Borders::ALL))
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");
    f.render_stateful_widget(tree_widget, chunks[0], &mut app.tree_state);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(chunks[1]);

    let preview_chunk = right_chunks[0];
    let preview_block = Block::default().title("Preview").borders(Borders::ALL);

    let preview_content = if let Some(selected_path) = app.tree_state.selected().last() {
        let path = std::path::Path::new(selected_path);
        if path.is_file() {
            let width = preview_chunk.width.saturating_sub(2);
            let height = preview_chunk.height.saturating_sub(2);
            if width == 0 || height == 0 {
                Text::raw("Preview pane too small")
            } else {
                match commands::get_image_preview_text(selected_path, width, height) {
                    Ok(text) => text.as_bytes().into_text().unwrap_or_default(),
                    Err(e) => Text::raw(format!(
                        "Preview failed: {}\nIs 'chafa' installed and in your PATH?",
                        e
                    )),
                }
            }
        } else {
            Text::raw("Directory selected")
        }
    } else {
        Text::raw("No item selected")
    };

    let preview_paragraph = Paragraph::new(preview_content).block(preview_block);
    f.render_widget(preview_paragraph, preview_chunk);

    let mut metadata_block = Block::default().title("Metadata").borders(Borders::ALL);
    let metadata_text = if let Some(error) = &app.last_error {
        metadata_block = metadata_block.border_style(Style::default().fg(Color::Red));
        format!("ERROR: {}", error)
    } else if let Some(selected_path) = app.tree_state.selected().last() {
        let path = std::path::Path::new(selected_path);
        if path.is_file() {
            match fs::metadata(path) {
                Ok(metadata) => format!(
                    "Size: {} bytes\nModified: {:?}",
                    metadata.len(),
                    metadata.modified().unwrap_or_else(|_| std::time::SystemTime::now())
                ),
                Err(_) => "Could not read metadata".to_string(),
            }
        } else {
            "Directory selected".to_string()
        }
    } else {
        "No metadata".to_string()
    };

    let metadata_paragraph = Paragraph::new(metadata_text).block(metadata_block);
    f.render_widget(metadata_paragraph, right_chunks[1]);

    if app.show_colors {
        let area = centered_rect(80, 80, f.area());
        let color_text = if let Some(colors) = &app.matugen_colors {
            colors.as_bytes().into_text().unwrap_or_default()
        } else {
            Text::raw("Loading colors...")
        };

        let paragraph = Paragraph::new(color_text)
            .block(Block::default().title("Matugen Colors").borders(Borders::ALL))
            .scroll((app.color_scroll, 0));

        f.render_widget(Clear, area); //this clears the background
        f.render_widget(paragraph, area);
    }
}

/// helper function to create a centered rect using up certain percentage of the available rect `r`
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}