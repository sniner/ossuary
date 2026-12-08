# ossuary-extract-ocr

Recognizes the text of scanned PDF pages and of images, and stores it as a
text file.

This extractor is a proof of concept. Its settings, its rules for which
pages are recognized, and the attributes it records may still change.

An [extractor](../docs/extractors.md) for ossuary with two contracts:

- `pdf` recognizes the pages of a PDF that have no usable text of their
  own.
- `image` recognizes JPEG, PNG and TIFF images.

Both write the text as `text.txt`, a derived file of type `text/plain`
that `grep` and the extractors for plain text read like any other.

## Requirements

[OCRmyPDF](https://ocrmypdf.readthedocs.io/) does the recognition; it is
tested with version 17. The `pdf` contract also needs `pdftotext` from
poppler.

On Linux, OCRmyPDF uses Tesseract:

```console
$ apt install ocrmypdf poppler-utils tesseract-ocr-deu   # Debian, Ubuntu
```

On macOS, it uses the text recognition built into the system, through the
plugin [OCRmyPDF-AppleOCR](https://github.com/mkyt/OCRmyPDF-AppleOCR). The
plugin is a Python package that has to be installed together with
OCRmyPDF. It uses Tesseract to detect the orientation of pages.

```console
$ brew install poppler tesseract
$ uv tool install ocrmypdf --with ocrmypdf-appleocr
```

`--identify` fails with a message naming what to install when `ocrmypdf` or
`pdftotext` is missing. What OCRmyPDF needs in turn, such as the language
data for Tesseract, is reported by OCRmyPDF for each file; such a file is
examined again in the next run.

## Settings

`OSSUARY_OCR_LANGUAGES` sets the languages of the documents, as language
codes joined by `+`, such as `deu+eng`. Default: `eng`. On macOS, the codes
must be ones the plugin supports (see its README).

A file is recognized once. After changing the languages, run
`ossuary extract ocr --full` to recognize the files again.

## Which pages are recognized

The `pdf` contract reads the text of each page with `pdftotext` first. A
page is recognized when that text is empty or consists mostly of invalid
characters (the same rule as for `ossuary-extract-pdf`). A PDF whose pages
all have text is not recognized at all, and gets no text file from this
extractor.

Pages are straightened and turned upright before recognition. A
recognized page is kept when its text has at least three words of three or
more letters; this drops what recognition finds on photos and empty pages.
When no page is kept, no text file is written.

`text.txt` has one section per page, ending with a form feed, as in the
output of `pdftotext`. Pages that were not recognized or not kept have an
empty section, so the sections line up with the pages of the document.

## Recorded attributes

On `text.txt`:

```
ocr:engine = "ocrmypdf 17.14.2, tesseract"
ocr:languages = "deu+eng"
```

`ocr:engine` names the version of OCRmyPDF and the engine it was told to
use: `tesseract`, or `appleocr` on macOS. The version of the engine itself
is not recorded.

A PDF that cannot be read, or that is encrypted, gets a `prov:note` with the
reason, and no text file.

## Running it

Put the binary on the PATH next to `ossuary`, then:

```console
$ OSSUARY_OCR_LANGUAGES=deu+eng ossuary extract ocr
```

This runs both contracts; `ossuary extract ocr:pdf` runs only the one for
PDFs.

To run it by hand:

```console
$ ossuary-extract-ocr --identify
$ mkdir /tmp/out && ossuary-extract-ocr pdf /tmp/out < scan.pdf
```

## License

Apache License 2.0 (see [LICENSE](../LICENSE)).
