//! The project's metadata on its own: a ComicInfo.xml read into it, or
//! written from it, beside the CBZ import and export that carry it. Fork
//! addition.

use std::sync::Arc;

use anyhow::{Context as _, anyhow};
use koharu_scene::{ComicInfo, Edit, PageInfo};
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::{
    Result,
    export::exported_comic,
    import::{Imported, set_comic},
};
use crate::app::App;

/// Picks a ComicInfo.xml and makes it the project's metadata in place of
/// what it had, as one undo step. The answer names the elements left out.
#[tauri::command]
#[specta::specta]
pub async fn import_metadata(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
) -> Result<Imported> {
    let picked = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("ComicInfo", &["xml"])
        .pick_file()
        .await;
    let Some(path) = picked.map(|file| file.path().to_owned()) else {
        return Ok(Imported::default());
    };
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let xml = fs_err::read_to_string(&path)?;
        let read = ComicInfo::from_xml(&xml)
            .map_err(|error| anyhow!("{} isn't a ComicInfo.xml: {error}", path.display()))?;
        app.edit(Edit {
            label: "import_metadata".to_owned(),
            ops: set_comic(&read.info).into(),
        })?;
        Ok(Imported {
            dropped: read.dropped,
            ..Imported::default()
        })
    })
    .await??)
}

/// Picks where to save the project's metadata as a ComicInfo.xml, as a CBZ
/// export writes it: in the translation's language, listing every page.
#[tauri::command]
#[specta::specta]
pub async fn export_metadata(app: State<'_, Arc<App>>, window: Window<CefRuntime>) -> Result<()> {
    let session = app.session()?;
    let comic = exported_comic(&session)?.context("the project has no metadata")?;
    let pages: Vec<PageInfo> = session
        .lock()
        .project()
        .pages()
        .map(|page| PageInfo {
            width: page.size.width,
            height: page.size.height,
        })
        .collect();
    let picked = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_file_name("ComicInfo.xml")
        .add_filter("ComicInfo", &["xml"])
        .save_file()
        .await;
    if let Some(path) = picked.map(|file| file.path().to_owned()) {
        fs_err::write(path, comic.to_xml(&pages))?;
    }
    Ok(())
}
