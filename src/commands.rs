use std::process::{Command, Stdio};

pub fn set_wallpaper(path: &str, mode: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Generate theme with matugen
    let matugen_status = Command::new("matugen")
        .arg("image")
        .arg(path)
        .arg("-m")
        .arg(mode)
        .arg("--type")
        .arg("scheme-tonal-spot")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;

    if !matugen_status.success() {
        return Err("Failed to execute matugen command".into());
    }

    Ok(())
}

pub fn get_matugen_colors(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("matugen")
        .arg("image")
        .arg(path)
        .arg("--show-colors")
        .arg("--dry-run")
        .arg("--type")
        .arg("scheme-tonal-spot")
        .output()?;

    if output.status.success() {
        Ok(String::from_utf8(output.stdout)?)
    } else {
        let stderr = String::from_utf8(output.stderr)?;
        Err(format!("matugen failed: {}", stderr).into())
    }
}

pub fn get_image_preview_text(
    path: &str,
    width: u16,
    height: u16,
) -> Result<String, Box<dyn std::error::Error>> {
    let size = format!("{}x{}", width, height);
    let output = Command::new("chafa")
        .arg("--size")
        .arg(size)
        .arg("--animate")
        .arg("false")
        .arg(path)
        .output()?;

    if output.status.success() {
        Ok(String::from_utf8(output.stdout)?)
    } else {
        let stderr = String::from_utf8(output.stderr)?;
        Err(format!("chafa failed: {}", stderr).into())
    }
}

