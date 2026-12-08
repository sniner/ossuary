//! OCR extractor: the text of scanned PDF pages and of images, recognized
//! by `ocrmypdf`.
//!
//! Speaks the extractor protocol in `docs/extractors.md` with two
//! contracts, `pdf` and `image`. Both write the recognized text as
//! `text.txt` into the directory they are given, one section per page,
//! each ended by a form feed as in `pdftotext` output.
//!
//! `pdf` runs `pdftotext` first and applies the tests of the `text`
//! contract of `ossuary-extract-pdf` to each page. A page with no text, or
//! with mostly invalid characters, goes to `ocrmypdf`; the other pages get
//! an empty section. A document whose pages all have usable text costs one
//! `pdftotext` run and no OCR.
//!
//! The protocol passes no settings, so they come from the environment:
//! `OSSUARY_OCR_LANGUAGES` for `ocrmypdf --language` and
//! `OSSUARY_OCR_ENGINE` for `ocrmypdf --ocr-engine`. Like the poppler
//! version for `ossuary-extract-pdf`, neither is part of the sources, so a
//! change reaches files already examined only through
//! `ossuary extract ocr --full`. Both are recorded on each text file.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use serde_json::json;

/// Raised when the same bytes would give a different text. A new engine or
/// new language data does not raise it; see the module documentation.
const PDF_GENERATION: u32 = 1;
const IMAGE_GENERATION: u32 = 1;

/// The image formats `ocrmypdf` reads.
const IMAGE_MIMES: [&str; 3] = ["image/jpeg", "image/png", "image/tiff"];

const LANGUAGES: &str = "OSSUARY_OCR_LANGUAGES";
const ENGINE: &str = "OSSUARY_OCR_ENGINE";

/// What `ocrmypdf` uses when `--language` is not given.
const DEFAULT_LANGUAGES: &str = "eng";
const DEFAULT_ENGINE: &str = "tesseract";

/// A recognized page is kept when it has at least this many words of three
/// or more letters. OCR of a photo or of an empty page gives scattered
/// fragments of one or two characters.
const WORDS_AT_LEAST: usize = 3;

/// `ocrmypdf` needs a resolution to turn an image into a page, and photos
/// often state none, or 72. The value only sets the page size; the image
/// is recognized at its own pixel size.
const IMAGE_DPI: &str = "300";

/// The start of the line `ocrmypdf` writes into the sidecar file in place
/// of the pages it did not recognize, such as `[OCR skipped on page(s) 1-2]`.
const SKIP_MARKER: &str = "[OCR skipped on page(s) ";

/// `ocrmypdf` exit codes for a file it cannot read. Every other failure
/// is treated as a problem of the installation.
const OCRMYPDF_INPUT_FILE: i32 = 2;
const OCRMYPDF_ENCRYPTED: i32 = 8;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--identify"] => identify(),
        ["pdf", directory] if !directory.starts_with('-') => {
            examine(Contract::Pdf, Path::new(directory))
        }
        ["image", directory] if !directory.starts_with('-') => {
            examine(Contract::Image, Path::new(directory))
        }
        _ => {
            eprintln!(
                "ossuary-extract-ocr: expected --identify, or `pdf DIR` or `image DIR` with the file on stdin"
            );
            ExitCode::FAILURE
        }
    }
}

#[derive(Clone, Copy)]
enum Contract {
    Pdf,
    Image,
}

/// The settings from the environment.
struct Settings {
    /// For `ocrmypdf --language`, such as `deu+eng`; `None` keeps its default.
    languages: Option<String>,
    /// For `ocrmypdf --ocr-engine`. Always passed: with `auto`, `ocrmypdf`
    /// picks among the engines installed, and the record could not say
    /// which one recognized the text.
    engine: String,
}

impl Settings {
    fn from_env() -> Result<Self, String> {
        let languages = setting(LANGUAGES)?;
        if let Some(value) = &languages
            && !language_codes(value)
        {
            return Err(format!(
                "{LANGUAGES} is `{value}`; set it to tesseract language codes joined by `+`, such as `deu+eng`"
            ));
        }
        let engine = setting(ENGINE)?.unwrap_or_else(|| DEFAULT_ENGINE.to_string());
        if !engine
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        {
            return Err(format!(
                "{ENGINE} is `{engine}`; set it to an engine that `ocrmypdf --ocr-engine` accepts, such as `tesseract`"
            ));
        }
        Ok(Self { languages, engine })
    }

    fn languages(&self) -> &str {
        self.languages.as_deref().unwrap_or(DEFAULT_LANGUAGES)
    }
}

/// An environment variable, with empty meaning unset.
fn setting(name: &str) -> Result<Option<String>, String> {
    match std::env::var(name) {
        Ok(value) if value.trim().is_empty() => Ok(None),
        Ok(value) => Ok(Some(value.trim().to_string())),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!("{name} is not valid UTF-8")),
    }
}

/// Whether `value` has the form of `tesseract -l`: codes such as `deu` or
/// `chi_sim`, joined by `+`.
fn language_codes(value: &str) -> bool {
    value
        .split('+')
        .all(|code| !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// The two contracts, once the programs they run are known to be there. A
/// missing program or language pack fails here, once, instead of failing
/// every file of a run.
fn identify() -> ExitCode {
    if let Err(problem) = Settings::from_env().and_then(|settings| check_tools(&settings)) {
        eprintln!("{problem}");
        return ExitCode::FAILURE;
    }
    println!(
        "{}",
        json!({
            "ossuary-extractor": 1,
            "contract": "pdf",
            "source": format!("extractor:ocr-pdf/{PDF_GENERATION}"),
            "mimes": ["application/pdf"],
            "derives": true,
        })
    );
    println!(
        "{}",
        json!({
            "ossuary-extractor": 1,
            "contract": "image",
            "source": format!("extractor:ocr-image/{IMAGE_GENERATION}"),
            "mimes": IMAGE_MIMES,
            "derives": true,
        })
    );
    ExitCode::SUCCESS
}

fn check_tools(settings: &Settings) -> Result<(), String> {
    if !on_path("ocrmypdf", "--version") {
        return Err(
            "no `ocrmypdf` on PATH; install OCRmyPDF (Homebrew: ocrmypdf, Debian: ocrmypdf), then run again"
                .into(),
        );
    }
    if !on_path("pdftotext", "-v") {
        return Err(
            "no `pdftotext` on PATH; install poppler (Homebrew: poppler, Debian: poppler-utils), then run again"
                .into(),
        );
    }
    // Other engines bring their own models; only tesseract has language
    // packs that can be checked from here.
    if settings.engine != "tesseract" {
        return Ok(());
    }
    let Some(installed) = tesseract_languages() else {
        return Err(
            "no `tesseract` on PATH; install Tesseract (Homebrew: tesseract, Debian: tesseract-ocr), then run again"
                .into(),
        );
    };
    let has = |code: &str| installed.iter().any(|have| have == code);
    if !has("osd") {
        return Err(
            "tesseract has no `osd` data, which the detection of rotated pages needs; install it (Homebrew: tesseract, Debian: tesseract-ocr-osd), then run again"
                .into(),
        );
    }
    if let Some(code) = settings.languages().split('+').find(|code| !has(code)) {
        let homebrew = if code == "eng" {
            "tesseract"
        } else {
            "tesseract-lang"
        };
        let install = format!("install it (Homebrew: {homebrew}, Debian: tesseract-ocr-{code})");
        return Err(if settings.languages.is_some() {
            format!(
                "tesseract has no language data for `{code}` from {LANGUAGES}; {install} or remove it from {LANGUAGES}, then run again"
            )
        } else {
            format!(
                "tesseract has no language data for `{code}`, the default while {LANGUAGES} is not set; {install} or set {LANGUAGES}, then run again"
            )
        });
    }
    Ok(())
}

/// Whether the program can be started. Only "not found" counts as absent;
/// what it prints and its exit code do not matter here.
fn on_path(program: &str, argument: &str) -> bool {
    !matches!(
        Command::new(program)
            .arg(argument)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
        Err(error) if error.kind() == io::ErrorKind::NotFound
    )
}

/// The language packs tesseract has, or `None` when it cannot be started.
fn tesseract_languages() -> Option<Vec<String>> {
    let output = Command::new("tesseract")
        .arg("--list-langs")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    // The first line names the data directory.
    Some(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .skip(1)
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect(),
    )
}

fn examine(contract: Contract, directory: &Path) -> ExitCode {
    let settings = match Settings::from_env() {
        Ok(settings) => settings,
        Err(problem) => {
            eprintln!("ossuary-extract-ocr: {problem}");
            return ExitCode::FAILURE;
        }
    };
    let mut bytes = Vec::new();
    if let Err(error) = io::stdin().read_to_end(&mut bytes) {
        eprintln!("ossuary-extract-ocr: reading stdin: {error}");
        return ExitCode::FAILURE;
    }
    // ocrmypdf and pdftotext read files, not stdin. Files in the directory
    // that are not announced are deleted by the orchestrator.
    let input = directory.join("input");
    let done = std::fs::write(&input, &bytes).and_then(|()| match contract {
        Contract::Pdf => pdf(&input, directory, &settings),
        Contract::Image => image(&input, directory, &settings),
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ossuary-extract-ocr: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The `pdf` contract: OCR for the pages without usable text.
fn pdf(input: &Path, directory: &Path, settings: &Settings) -> io::Result<()> {
    let pages = match text_layer(input)? {
        Layer::Pages(pages) => pages,
        Layer::Unreadable => {
            note("pdftotext could not read this document; no OCR");
            return Ok(());
        }
        Layer::Forbidden => {
            note("the document does not permit text extraction; no OCR");
            return Ok(());
        }
    };
    let wanted: Vec<usize> = pages
        .iter()
        .enumerate()
        .filter(|(_, page)| without_text(page))
        .map(|(index, _)| index + 1)
        .collect();
    if wanted.is_empty() {
        return Ok(());
    }
    let recognized = match ocrmypdf(input, directory, settings, Some(&wanted))? {
        Ok(sidecar) => sections(&sidecar),
        Err(sentence) => {
            note(&sentence);
            return Ok(());
        }
    };
    let text = if recognized.len() == wanted.len() {
        let mut text = vec![String::new(); pages.len()];
        for (page, section) in wanted.iter().zip(recognized) {
            text[page - 1] = section;
        }
        text
    } else {
        eprintln!(
            "ossuary-extract-ocr: {} page(s) sent to OCR, {} recognized; the text file does not keep the page positions",
            wanted.len(),
            recognized.len()
        );
        recognized
    };
    write_text(directory, &text, settings)
}

/// The `image` contract: OCR for every page of the image.
fn image(input: &Path, directory: &Path, settings: &Settings) -> io::Result<()> {
    match ocrmypdf(input, directory, settings, None)? {
        Ok(sidecar) => write_text(directory, &sections(&sidecar), settings),
        Err(sentence) => {
            note(&sentence);
            Ok(())
        }
    }
}

/// What `pdftotext` finds in a document.
enum Layer {
    /// The text of each page.
    Pages(Vec<String>),
    /// `pdftotext` cannot open the document.
    Unreadable,
    /// The document does not permit text extraction.
    Forbidden,
}

fn text_layer(input: &Path) -> io::Result<Layer> {
    let output = Command::new("pdftotext")
        .args(["-q", "-enc", "UTF-8"])
        .arg(input)
        .arg("-")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| io::Error::new(error.kind(), format!("running pdftotext: {error}")))?;
    match output.status.code() {
        Some(0) => Ok(Layer::Pages(pages_of(&String::from_utf8_lossy(
            &output.stdout,
        )))),
        Some(1) => Ok(Layer::Unreadable),
        Some(3) => Ok(Layer::Forbidden),
        _ => Err(io::Error::other(format!(
            "pdftotext failed ({})",
            output.status
        ))),
    }
}

/// The pages of `pdftotext` output, which ends every page with a form feed.
fn pages_of(text: &str) -> Vec<String> {
    let mut pages: Vec<String> = text.split('\x0c').map(str::to_string).collect();
    if pages.last().is_some_and(String::is_empty) {
        pages.pop();
    }
    pages
}

/// The tests of `ossuary-extract-pdf`, applied to one page: nothing but
/// whitespace, or more than half of the other characters invalid.
fn without_text(page: &str) -> bool {
    let mut invalid = 0usize;
    let mut ink = 0usize;
    for character in page.chars().filter(|character| !character.is_whitespace()) {
        ink += 1;
        if unwritable(character) {
            invalid += 1;
        }
    }
    ink == 0 || invalid * 2 > ink
}

/// The ranges `ossuary-extract-pdf` counts as invalid: what `pdftotext`
/// gives for glyphs of fonts without a `ToUnicode` map.
fn unwritable(character: char) -> bool {
    let code = u32::from(character);
    character.is_control()
        || character == '\u{FFFD}'
        || matches!(code, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x10_0000..=0x10_FFFD)
        || matches!(code, 0xFDD0..=0xFDEF)
        || code & 0xFFFE == 0xFFFE
}

/// Runs `ocrmypdf` and returns the text of its sidecar file, or the note
/// for a file it cannot read. `pages` limits a PDF to those pages, counted
/// from 1 and in ascending order.
fn ocrmypdf(
    input: &Path,
    directory: &Path,
    settings: &Settings,
    pages: Option<&[usize]>,
) -> io::Result<Result<String, String>> {
    let sidecar = directory.join("sidecar.txt");
    let mut command = Command::new("ocrmypdf");
    command
        .args(["--quiet", "--output-type", "none"])
        // --pages has already chosen the pages without text; force-ocr also
        // recognizes those whose text layer is only invalid characters.
        .arg("--force-ocr")
        .args(["--rotate-pages", "--deskew"])
        // No PDF is written, so there is no signature to invalidate; without
        // the option ocrmypdf refuses signed documents.
        .arg("--invalidate-digital-signatures")
        .args(["--image-dpi", IMAGE_DPI])
        .args(["--ocr-engine", &settings.engine])
        .arg("--sidecar")
        .arg(&sidecar);
    if let Some(languages) = &settings.languages {
        command.args(["--language", languages]);
    }
    if let Some(pages) = pages {
        command.args(["--pages", &page_list(pages)]);
    }
    let output = command
        .arg(input)
        .arg("-")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| io::Error::new(error.kind(), format!("running ocrmypdf: {error}")))?;
    match output.status.code() {
        Some(0) => match std::fs::read(&sidecar) {
            Ok(bytes) => Ok(Ok(String::from_utf8_lossy(&bytes).into_owned())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Ok(String::new())),
            Err(error) => Err(error),
        },
        Some(OCRMYPDF_INPUT_FILE) => Ok(Err("ocrmypdf could not read this file".into())),
        Some(OCRMYPDF_ENCRYPTED) => Ok(Err(
            "the document is encrypted; ocrmypdf does not read encrypted documents".into(),
        )),
        _ => Err(io::Error::other(format!(
            "ocrmypdf failed ({}): {}",
            output.status,
            last_line(&output.stderr)
        ))),
    }
}

fn page_list(pages: &[usize]) -> String {
    pages
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// The recognized pages in a sidecar file. Sections are separated by form
/// feeds; a run of pages that were not recognized is one section holding
/// only the skip marker.
fn sections(sidecar: &str) -> Vec<String> {
    sidecar
        .split('\x0c')
        .filter(|section| !section.trim_start().starts_with(SKIP_MARKER))
        .map(str::to_string)
        .collect()
}

/// Whether a recognized page holds text, see [`WORDS_AT_LEAST`].
fn readable(page: &str) -> bool {
    page.split(|character: char| !character.is_alphabetic())
        .filter(|word| word.chars().count() >= 3)
        .count()
        >= WORDS_AT_LEAST
}

/// Writes `text.txt` with one section per page, each ended by a form feed,
/// and announces it. A page that is not [`readable`] gets an empty section;
/// with no readable page there is no file.
fn write_text(directory: &Path, pages: &[String], settings: &Settings) -> io::Result<()> {
    if !pages.iter().any(|page| readable(page)) {
        return Ok(());
    }
    let mut text = String::new();
    for page in pages {
        if readable(page) {
            text.push_str(page);
        }
        text.push('\x0c');
    }
    std::fs::write(directory.join("text.txt"), text)
        .map_err(|error| io::Error::new(error.kind(), format!("writing text.txt: {error}")))?;
    println!("{}", json!({ "file": "text.txt", "mime": "text/plain" }));
    println!(
        "{}",
        json!({ "file": "text.txt", "attribute": "ocr:engine", "value": engine(settings) })
    );
    println!(
        "{}",
        json!({ "file": "text.txt", "attribute": "ocr:languages", "value": settings.languages() })
    );
    Ok(())
}

/// The programs that recognized the text, with their versions where they
/// report one, such as `ocrmypdf 17.14.2, tesseract 5.5.5`.
fn engine(settings: &Settings) -> String {
    let ocrmypdf = first_line("ocrmypdf", "--version").map_or_else(
        || "ocrmypdf".to_string(),
        |version| format!("ocrmypdf {version}"),
    );
    // tesseract's first line is already "tesseract 5.5.5".
    let engine = if settings.engine == "tesseract" {
        first_line("tesseract", "--version")
    } else {
        None
    };
    format!(
        "{ocrmypdf}, {}",
        engine.unwrap_or_else(|| settings.engine.clone())
    )
}

fn first_line(program: &str, argument: &str) -> Option<String> {
    let output = Command::new(program)
        .arg(argument)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    (output.status.success() && !line.is_empty()).then_some(line)
}

fn last_line(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("no message")
        .trim()
        .to_string()
}

/// A note goes on the record as `prov:note` and to stderr, in the same words.
fn note(sentence: &str) {
    println!("{}", json!({ "attribute": "prov:note", "value": sentence }));
    eprintln!("ossuary-extract-ocr: {sentence}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdftotext_output_splits_into_pages() {
        assert_eq!(pages_of("one\n\x0ctwo\n\x0c"), ["one\n", "two\n"]);
        assert_eq!(
            pages_of("one\n\x0c\x0c"),
            ["one\n", ""],
            "an empty last page stays"
        );
        assert_eq!(pages_of(""), Vec::<String>::new());
    }

    #[test]
    fn pages_without_text_are_blank_or_mostly_invalid() {
        assert!(without_text(" \n\t"));
        assert!(without_text("\u{1}\u{2}\u{3} a"));
        assert!(without_text("\u{E001}\u{E002}\u{E003}"));
        assert!(!without_text("Rechnung Nr. 2026-0412"));
        assert!(!without_text("ab\u{1}"), "half or less invalid is text");
    }

    #[test]
    fn skip_markers_are_dropped_and_recognized_pages_keep_their_order() {
        let sidecar = "[OCR skipped on page(s) 1-2]\x0cpage three\n\x0c\x0c[OCR skipped on page(s) 5]\x0cpage six\n";
        assert_eq!(sections(sidecar), ["page three\n", "", "page six\n"]);
    }

    #[test]
    fn an_empty_sidecar_is_one_empty_page() {
        assert_eq!(sections(""), [""]);
    }

    #[test]
    fn fragments_are_not_readable() {
        assert!(readable("Sehr geehrte Damen und Herren"));
        assert!(!readable("ee ; Pe ~ a i |"));
        assert!(
            !readable("Ausfahrt freihalten"),
            "two words are below the limit"
        );
        assert!(readable("für die Lieferung"), "letters beyond ASCII count");
    }

    #[test]
    fn language_settings_have_the_tesseract_form() {
        assert!(language_codes("deu"));
        assert!(language_codes("deu+eng+chi_sim"));
        assert!(!language_codes("de,en"));
        assert!(!language_codes("-l deu"));
        assert!(!language_codes("deu+"));
    }

    #[test]
    fn page_lists_are_comma_separated() {
        assert_eq!(page_list(&[3, 4, 6]), "3,4,6");
    }
}
