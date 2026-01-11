# Wallpaper Setter with Matugen

![Wallpaper Setter](assets/example.png)

A terminal-based wallpaper setter that uses `matugen` to generate color schemes from the selected wallpaper.

## Features
- **File Browser**: Browse through your wallpaper directories.
- **Image Preview**: View a preview of the selected image directly in the terminal (requires `chafa`).
- **Metadata**: Display file size and modification time.
- **Matugen Integration**: Generate and view color palettes based on the image content.
- **Floating Details Window**: Inspect generated colors in a scrollable floating window.

## Installation

Ensure you have Rust installed. Then build the project:

```bash
cargo build --release
```

### Dependencies
- `chafa`: For image previews in the terminal.
- `matugen`: For generating color schemes.

## Configuration

You can specify the directory for images via `~/.config/wallpapersetter/config.toml`:

```toml
wallpaper_dirs = ["~/Pictures/wallpapers/"]
```

## Usage

Run the application:

```bash
cargo run
```

### Keybindings

| Key | Action |
| --- | --- |
| `j` / `Down` | Move selection down |
| `k` / `Up` | Move selection up |
| `h` | Move selection left (collapse directory) |
| `l` | Move selection right (expand directory / set wallpaper dark) |
| `Space` | Set wallpaper (light mode) |
| `d` | Open Matugen colors window |
| `q` | Quit |

#### Floating Window (when 'd' is pressed)
| Key | Action |
| --- | --- |
| `j` / `Down` | Scroll colors down |
| `k` / `Up` | Scroll colors up |
| `g` | Scroll to top |
| `G` | Scroll to bottom |
| `d` / `q` / `Esc` | Close window |

## Acknowledgements

- Wallpapers from [CozyPixels](https://github.com/SleepyCatHey/CozyPixels)
