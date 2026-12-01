//! Pages from files: images, ZIP, CBZ, RAR, and CBR archives of them, and PDFs
//! rendered with hayro, in name order. Each becomes a file of the project and
//! a page made from it. An archive's or a folder's ComicInfo.xml becomes the
//! project's metadata (a fork addition).

use std::{
    cell::RefCell,
    io::{self, Read as _, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, LazyLock},
};

use anyhow::{Context as _, bail};
use fs_err::File;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use hayro::{
    PixmapSettings, RenderCache, RenderSettings,
    hayro_interpret::InterpreterSettings,
    hayro_syntax::Pdf,
    render,
    vello_cpu::{Pixels, color::palette::css::WHITE, peniko::ImageAlphaType},
};
use image::{ExtendedColorType, ImageEncoder as _, ImageFormat, codecs::png::PngEncoder};
use koharu_scene::{ComicInfo, ComicInfoRead, Edit, Hash, Op};
use rars::ArchiveReader;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use specta::Type;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::app::App;

#[derive(Clone, Copy, Debug, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ImportSource {
    Files,
    /// Every page file directly in a folder.
    Folder,
}

/// The page files the file dialog offers.
const EXTENSIONS: [&str; 10] = [
    "png", "jpg", "jpeg", "webp", "avif", "zip", "cbz", "rar", "cbr", "pdf",
];

/// PDF points to pixels at 300 DPI, which keeps fine lettering and line art.
/// An A4 page is about 33 MiB of RGBA at this scale; each thread renders one
/// page at a time, so its buffer goes before the thread's next.
pub(super) const PDF_SCALE: f32 = 300.0 / 72.0;

/// The files an OS leaves in a folder it archives, which aren't pages:
/// macOS's resource forks and Finder settings, and Windows's thumbnail cache
/// and folder settings.
static METADATA: LazyLock<GlobSet> = LazyLock::new(|| {
    let mut set = GlobSetBuilder::new();
    for pattern in [
        "**/__MACOSX/**",
        "**/._*",
        "**/.DS_Store",
        "**/Thumbs.db",
        "**/desktop.ini",
    ] {
        set.add(
            GlobBuilder::new(pattern)
                .case_insensitive(true)
                .literal_separator(true)
                .build()
                .expect("the patterns are globs"),
        );
    }
    set.build().expect("the patterns are globs")
});

/// Whether a file or an archive member's name is an image a page can be.
fn raster(name: &Path) -> bool {
    matches!(
        ImageFormat::from_path(name),
        Ok(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Avif)
    )
}

/// Reads a page file's pages: their images, encoded, in order, and the
/// ComicInfo.xml an archive carries.
type Reader = fn(&Path) -> anyhow::Result<Book>;

/// A page file's pages, and its ComicInfo.xml, if it has one, as it was
/// stored: one that can't be read mustn't keep the pages out.
struct Book {
    pages: Vec<Vec<u8>>,
    comic: Option<Vec<u8>>,
}

impl From<Vec<Vec<u8>>> for Book {
    fn from(pages: Vec<Vec<u8>>) -> Self {
        Self { pages, comic: None }
    }
}

/// What an import found besides its pages. Fork addition.
#[derive(Debug, Default, Serialize, Type)]
pub struct Imported {
    /// Metadata the import found and didn't apply, since the project has
    /// metadata of its own that differs; the interface asks which to keep.
    pub comic: Option<ComicInfo>,
    /// The elements of the ComicInfo.xml found that ComicInfo lacks, which
    /// were left out.
    pub dropped: Vec<String>,
    /// Why the ComicInfo.xml found couldn't be read; the pages still came in.
    pub unreadable: Option<String>,
    /// Metadata the agent's model read from a file in another format, which
    /// the user reviews before it's applied.
    pub draft: Option<ComicInfo>,
}

/// ComicInfo.xml, as readers look for it at an archive's root, in any case.
fn comic_info(name: &str) -> bool {
    name.eq_ignore_ascii_case("ComicInfo.xml")
}

/// Reads a ComicInfo.xml's bytes: UTF-8 text, with or without its byte
/// order mark.
pub(crate) fn read_comic(bytes: &[u8]) -> std::result::Result<ComicInfoRead, String> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| "it isn't UTF-8 text".to_owned())?;
    ComicInfo::from_xml(text)
}

/// Whether `comic` holds anything: a project whose fields were all emptied
/// has metadata of no use.
pub(crate) fn any(comic: Option<&ComicInfo>) -> Option<&ComicInfo> {
    comic.filter(|comic| **comic != ComicInfo::default())
}

/// Whether `path` is a ComicInfo.xml.
fn is_comic_info(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(comic_info)
}

/// An archive's images by member name.
type Members = Vec<(String, Vec<u8>)>;

/// How a page file's pages are read, or `None` when it holds none.
fn reader(path: &Path) -> Option<Reader> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "zip" | "cbz" => Some(extract_zip),
        "rar" | "cbr" => Some(extract_rar),
        "pdf" => Some(|path| render_pdf(path).map(Book::from)),
        _ if raster(path) => Some(|path| Ok(vec![fs_err::read(path)?].into())),
        _ => None,
    }
}

/// Picks files or a folder and adds their pages after the project's last: the
/// files in name order, numbers by value, an archive's or a PDF's own pages in
/// theirs. The first ComicInfo.xml among them, or a folder's own, becomes the
/// project's metadata when it has none, in the same undo step; when it has
/// other metadata, the answer holds the one found.
#[tauri::command]
#[specta::specta]
pub async fn import(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    source: ImportSource,
) -> Result<Imported> {
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    let mut paths: Vec<PathBuf> = match source {
        ImportSource::Files => match dialog.add_filter("Pages", &EXTENSIONS).pick_files().await {
            Some(files) => files.iter().map(|file| file.path().to_owned()).collect(),
            None => return Ok(Imported::default()),
        },
        ImportSource::Folder => match dialog.pick_folder().await {
            Some(folder) => fs_err::read_dir(folder.path())?
                .filter_map(|entry| Some(entry.ok()?.path()))
                .filter(|path| path.is_file() && (reader(path).is_some() || is_comic_info(path)))
                .collect(),
            None => return Ok(Imported::default()),
        },
    };
    alphanumeric_sort::sort_slice_by_os_str_key(&mut paths, |path| {
        path.file_name().unwrap_or(path.as_os_str())
    });
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let project = app.session()?.lock().project();
        let (mut edit, comic) = pages(&paths, project.pages().count())?;
        let mut imported = Imported::default();
        match comic.as_deref().map(read_comic) {
            None => {}
            Some(Err(error)) => imported.unreadable = Some(error),
            Some(Ok(read)) => {
                imported.dropped = read.dropped;
                match any(project.meta().comic.as_ref()) {
                    _ if any(Some(&read.info)).is_none() => {}
                    None => edit.ops.extend(set_comic(&read.info)),
                    Some(own) if *own == read.info => {}
                    Some(_) => imported.comic = Some(read.info),
                }
            }
        }
        app.edit(edit)?;
        Ok(imported)
    })
    .await??)
}

/// The ops that make `info` the project's metadata in place of what it had:
/// a merge patch alone would keep the fields `info` leaves unset.
pub(crate) fn set_comic(info: &ComicInfo) -> [Op; 2] {
    [
        Op::UpdateMeta {
            patch: json!({ "comic": null }),
        },
        Op::UpdateMeta {
            patch: json!({ "comic": info }),
        },
    ]
}

/// The edit that adds the pages `paths` hold, in order, from page `start`,
/// and the bytes of the first ComicInfo.xml among them: an archive's, or one
/// of `paths`.
pub(crate) fn pages(paths: &[PathBuf], start: usize) -> anyhow::Result<(Edit, Option<Vec<u8>>)> {
    let books: Vec<Book> = paths
        .par_iter()
        .map(|path| {
            if is_comic_info(path) {
                let comic = Some(fs_err::read(path)?);
                return Ok(Book {
                    pages: Vec::new(),
                    comic,
                });
            }
            let read = reader(path).with_context(|| {
                format!("{} isn't an image, an archive, or a PDF", path.display())
            })?;
            read(path)
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let comic = books.iter().find_map(|book| book.comic.clone());
    let pages: Vec<Vec<u8>> = books.into_iter().flat_map(|book| book.pages).collect();
    let mut ops = Vec::with_capacity(pages.len() * 2);
    for (index, bytes) in pages.into_iter().enumerate() {
        let background = Some(Hash::of(&bytes));
        ops.push(Op::AddFile { bytes });
        ops.push(Op::AddPage {
            id: None,
            index: start + index,
            size: None,
            background,
        });
    }
    let edit = Edit {
        label: "import".to_owned(),
        ops,
    };
    Ok((edit, comic))
}

/// The edit that makes a new project of the book at `paths`: its pages and,
/// when it carries a ComicInfo.xml, that as its metadata. What can't be read
/// of it is said on standard error, as the command line reports.
pub(crate) fn book(paths: &[PathBuf]) -> anyhow::Result<Edit> {
    let (mut edit, comic) = pages(paths, 0)?;
    match comic.as_deref().map(read_comic) {
        None => {}
        Some(Err(error)) => eprintln!("its ComicInfo.xml was left out: {error}"),
        Some(Ok(read)) => {
            if !read.dropped.is_empty() {
                eprintln!("left out of its ComicInfo.xml: {}", read.dropped.join(", "));
            }
            edit.ops.extend(set_comic(&read.info));
        }
    }
    Ok(edit)
}

/// An archive's images in name order, numbers by value, and the ComicInfo.xml
/// among its members, at its root.
fn in_name_order(path: &Path, mut members: Members) -> anyhow::Result<Book> {
    let comic = members
        .iter()
        .position(|(name, _)| comic_info(name))
        .map(|at| members.remove(at).1);
    if members.is_empty() {
        bail!("{} holds no images", path.display());
    }
    alphanumeric_sort::sort_slice_by_str_key(&mut members, |(name, _)| name);
    let pages = members.into_iter().map(|(_, bytes)| bytes).collect();
    Ok(Book { pages, comic })
}

/// A ZIP or CBZ archive's images and ComicInfo.xml.
fn extract_zip(path: &Path) -> anyhow::Result<Book> {
    let mut archive = zip::ZipArchive::new(File::open(path)?)
        .with_context(|| format!("failed to read the archive {}", path.display()))?;
    let mut images = Vec::new();
    for index in 0..archive.len() {
        let mut member = archive
            .by_index(index)
            .with_context(|| format!("failed to read member {index} of {}", path.display()))?;
        if member.is_dir() {
            continue;
        }
        let name = member
            .name()
            .with_context(|| format!("failed to read member {index}'s name in {}", path.display()))?
            .into_owned();
        let wanted = raster(Path::new(&name)) || comic_info(&name);
        if !wanted || METADATA.is_match(&name) {
            continue;
        }
        let mut bytes = Vec::new();
        member
            .read_to_end(&mut bytes)
            .with_context(|| format!("failed to read {name:?} in {}", path.display()))?;
        images.push((name, bytes));
    }
    in_name_order(path, images)
}

/// Writes into the RAR member opened last, which is the one being extracted:
/// `extract_to` writes each member whole before it opens the next.
struct LastMember(Rc<RefCell<Members>>);

impl Write for LastMember {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0
            .borrow_mut()
            .last_mut()
            .expect("a member is opened before it's written")
            .1
            .extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A RAR or CBR archive's images and ComicInfo.xml.
fn extract_rar(path: &Path) -> anyhow::Result<Book> {
    let archive = ArchiveReader::read_path(path)
        .with_context(|| format!("failed to open the archive {}", path.display()))?;
    let images = Rc::new(RefCell::new(Vec::new()));
    archive
        .extract_to(None, |entry| {
            let name = entry.name_lossy();
            let member = Path::new(&name);
            let wanted = raster(member) || comic_info(&name);
            if entry.is_directory || !wanted || METADATA.is_match(member) {
                return Ok(Box::new(io::sink()));
            }
            images.borrow_mut().push((name, Vec::new()));
            Ok(Box::new(LastMember(Rc::clone(&images))))
        })
        .with_context(|| format!("failed to extract {}", path.display()))?;
    in_name_order(path, images.take())
}

/// A PDF's pages, each rendered with hayro, in parallel. hayro's cache isn't
/// thread-safe, so each thread keeps its own.
fn render_pdf(path: &Path) -> anyhow::Result<Vec<Vec<u8>>> {
    let pdf = Pdf::new(fs_err::read(path)?)
        .map_err(|error| anyhow::anyhow!("failed to parse {}: {error:?}", path.display()))?;
    let pages = pdf.pages();
    if pages.is_empty() {
        bail!("{} has no pages", path.display());
    }
    let pixmap = PixmapSettings {
        x_scale: PDF_SCALE,
        y_scale: PDF_SCALE,
        bg_color: WHITE,
    };
    pages
        .par_iter()
        .enumerate()
        .map_init(RenderCache::new, |cache, (index, page)| {
            let rendered = render(
                page,
                cache,
                &InterpreterSettings::default(),
                &RenderSettings::default(),
                &pixmap,
            );
            let (width, height) = (rendered.width().into(), rendered.height().into());
            let (pixels, color) = match rendered.try_take_rgb8(ImageAlphaType::Alpha) {
                Pixels::Rgb8(pixels) => (pixels, ExtendedColorType::Rgb8),
                Pixels::Rgba8(pixels) => (pixels, ExtendedColorType::Rgba8),
            };
            let mut png = Vec::new();
            PngEncoder::new(&mut png)
                .write_image(&pixels, width, height, color)
                .with_context(|| {
                    format!("failed to encode page {} of {}", index + 1, path.display())
                })?;
            Ok(png)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{GenericImageView as _, ImageFormat, RgbaImage};

    /// AVIF pages decode, which only links when dav1d is installed.
    #[test]
    fn an_avif_page_decodes() -> anyhow::Result<()> {
        let mut avif = Vec::new();
        RgbaImage::from_pixel(16, 8, image::Rgba([200, 30, 30, 255]))
            .write_to(&mut Cursor::new(&mut avif), ImageFormat::Avif)?;
        assert!(super::raster(std::path::Path::new("page.avif")));
        assert_eq!(image::load_from_memory(&avif)?.dimensions(), (16, 8));
        Ok(())
    }

    /// A CBZ's ComicInfo.xml, named in any case, comes with its pages and
    /// isn't one of them.
    #[test]
    fn a_cbz_brings_its_comicinfo() -> anyhow::Result<()> {
        use std::io::Write as _;

        let path =
            std::env::temp_dir().join(format!("koharu-comicinfo-{}.cbz", std::process::id()));
        let mut png = Vec::new();
        RgbaImage::new(4, 4).write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;
        let xml = "<ComicInfo><Series>A series</Series></ComicInfo>";
        let mut archive = ::zip::ZipWriter::new(fs_err::File::create(&path)?);
        let options = ::zip::write::SimpleFileOptions::default();
        for name in ["002.png", "001.png"] {
            archive.start_file(name, options)?;
            archive.write_all(&png)?;
        }
        archive.start_file("comicinfo.xml", options)?;
        archive.write_all(xml.as_bytes())?;
        archive.finish()?;
        let read = super::pages(std::slice::from_ref(&path), 0);
        let _ = fs_err::remove_file(&path);
        let (edit, comic) = read?;
        // A file and a page for each image.
        assert_eq!(edit.ops.len(), 4);
        assert_eq!(comic.as_deref(), Some(xml.as_bytes()));
        Ok(())
    }

    /// A ComicInfo.xml that isn't UTF-8 is unreadable, but one with UTF-8's
    /// byte order mark reads.
    #[test]
    fn a_comicinfo_reads_only_as_utf8() {
        let latin1 = b"<ComicInfo><Series>Caf\xe9</Series></ComicInfo>";
        assert!(super::read_comic(latin1).is_err());
        let marked = b"\xEF\xBB\xBF<ComicInfo><Series>Caf\xc3\xa9</Series></ComicInfo>";
        let read = super::read_comic(marked).expect("it reads");
        assert_eq!(read.info.series.as_deref(), Some("Café"));
    }
}
