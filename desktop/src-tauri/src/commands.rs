use crate::db::DbConnector;
use crate::error::DesktopError;
use crate::utils::{WizformLocationEntry, WizformPreviewModel};
use overlay_shared::prelude::{WizformElementType, WizformModel};
use tauri::State;

#[tauri::command]
pub async fn load_wizforms(
    db: State<'_, DbConnector>,
    element: WizformElementType,
) -> Result<Vec<WizformPreviewModel>, DesktopError> {
    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "executable directory not found",
        )
    })?;

    let icons_dir = exe_dir.join("icons\\");

    Ok(db
        .get_wizforms(element)
        .await?
        .into_iter()
        .map(|w| WizformPreviewModel {
            id: w.id,
            number: w.number,
            icon_path: format!("{}{}.bmp", icons_dir.to_string_lossy(), w.number),
            name: w.name,
        })
        .collect())
}

#[tauri::command]
pub async fn load_wizform(
    db: State<'_, DbConnector>,
    number: i32,
) -> Result<Option<WizformModel>, DesktopError> {
    if number < 0 {
        return Err(DesktopError::InvalidInput(
            "wizform number must be a positive integer".to_owned(),
        ));
    }

    db.get_wizform_by_number(number).await
}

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

#[tauri::command]
pub async fn load_wizform_locations(
    db: State<'_, DbConnector>,
    number: i32,
) -> Result<Vec<WizformLocationEntry>, DesktopError> {
    db.get_wizform_locations(number).await
}