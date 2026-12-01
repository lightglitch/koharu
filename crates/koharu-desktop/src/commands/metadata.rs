//! The project's metadata on its own: a ComicInfo.xml read into it, or
//! written from it, beside the CBZ import and export that carry it, and a
//! file in another format read by the agent's model. Fork addition.

use std::{future::IntoFuture as _, sync::Arc};

use anyhow::{Context as _, anyhow};
use indoc::indoc;
use koharu_agent::AgentConfig;
use koharu_llm::{
    Size,
    rig::completion::{GenerationOptions, Message},
};
use koharu_scene::{ComicInfo, Edit, PageInfo};
use serde_json::Value;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::{
    Result,
    export::exported_comic,
    import::{Imported, any, read_comic, set_comic},
};
use crate::app::App;

/// The files Import offers: ComicInfo.xml, and what the model reads.
const FORMATS: [&str; 8] = ["xml", "json", "txt", "md", "nfo", "opf", "yaml", "yml"];

/// What the agent's model is told when it reads a file into ComicInfo.
const READ: &str = indoc! {"
    You read a book's metadata from a file in any format, such as JSON, plain text, or another XML, and answer it as ComicInfo, the metadata a CBZ carries as ComicInfo.xml.
    Take only what the file says, in its own words and language; a field it doesn't give is null. Don't translate, guess, or invent anything.
    Lists, such as Genre, Tags, Characters, or each credit's names, are comma-separated.
    Number is the book's number in its series and Volume its volume; Count is how many books the series has, only when the file says so.
    Year, Month and Day are the book's publication date.
    LanguageISO is the language of the book's text, as an ISO 639-1 code such as ja.
    Manga is YesAndRightToLeft for manga read right to left, Yes for manga read left to right, and No for other comics.
    Web is the book's or its series' web pages, separated by spaces."};

/// The most of a file the model is shown, in characters.
const READ_LIMIT: usize = 64 * 1024;

/// Picks a file of the book's metadata. A ComicInfo.xml becomes the
/// project's metadata in place of what it had, as one undo step, and the
/// answer names the elements left out. Any other file, such as JSON or
/// text, is read by the agent's model, and the answer holds what it read
/// for the user to review; nothing is applied.
#[tauri::command]
#[specta::specta]
pub async fn import_metadata(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
) -> Result<Imported> {
    let picked = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("Metadata", &FORMATS)
        .pick_file()
        .await;
    let Some(path) = picked.map(|file| file.path().to_owned()) else {
        return Ok(Imported::default());
    };
    let bytes = fs_err::read(&path)?;
    let xml = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("xml"));
    // Another XML, such as a library's own, goes to the model as other text.
    if let Some(read) = xml.then(|| read_comic(&bytes).ok()).flatten() {
        app.edit(Edit {
            label: "import_metadata".to_owned(),
            ops: set_comic(&read.info).into(),
        })?;
        return Ok(Imported {
            dropped: read.dropped,
            ..Imported::default()
        });
    }
    let text =
        String::from_utf8(bytes).map_err(|_| anyhow!("{} isn't UTF-8 text", path.display()))?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let draft = read_with_model(&name, &text).await?;
    Ok(Imported {
        draft: Some(draft),
        ..Imported::default()
    })
}

/// What the agent's model reads of the book's metadata in `text`, the file
/// `name`'s, held to ComicInfo's schema.
async fn read_with_model(name: &str, text: &str) -> anyhow::Result<ComicInfo> {
    let config: AgentConfig = koharu_config::get()?;
    let reference = config
        .model
        .context("no agent model is set in the preferences; it reads metadata")?;
    let model = koharu_llm::connect(&reference, Size::AGENT).await?;
    let mut options = GenerationOptions::default();
    if let Some(reasoning) = config.reasoning {
        options = options.reasoning(reasoning);
    }
    let text: String = text.chars().take(READ_LIMIT).collect();
    let response = koharu_llm::answers(&model, answer_schema()?)
        .preamble(READ)
        .options(options)
        .build()
        .prompt(Message::user(format!("The file {name}:\n\n{text}")))
        .into_future()
        .await?;
    let answer = response.output();
    // It may come fenced or wrapped in prose, as validation's does.
    let json = match (answer.find('{'), answer.rfind('}')) {
        (Some(start), Some(end)) if start < end => &answer[start..=end],
        _ => answer.as_str(),
    };
    let read: ComicInfo = serde_json::from_str(json).with_context(|| {
        format!(
            "the model's answer isn't ComicInfo: {}",
            answer.replace('\n', " ")
        )
    })?;
    any(Some(&read))
        .cloned()
        .with_context(|| format!("the model found no metadata in {name}"))
}

/// ComicInfo's schema for an answer: every field required, an unknown one
/// null, so rig's rewrite toward strict mode leaves it as it is, and without
/// the keywords strict mode refuses.
fn answer_schema() -> anyhow::Result<schemars::Schema> {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                for keyword in ["$schema", "title", "default", "format"] {
                    fields.remove(keyword);
                }
                fields.values_mut().for_each(strip);
            }
            Value::Array(values) => values.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut schema = serde_json::to_value(schemars::schema_for!(ComicInfo))?;
    // The fields are ComicInfo's names, none of them one of those keywords.
    strip(&mut schema);
    let fields: Vec<Value> = schema["properties"]
        .as_object()
        .context("ComicInfo's schema has its fields")?
        .keys()
        .map(|field| Value::String(field.clone()))
        .collect();
    schema["required"] = Value::Array(fields);
    schemars::Schema::try_from(schema).context("ComicInfo's answer schema isn't valid")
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

#[cfg(test)]
mod tests {
    /// The answer's schema requires every field, as strict mode needs, and
    /// keeps no keyword it refuses.
    #[test]
    fn the_answer_schema_requires_every_field() {
        let schema = serde_json::to_value(super::answer_schema().expect("a schema")).expect("JSON");
        let fields = schema["properties"].as_object().expect("fields");
        assert_eq!(
            schema["required"].as_array().expect("required").len(),
            fields.len()
        );
        assert!(fields.contains_key("Series") && fields.contains_key("LanguageISO"));
        let text = schema.to_string();
        assert!(
            !text.contains("\"default\"") && !text.contains("\"format\""),
            "{text}"
        );
    }
}
