use crate::config::Config;
use std::fs;
use std::path::{Path, PathBuf};
use tui_tree_widget::TreeItem;

fn build_recursive(path: &Path) -> Option<TreeItem<'static, String>> {
    let extensions = ["jpg", "jpeg", "png", "gif", "bmp", "webp"];
    let name = path.file_name()?.to_string_lossy().into_owned();
    let identifier = path.to_string_lossy().into_owned();

    if path.is_dir() {
        let mut children: Vec<_> = fs::read_dir(path)
            .ok()?
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| build_recursive(&entry.path()))
            .collect();
        
        // Sort children: directories first, then files, both alphabetically
        children.sort_by(|a, b| {
            let a_is_dir = !a.children().is_empty();
            let b_is_dir = !b.children().is_empty();
            if a_is_dir != b_is_dir {
                b_is_dir.cmp(&a_is_dir)
            } else {
                a.identifier().cmp(b.identifier())
            }
        });

        if children.is_empty() {
            None // Don't show empty directories
        } else {
            TreeItem::new(identifier, name, children).ok()
        }
    } else if path.is_file() {
        let ext = path.extension()?.to_str()?.to_lowercase();
        if extensions.contains(&ext.as_str()) {
            Some(TreeItem::new_leaf(identifier, name))
        } else {
            None
        }
    } else {
        None
    }
}

pub fn build_tree_items(config: &Config) -> Vec<TreeItem<'static, String>> {
    config
        .wallpaper_dirs
        .iter()
        .filter_map(|dir| build_recursive(dir))
        .collect()
}