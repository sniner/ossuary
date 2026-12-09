# The ossuary attribute vocabulary

*What the attributes mean. The [format](format.md) defines how a claim
is written; this document defines what the attributes mean and how a
reader turns the standing claims into a result. It can be extended at
any time: a new attribute or namespace does not require a new format
generation. Unknown attributes are valid: a claim that no program
understands yet is kept like any other and is not an error.*

## Reading rules

**Every attribute is a set.** An assertion adds a value, and a
retraction takes assertions out of the set: it names, by id, the
standing assertions of one value, or every standing assertion of the
attribute. No claim ever overwrites another.
The result for an attribute is its standing values, deduplicated: a
value asserted twice is in the set once. No attribute declares how many
values it may have, and none needs to: `user:tag` has several values
because several were asserted, and `file:size` has one because the
bytes have one size and every correct writer records the same value.

**A value records what must not be mixed up.** The set holds subject,
attribute and value, and not which claim a value came from. Two facts
that belong together are therefore one value: account and folder in
`mailbox:place`, latitude and longitude in `geo:position`. Recorded as
two attributes, two places would give two values each, and the set
would not show which belonged to which. The exception is a fact that is
the same for a whole run, such as the machine an ingest ran on. It is
recorded as a claim of its own in the same run, and a reader that needs
it reads the claims of that run: the machine of a `file:path` claim is
the `prov:host` claim on the same file in the same run.

**A writer that records observations retracts only its own.** The user
retracts a value, and with it every standing assertion of that value.
Ingest records what one machine has at its paths. When a file is no
longer there, it retracts the `file:path` claims that runs on this
machine wrote, and a path that another machine recorded as well stays
in the set. `mailbox:tag` is different: a message has one set of tags,
and a fetch retracts a tag it no longer sees, whichever account
recorded it.

**Narrowing is up to the reader.** A view that needs a single MIME type
for a file picks one, for example the newest or the one from the most
trusted source. That choice is the view's own policy, applied at query
time, and never the archive's. The set is the default result. Anything
narrower is an interpretation, and interpretations are not built into
attribute names, claim fields or this software. A query that depends on
who asserted a value (the extract worklist does) reads the claims
themselves, including their source: the set is the default view of an
attribute, but not the only one.

**Extractors record what the format contains, in a form that can be
searched.** An extractor records under the format's own names
(`exif:date-time-original`, for example). Where the format's own way
of writing a value cannot be searched as text, the extractor writes the
value in one fixed form: a date in RFC 3339, a list of addresses as one
claim per address. The form changes, the content does not: the value
states nothing that the file does not state, and a value that cannot be
read in this form is not recorded. The original form is still in the
file, which stays in the archive. The entry of each namespace below
says which values are rewritten this way.

**A value computed from several fields has a namespace of its own.** A
format's namespace holds what the format contains. When an extractor
computes a value from several fields, such as a position from the
degrees, minutes, seconds and hemisphere in EXIF, it records the result
under a namespace that names no format (`geo:`), in the same form
whatever format it was read from. The fields stay under the format's
namespace unchanged.

**Extractors do not interpret.** Which value is "the creation date",
when EXIF, a mail header and a PDF field each have one, is
interpretation. Interpretation is query-time policy, and the mapping
belongs in this document, where it can change without any change to
the log.

**Upgrades write their claims again, on purpose.** A new extractor
generation examines the files again and records what it finds, under a
source that names the new generation. A value that is already standing
stays one element of the set; a newly found value is added. A reader
that wants only the newest generation's values narrows by source at
query time, for example by ignoring everything from `extractor:exif/`
older than 3. The log keeps every claim ever written.

**Links are values.** The value of a relation is a full subject: the
bare hex digest, full length. There is no `link:` namespace: namespaces
group attributes by subject area, and the type of a value is vocabulary
metadata, declared in this document. The origin of a derived blob is
provenance, so it is recorded under `prov:`, next to `prov:host` and
`prov:examined`, and not in a namespace for relations. There is no
`prov:generated-by` either: every claim already names what wrote it, in
its source.

## Namespaces

- `prov:` is provenance, the archive's records of its own actions:
  which host ingested content, which extractors examined it, the notes
  they left, and which content was extracted from which. The call a
  claim was written in is not an attribute; it is the claim's `run`
  field, defined in the [format](format.md)
- `file:` describes the file as observed: its paths, names, size, type
  and mtimes, which are known for a file of any format as soon as it is
  ingested
- `user:` holds what the user states; the archive records it as given
- `exif:` holds EXIF fields verbatim, as read by `ossuary-extract-image`
- `raster:` describes the pixel grid as the file's header states it, as
  read by `ossuary-extract-image`. The values are numbers to search by,
  each with one fixed meaning: a width is always in pixels
- `geo:` holds a place on the earth in one form, whatever format states
  it: `geo:position`, computed by `ossuary-extract-image` from the GPS
  fields of EXIF. The fields themselves stay under `exif:`
- `xmp:` holds XMP properties verbatim, as read by
  `ossuary-extract-image`, with the schema's prefix included in the
  name: `xmp:dc-subject`, `xmp:photoshop-city`
- `iptc:` holds IPTC-IIM datasets verbatim (the press metadata format
  that predates XMP), as read by `ossuary-extract-image`
- `pdf:` holds PDF document information verbatim, as read by
  `ossuary-extract-pdf`
- `mail:` holds a message's own headers, as read by
  `ossuary-extract-mail`. The headers are recorded on the message, a
  part's identity on the part
- `packed:` holds the list of entries of a packed archive, as read by
  `ossuary-extract-packed`, recorded on the packed archive. The
  namespace is named for the kind of file, not for a format: a query
  for the archive that contains a file does not depend on whether it
  was a zip
- `mailbox:` describes the mailbox as observed by `ossuary-mailvault`:
  where a message was when it was fetched, which tags the mailbox had on
  it there, and the id the mailbox gives it

There is no vocabulary yet for subjects that are not blobs; it will be
added when it is first needed.

## Attributes

### prov:host

- meaning: the name the ingesting machine reports for itself; an FQDN
  where there is one. Written for every file a run reads, also when the
  value is already in the set: the claim in the same run is what says
  on which machine a `file:path` was seen
- value: string
- written by: ingest

### prov:examined

- meaning: the receipt that an extractor has examined this blob,
  whatever the result. Written once per blob and contract generation,
  on the examined blob. It distinguishes "examined, nothing found" from
  "never examined", and it also records the examination when the
  extractor's only output was derived files, whose claims are on other
  subjects
- value: string, the source of the extractor that examined the blob,
  `"extractor:image-exif/1"`: the same string as the claim's source.
  The source is repeated as the value because the standing set holds
  subject, attribute and value but not the source. With the source in
  the value, the receipts of different extractors are separate
  elements, and a retraction can remove exactly one of them
- written by: `ossuary extract`

### prov:note

- meaning: a note an extractor left about this content, for what its
  findings cannot express: why its output was discarded, with the
  figures, or that the document could not be read. Written only when
  there is something to report; an examination that found nothing
  writes no note. Notes accumulate, and the extractor that wrote a note
  is the claim's source: `prov:note` with the source
  `extractor:pdf-text/…` says why this PDF gave no text or no document
  information, so no narrower attribute is needed
- value: string, one sentence written by the extractor
- written by: extractors, as an ordinary finding. Currently
  ossuary-extract-pdf; also ossuary-extract-packed and the
  `attachments` contract of ossuary-extract-pdf, about entries they
  could not extract or a document they could not read

### file:path

- meaning: a path at which the content was seen, written the way its
  container writes paths, with the container recorded alongside. On a
  filesystem: the real path of the file when it was ingested, absolute,
  with symlinks and `..` resolved, and including the file name. Each
  sighting is one value; the machine is recorded as `prov:host` in the
  same run. Inside
  other content: the path an entry had in its archive, or the name an
  attachment had in its document, written as a leading `@` followed by
  the entry's path verbatim (`@invoices/2026-03.pdf`, `@factur-x.xml`;
  an entry whose path itself begins with `@` becomes `@@…`); the
  container is recorded as `prov:origin`.
  Paths accumulate. One search term finds a file wherever it was:
  `file:path=*/2026-03.pdf` matches it on a disk or inside an archive,
  whatever the archive format. How an inner path is used is up to the
  reader: `export` writes the entry under the path it had in its
  archive, and the mount leaves it out of its tree.
  A standing filesystem path is what makes a file present: by default,
  `find` returns only files that have one, and files extracted from
  such a file (`prov:origin`). An `@`-led path alone does not make a
  file present: an entry is present as long as its archive is. `--all`
  searches the record instead: every claim ever written about every
  stored file, retracted paths included
- value: string, a path
- written by: ingest; ossuary-extract-packed, on an unpacked entry;
  ossuary-extract-pdf and ossuary-extract-mail, on an attachment
- retracted by: ingest, when a later run over the same directory on the
  same host finds no file at that path, because the file is no longer
  there. The run retracts the claims that runs on this host wrote: a
  path that another host recorded as well stays in the set until that
  host no longer finds the file either, and a path that only another
  host recorded is not retracted. The run retracts nothing in what it
  did not cover: a directory
  that could not be opened, an excluded path, a root given as a single
  file, and a directory in which the run finds no file at all or which
  no longer exists, unless the run is told with `--emptied` that it was
  emptied on purpose. A run with `--collect` retracts nothing. With
  `--as-of` set to a time before the run, the file is still shown at
  its old path

### file:name

- meaning: a name the content had: at its path in a filesystem (the
  last component of `file:path`, recorded together with it so that a
  name can be searched without parsing paths) or inside another format
  (an attachment's own file name). Names accumulate like paths: bytes
  found again under another name have both names
- value: string, a bare file name
- written by: ingest; ossuary-extract-mail, ossuary-extract-packed and
  ossuary-extract-pdf, for a derived file that has a name in the mail,
  the zip or the document. A derived file without such a name, such as
  extracted text, has none: the name under which an extractor
  announces a file is only a handle and is never recorded

### file:size

- meaning: the content's size in bytes, a property of the bytes,
  recorded when the bytes are first stored in a store. Bytes stored in
  `derived/` first and in `content/` later get the claim twice, and the
  set has one value
- value: number
- written by: ingest; `ossuary mailvault`; `ossuary maintain describe`,
  with the source `maintain`, for a file that an interrupted run stored
  and did not record

### file:mime

- meaning: the type of the bytes. Ingest detects it from the content
  with the crate `file-format`: `text/plain` for text,
  `application/x-empty` for an empty file, `application/octet-stream`
  when the format is not recognized. The type of a derived file is
  announced by the extractor that wrote the bytes; when the bytes are
  new to the archive, the detected type is recorded beside it if it
  differs and is not `application/octet-stream`. A mail may declare a
  PDF as `application/octet-stream`; the detected `application/pdf`
  then offers it to the PDF extractor. An extractor that recognizes a
  format from its content records the more specific type: a mail
  detected as `text/plain` gets `message/rfc822`, a mailbox
  `application/mbox`, and a zip that is an epub or an Office document
  gets its declared type. All these values are in the set
- value: string, a MIME type
- written by: ingest, when the blob is first stored; `ossuary extract`,
  with the type the deriving extractor announced and, for bytes new to
  the archive, the detected type; ossuary-extract-mail
  and ossuary-extract-packed, for formats they recognized;
  `ossuary mailvault`, which records `message/rfc822` on every sighting
  because it knows the file is a message. That knowledge does not come
  from the bytes, and detection from the bytes may have got exactly
  this wrong; `ossuary maintain describe`, with the source `maintain`,
  which detects the type as ingest does for a file that has none

### file:modified

- meaning: the mtime observed at a sighting, recorded verbatim: RFC 3339
  UTC with exactly the fractional digits the filesystem reported,
  trailing zeros removed, and no fraction for a whole second. Values
  accumulate: after a touch, after a restore from backup, or at another
  path, each sighting records its own mtime
- value: string
- written by: ingest

### prov:origin

- meaning: the content this content was derived from. Recorded on the
  derived blob, with the origin as its value. The claim's source is the
  extractor that made the derivation
- value: string, a full subject
- written by: `ossuary extract`, when it stores a derived file

### user:tag

- meaning: a label the user put on the content. It is the user's own
  word and cannot be derived from the bytes, so no extractor will ever
  write it
- value: string
- written by: user, through `ingest --tag` (at ingest, on every file
  the run records) and `annotate --tag` (later, on the named files).
  The claim's source is `user` in both cases, because the user makes
  the assertion and the command only records it

### user:comment

- meaning: a comment the user attached to the content, in their own
  words. Comments accumulate: a second comment is added next to the
  first, and the claim history shows who wrote which one and when
- value: string
- written by: user, through `annotate --comment`

### exif:…

- meaning: one EXIF field, verbatim: the tag name in kebab case
  (`exif:date-time-original`, `exif:f-number`), and the value as the
  format stores it: `"2019:07:14 11:02:41"`, `"28/10"`. Values are never
  normalized here; which field is "the creation date" is a query-time
  mapping. The same contract records the position the GPS fields give,
  in decimal degrees, as [`geo:position`](#geoposition)
- value: text as strings, numbers as numbers, rationals as
  `numerator/denominator`; a single value on its own, several as a list
- written by: ossuary-extract-image, under its `exif` contract

### xmp:…

- meaning: one property of the XMP packet, verbatim. The name is the
  schema's prefix and the property's name, each in kebab case, joined
  with a dash: `dc:subject` becomes `xmp:dc-subject`,
  `xmpMM:DocumentID` becomes `xmp:xmp-mm-document-id`, `photoshop:City`
  becomes `xmp:photoshop-city`. The prefix is the one the XMP
  specification assigns to the namespace, whatever prefix the file
  declared; for a namespace the extractor does not know, the file's
  prefix is used. Nested XMP is flattened: each item of an unordered
  list (`rdf:Bag`) is a value of its own, so `xmp:dc-subject` has one
  value per keyword; the items of an ordered list (`rdf:Seq`) are one
  value, a list in their order, as the authors in `xmp:dc-creator`; of
  language alternatives (`rdf:Alt`), the default (`x-default`) is
  recorded, or the first one if none is marked; a field of a structure
  is appended to the name with a dash, so `Iptc4xmpExt:City` in
  `Iptc4xmpExt:LocationCreated` is recorded as
  `xmp:iptc4xmp-ext-location-created-iptc4xmp-ext-city`. In a list of
  structures, the fields are recorded like items of the list: in an
  unordered list, each field's value is a value of its own; in an
  ordered list, the values of each field are collected in one list, in
  order
- value: string, the packet's text unchanged (`"5"` and
  `"2019-07-14T11:02:41+02:00"` as written). Values that are not items
  of an unordered list are recorded together: a single value on its
  own, several as a list. An item given twice in an unordered list is
  recorded once
- written by: ossuary-extract-image, under its `xmp` contract

### iptc:…

- meaning: one dataset of the IPTC-IIM application record, verbatim,
  with the dataset's name in kebab case: `iptc:keywords`,
  `iptc:by-line`, `iptc:caption-abstract`, `iptc:copyright-notice`,
  `iptc:date-created`. A dataset that occurs several times in the
  record, as keywords do, is recorded as one value per occurrence, so
  `iptc:keywords` has one value per keyword; the same text given twice
  is one value. Datasets the extractor has no name for, and binary
  datasets, are left out
- value: string, the record's text: a date stays `"20190714"`. Decoded
  as UTF-8 where the record declares UTF-8 or the bytes are valid
  UTF-8, as Latin-1 otherwise
- written by: ossuary-extract-image, under its `iptc` contract

### raster:width

- meaning: the width of the pixel grid, as stated in the file's header.
  This is not the width EXIF gives: `exif:pixel-x-dimension` is written
  by the camera and may be out of date after a resize, while this value
  is taken from the file itself
- value: integer, pixels
- written by: ossuary-extract-image, under its `raster` contract

### raster:height

- meaning: the height of the pixel grid, as stated in the file's header
- value: integer, pixels
- written by: ossuary-extract-image, under its `raster` contract

### raster:depth

- meaning: bits per channel, as stored: 4 for a four-bit palette PNG,
  16 for a sixteen-bit TIFF, 8 for a JPEG, 10 for a ten-bit HEIC
- value: integer, bits
- written by: ossuary-extract-image, under its `raster` contract

### raster:alpha

- meaning: whether the file has transparency: an alpha channel, a PNG
  tRNS chunk that makes palette entries or a colour transparent, or a
  HEIF auxiliary alpha plane attached to the image
- value: boolean
- written by: ossuary-extract-image, under its `raster` contract

### raster:color

- meaning: the colour model in which the pixels are stored. A JPEG's
  YCbCr is recorded as `rgb`, since that is what it encodes; a palette
  image is `indexed`, whatever its entries contain. Not recorded when
  the format names no model, as with a multiband TIFF
- value: string, one of `gray`, `rgb`, `cmyk`, `indexed`
- written by: ossuary-extract-image, under its `raster` contract

### geo:position

- meaning: where the content was made, as a point on the earth.
  Latitude and longitude are in decimal degrees on WGS 84, negative to
  the south and west; the altitude is in metres, negative below the
  reference. From EXIF, latitude and longitude are computed from
  `exif:gps-latitude` and `exif:gps-longitude` (degrees, minutes and
  seconds) and the hemisphere in `exif:gps-latitude-ref` and
  `exif:gps-longitude-ref`, the altitude from `exif:gps-altitude` and
  the sign in `exif:gps-altitude-ref`, above the reference when that
  field is missing, as EXIF specifies. EXIF does not reliably state
  whether an altitude is measured from sea level or from the WGS 84
  ellipsoid; the two differ by up to about 100 m. No position is
  recorded when one of the fields for latitude and longitude is missing
  or cannot be read, when `exif:gps-status` is `V` (the measurement is
  void), or when `exif:gps-map-datum` names a datum other than WGS 84.
  A position whose altitude cannot be read is recorded without it. The
  extractor reports each of these cases
- value: object with the numbers `latitude`, `longitude` and, when
  known, `altitude`: `{"altitude": 519.5, "latitude": 48.137153,
  "longitude": 11.576122}`. A member is searched as a part of the value:
  `geo:position.latitude=48.1..48.2`
- written by: ossuary-extract-image, under its `exif` contract, beside
  the fields it is computed from. The claim's source thus names the
  format a position was read from

### pdf:…

- meaning: one entry of a PDF's document information dictionary,
  verbatim: the key in kebab case (`pdf:title`, `pdf:creation-date`),
  and the value as written in the document; a date stays
  `"D:20190714110241+02'00'"`. The extracted text is not an attribute;
  it is a derived file of type `text/plain`, linked to the document by
  `prov:origin`. On an attachment, the same attributes record what its
  document states about it: `pdf:desc` and `pdf:af-relationship` from
  the file specification, and `pdf:creation-date` and `pdf:mod-date`
  from the stream's parameters. The attachment's name and path are
  recorded as `file:name` and `file:path`; its size is recorded by
  `ossuary extract`, not by the extractor
- value: string
- written by: ossuary-extract-pdf, under its `text` contract on the
  document and under its `attachments` contract on an attachment

### mail:…

- meaning: one header of the message itself: `mail:` followed by the
  header's name in lower case. The headers recorded are from, sender,
  reply-to, to, cc, bcc, subject, date, message-id, in-reply-to and
  references, each occurrence of a header on its own. Folded values are
  unfolded and RFC 2047 encoded words are decoded. Each value is then
  written in a form that can be searched:
  - `mail:date`: the time in RFC 3339, in UTC
    (`"2026-09-04T10:34:56Z"` for `Fri, 4 Sep 2026 12:34:56 +0200`), so
    that comparing two values as text compares them in time. A date
    without a zone, or with a zone that cannot be read, is written as
    local time without a zone (`"2026-09-04T12:34:56"`): a zone name
    that is unknown or stands for more than one zone (`IST`), or an
    offset that is not one (`+0-200`, `-800`). A missing second is
    written as `00`. Besides the form of RFC 5322, the form that
    asctime and date(1) write is read (`Fri Apr 27 19:41:26 CEST 2007`)
  - `mail:from`, `sender`, `reply-to`, `to`, `cc`, `bcc`: one claim per
    address, `"Erika Muster <erika@example.org>"`, or
    `"<erika@example.org>"` for an address without a name. The address
    is in lower case, the name is decoded and without the quotes of the
    header. The members of a group are recorded without the group's
    name. `mail:to=*<erika@example.org>` finds the address with and
    without a name. A local name in angle brackets, as a local mail
    system writes it, is recorded like an address (`"<root>"`), although
    RFC 5322 knows no address without a domain
  - `mail:message-id`, `in-reply-to`, `references`: one claim per
    message id, without the angle brackets, which are not part of the
    id (RFC 5322, 3.6.4), and in its original case
    (`"74a2f19c@mail.example.org"`). A `mail:in-reply-to` or
    `mail:references` equal to the `mail:message-id` of another message
    refers to that message
  - `mail:subject`: as written

  A value that cannot be read in this form (a date that is no date, an
  entry of `To:` without an address) is not recorded, and the extractor
  reports it. Transport headers (received, return-path, the x- headers)
  describe the delivery, not the message, and are not recorded. The
  text of the message is not an attribute; it is a derived file of type
  `text/plain`, linked to the mail by `prov:origin`. Named attachments
  and nested messages are derived files as well. Such a part has
  `mail:content-id`, the part's identifier without angle brackets
  (`"part2@example.com"`), as an HTML part refers to it with
  `cid:part2@example.com`
- value: string
- written by: ossuary-extract-mail

### packed:path

- meaning: one entry of a packed archive. The list of entries is
  recorded on the packed archive itself, whether or not anything was
  unpacked, so the record can be searched for the archive that contains
  a file of a given name. The value is written like an inner path in
  `file:path`: a leading `@` followed by the entry's path verbatim. An
  unpacked entry has the same value as its own `file:path`, with
  `prov:origin` naming the packed archive. Since both use the same
  form, an entry that was not unpacked is one whose `packed:path` is
  not the `file:path` of any file derived from the packed archive.
  Directories are not recorded
- value: string, an `@`-led path inside the archive
- written by: ossuary-extract-packed, under its `list` contract

### mailbox:place

- meaning: where a message was seen: the account it was fetched from
  and the folder in that account, as one value. The value is the
  account's name as given in `mailvault.toml`, a colon, and the folder
  as the server names it (`"example.org:INBOX"`,
  `"example.org:[Gmail]/All Mail"`). For an account that reads every
  mailbox of a Microsoft 365 tenant, the account part is each
  mailbox's primary address in lower case
  (`"john.doe@example.com:Inbox"`). Account and folder are one value
  so that for a message in two folders of two accounts it stays known
  which folder was in which account. Like `file:path`, the value
  records a sighting and is true for the time of that sighting: if an
  account is renamed later, new sightings record the new name. Places
  accumulate. The claim's time is the time of the sighting: for a
  fetch the time of the fetch, for an import from an archive of the
  Python tool mailvault the time that archive's log gives for it. For a
  message added from a directory of files (`ossuary mailvault add`), the
  account is the name given on the command line, the folder is the
  directory the file was in, and the time is that of the run or the one
  given with `--seen`. Such
  an import records a folder in the account's `folders` list under the
  name written there, which is the name a fetch of that folder records.
  An import records a folder that shows a label (see `mailbox:tag`) as
  a place only for a message that has no other place, so that the
  message stays present. A fetch never records a Proton Mail label
  folder as a place.
  An imported place may also name only the account (`"example.org"`,
  folder unknown) or only a folder (`":old mail"`, no account). The number the
  server gives a message is not recorded here or anywhere else in the
  record: it is temporary, and the fetcher keeps it in its own memory
  in `cache/`. An id that lasts is recorded as `mailbox:id`. A standing `mailbox:place` makes a message present in
  the same way as a standing `file:path` makes a file present
- value: string
- written by: `ossuary mailvault`

### mailbox:tag

- meaning: a tag the mailbox had on a message, in addition to its
  place: an Outlook category, or a Gmail or Proton Mail label, under
  the name the mailbox shows for it.
  It is not part of the message's bytes, so no extractor can write it;
  it records what the mailbox had on its copy when the message was
  fetched, and it is lost when the mailbox is. Unlike places, tags do
  not accumulate: a fetch records the tags it sees and retracts
  standing tags that are no longer there. The standing set is
  therefore the tags as of the message's last fetch, and `--as-of`
  shows the tags as of the given time. A message fetched from two accounts that tag it
  differently has one set of tags, and a fetch retracts a tag it no
  longer sees, whichever account it came from. The category's colour
  belongs to the mailbox's display and is not recorded. A Gmail label
  has the name Gmail gives it, with a slash in place of the backslash
  that begins one of Gmail's own over IMAP: `\Inbox` is `/Inbox`. Gmail
  lists a message's labels without the label of the folder being read,
  which is recorded as the place instead. A fetch therefore never
  retracts the tag of the folder it reads, and retracts nothing when it
  reads one of Gmail's own folders other than INBOX and All Mail, where
  it cannot tell which label the folder stands for. Gmail labels are seen only
  when a message is fetched, which over IMAP is when it is new to the
  folder or the fetch is run with `--full`. An import of an archive of
  the Python tool mailvault records the labels that archive recorded as
  folders, with the time its log gives for them. A Proton Mail label is
  recorded on each message in the label's folder under `Labels/` when the
  fetch finds it there, on the files that carry the message's
  `mailbox:id`. Only a fetch with `--full` retracts it: from a message
  that a configured folder of the account still holds and the label's
  folder no longer does
- value: string
- written by: `ossuary mailvault`, for a mailbox fetched over MS Graph,
  from Gmail or from Proton Mail Bridge, and for the Gmail and Proton
  Mail labels in an imported Python mailvault archive; other mailboxes
  fetched over IMAP get no tags

### mailbox:id

- meaning: the id the mail service gives a message, where that id
  lasts: the same in every folder, and kept when the service renumbers
  its folders. The value names the service, a colon, and the id:
  `"proton:Xb3k…Zw=="` for Proton Mail, whose id Proton Mail Bridge
  writes into the header `X-Pm-Internal-Id` of every message it hands
  over. The id tells which files hold one message in different bytes:
  Proton Mail Bridge builds each message when it is fetched, and after
  it has rebuilt its local data the same message comes as other bytes.
  A message whose id is on record is not fetched again, and its places
  and tags go to the files that carry the id. Several files can carry
  one id
- value: string
- written by: `ossuary mailvault`: the fetch from a Proton Mail account,
  and the import, for every message that carries the header
