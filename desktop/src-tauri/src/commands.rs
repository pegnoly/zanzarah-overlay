use crate::db::DbConnector;
use crate::error::DesktopError;
use crate::utils::{LocationWizformEntry, WizformLocationEntry, WizformPreviewModel};
use overlay_shared::prelude::{LocationModel, WizformElementType, WizformModel};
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

#[tauri::command]
pub async fn load_section_locations(
    db: State<'_, DbConnector>,
    section_id: i32,
) -> Result<Vec<LocationModel>, DesktopError> {
    if section_id <= 0 {
        return Err(DesktopError::InvalidInput(
            "section id must be a positive integer".to_owned(),
        ));
    }

    db.get_section_locations(section_id).await
}

#[tauri::command]
pub async fn load_location_wizforms(
    db: State<'_, DbConnector>,
    location_id: i32,
) -> Result<Vec<LocationWizformEntry>, DesktopError> {
    if location_id <= 0 {
        return Err(DesktopError::InvalidInput(
            "location id must be a positive integer".to_owned(),
        ));
    }

    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "executable directory not found",
        )
    })?;
    let icons_dir = exe_dir.join("icons\\");

    Ok(db
        .get_location_wizforms(location_id)
        .await?
        .into_iter()
        .map(|wizform| LocationWizformEntry {
            number: wizform.number,
            name: wizform.name,
            element: wizform.element,
            icon_path: format!("{}{}.bmp", icons_dir.to_string_lossy(), wizform.number),
        })
        .collect())
}