use serde::{Deserialize, Serialize};
use crate::db::DbConnector;
use crate::error::DesktopError;
use overlay_shared::prelude::WizformElementType;
use tauri::State;
use crate::utils::WizformPreviewModel;

#[tauri::command]
pub async fn load_wizforms(
    db: State<'_, DbConnector>,
    element: WizformElementType
) -> Result<Vec<WizformPreviewModel>, DesktopError> {
    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "executable directory not found",
        )
    })?;

    let icons_dir = exe_dir.join("icons\\");

    Ok(db.get_wizforms(element).await?.into_iter().map(|w| {
        WizformPreviewModel {
            id: w.id,
            icon_path: format!("{}{}.bmp", icons_dir.to_string_lossy(), w.number),
            name: w.name
        }
    }).collect())
}

/// Returns the absolute path to the directory holding the extracted wizform
/// icon bitmaps (`<exe dir>/icons`).
#[tauri::command]
pub fn get_wizform_icons_dir() -> Result<String, DesktopError> {
    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "executable directory not found",
        )
    })?;

    println!("{}", exe_dir.join("icons").to_string_lossy().into_owned());

    Ok(exe_dir.join("icons\\").to_string_lossy().into_owned())
}