
use crate::config::Config;
use crate::file_system::build_tree_items;
use std::time::Instant;
use tui_tree_widget::{TreeItem, TreeState};

pub struct App {
    pub running: bool,
    pub tree_state: TreeState<String>,
    pub wallpaper_items: Vec<TreeItem<'static, String>>,
    pub last_error: Option<String>,
    pub last_g_press: Option<Instant>,
    pub show_colors: bool,
    pub matugen_colors: Option<String>,
    pub color_scroll: u16,
}

impl App {
    pub fn new(config: &Config) -> Self {
        let mut tree_state = TreeState::default();
        let wallpaper_items = build_tree_items(config);
        if !wallpaper_items.is_empty() {
            tree_state.select_first();
            tree_state.toggle_selected();
        }

        Self {
            running: true,
            tree_state,
            wallpaper_items,
            last_error: None,
            last_g_press: None,
            show_colors: false,
            matugen_colors: None,
            color_scroll: 0,
        }
    }

    pub fn key_down(&mut self) {
        self.tree_state.key_down();
    }

    pub fn key_up(&mut self) {
        self.tree_state.key_up();
    }

    // `l` will now be handled in main
    pub fn toggle_expand(&mut self) {
        self.tree_state.toggle_selected();
    }

    pub fn key_left(&mut self) {
        self.tree_state.key_left();
    }

    pub fn key_home(&mut self) {
        self.tree_state.select_first();
    }

    pub fn key_end(&mut self) {
        self.tree_state.select_last();
    }

    #[allow(dead_code)]
    pub fn tick(&self) {
        // Future-proofing for more complex state updates
    }
}







