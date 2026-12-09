# Changelog

All notable changes to this project will be documented in this file. The format
is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.28.2] - 2026-12-09

### Fixed

- **`ossuary ingest` no longer retracts a path that another machine recorded.** With one archive
  used from several machines, a run that did not find a file retracted its `file:path` also when
  another machine still had the file at the same path, or when only another machine had ever seen
  it there. The other machine did not record the path again while the file was unchanged, and a
  file with no other path was no longer found by `find`. A run now retracts only what runs on its
  own machine recorded. If paths are missing in an archive for this reason, `ossuary ingest --full`
  on the machine that has the files records them again

## [0.28.1] - 2026-12-07

### Changed

- **`ossuary mailvault` and the WebDAV connections of `ossuary sync` offer post-quantum key
  exchange** (X25519MLKEM768) to servers that support it: their TLS connections use aws-lc-rs
  instead of ring

## [0.28.0] - 2026-12-07

### Added

- **`ossuary mailvault`: `user = "*"` on a Microsoft 365 account fetches every mailbox of the
  tenant** that the application can read, each named by its primary address:
  `mailbox:place = "john.doe@example.com:Inbox"`. The application also needs the
  `User.ReadBasic.All` permission. A mailbox that cannot be read, such as a guest's, is skipped and
  counted; one that was fetched before is an error. Account names may now contain `@`

### Changed

- **Building or updating the query index is announced before it starts,** with the number of log
  segments to read and why: `building the index from 334 log segments`, `the index does not match
  the log; building it anew from ...`, `updating the index with 2 new log segments`. On a large
  archive with the cache on a network share, building the index takes hours, and the command
  showed nothing until it was done. `ossuary-mailvault fetch` also counts the segments read so
  far: on a terminal in one line, in a log with a line for every tenth segment. The lines
  `index rebuilt: N log segment(s)` and `index updated: N new log segment(s)` after the work are
  gone

## [0.27.3] - 2026-11-21

### Changed

- **The query index has a new layout: delete `cache/index.sqlite`** before the first command, in
  the archive or in the directory given with `--cache`. The next command builds it anew. The file
  is about a tenth smaller than before
- **`ossuary find`: a field term matches every claim that recorded a value.**
  `find run=RUN file:name=a.txt` finds the file when RUN recorded that name and the claim is not
  retracted. Before, it found the file only while no later run had recorded the same name again.
  The same holds for `source=` and `time=`, and a bare field name such as `run` shows the field of
  every such claim

### Fixed

- **`ossuary find` with a term on a claim field (`run=`, `source=`, `time=`, `subject=`,
  `attribute=`, `value=`) took minutes on a large archive with its cache on a network share,** even
  when only a few files matched. It read every recorded value of the archive and the claim behind
  each one. On an archive of 287 000 files, `find run=ID` with 94 matches took 214 s. A term on
  `run`, `source`, `time`, `subject` or `attribute` now reads only what it matches, alone or
  together with other terms, also with `--all`. A `value=` term without an attribute still reads
  every recorded value once
- **`ossuary find` that shows a claim field,** as in `find file:name=a.txt run`, read every
  recorded value of the archive once for each matching file. It now reads the claims of that file

## [0.27.2] - 2026-11-18

### Fixed

- **`ossuary find` took minutes on a large archive with its cache on a network share,** even when
  only a few files matched. To return only files that still exist somewhere, it checked every file
  in the archive first; it now checks only the matching files. On an archive of 178 000 files, a
  query with 47 matches took 163 s and now takes 4 s. A query that matches most of the archive is
  as slow as before

## [0.27.1] - 2026-11-18

### Fixed

- **`ossuary maintain describe`** copied every file it described to the system's directory for
  temporary files, which is often held in memory; a large file could use up the memory or fail.
  The copy is now made in the cache directory of the archive, and only for a file whose type is
  missing
- **`ossuary-fix`** wrote the claims of the open segment anew, in its own JSON spelling, whenever
  it rewrote segments. A claim that another program had written in another spelling got a new id
  that way, and a retraction of it no longer applied. The claims are now kept byte for byte, as
  those in sealed segments already were
- **`ossuary-fix rehash` wrote retractions that no longer applied.** A retraction names the claims
  it retracts by their ids, and every claim gets a new id in the new archive, but the retractions
  kept the old ones. In an archive made by `rehash`, everything that had been retracted was valid
  again: a removed tag, and the path of a file that `ossuary ingest` had found gone. Retractions
  are now written with the new ids. An archive made by an earlier `rehash` is not repaired; run
  `rehash` again on the archive it was made from

## [0.27.0] - 2026-11-17

### Added

- **`ossuary audit --since TIME`** checks the hash of the files written since TIME and only the
  presence of the others: the check after a crash of the computer or a power loss, which can
  damage only files stored shortly before. TIME is a time like `2026-01-01T12:00:00Z` or a date.
  With `--json` the first line is `{"mode":"since","since":TIME}`

- **`ossuary maintain set-aside`** moves damaged files aside so that the originals can be stored
  again: each is renamed in place, with `.corrupt` added to its name, and nothing is deleted.
  It then names the command that stores each file again, by where the file came from:
  `ossuary ingest`, `ossuary mailvault fetch --compare` or `ossuary extract --full`. `--since TIME`
  checks only the files written since TIME. `ossuary audit` names this command when it finds a
  damaged file

### Changed

- **`ossuary mailvault fetch --compare` also fetches a message whose file is no longer in the
  archive**, although the message is on record: after `ossuary maintain set-aside` moved a
  damaged file aside, for example. Before, a message counted as archived by its Message-ID, or
  by its Proton id, alone
- **Stored files are no longer flushed to the disk, only the claims about them.** A command that
  stores many files caused one or two flushes per file on a network share, on Windows and on some
  local filesystems, which wears flash storage. The claims are written in bundles of about 4 MiB, or
  every 30 seconds, and each bundle is flushed. After a crash of the computer or a power loss, a
  file stored shortly before can be empty or cut short although it is recorded;
  `ossuary audit --since TIME` reports such a file, and `ossuary maintain set-aside` moves it
  aside so that it can be stored again. A command that is stopped loses nothing it stored, and the next run
  records the rest
- **`--flush` replaces `--lazy-flush`**: with it, stored files are flushed as before, in batches
  of 1,000 files, 256 MiB or 30 seconds, and recorded after that. Use it when the originals are
  removed after the run. `ossuary mailvault` has the option too, written after its name:
  `ossuary mailvault --flush fetch`
- **The open segment is sealed once a command has written 16 MiB of claims to it**, up from
  1 MiB. A run that records many files sealed after almost every batch before

## [0.26.0] - 2026-11-17

### Added

- **`--lazy-flush`** flushes written files to the disk less often: a batch is 10,000 files or
  1 GiB instead of 1,000 files, 256 MiB or 30 seconds. For a command that writes very many files,
  such as `ossuary extract` over a whole archive. `ossuary mailvault` has the option too, written
  after its name: `ossuary mailvault --lazy-flush fetch`

- **`ossuary maintain tidy`** removes the temporary files that a command leaves in the `tmp/`
  directories of the archive when it is stopped before it has recorded its last batch. It removes
  files older than 24 hours, and younger ones too with `--all`, for when no other command is
  writing to the archive; `--dry-run` shows how many it would remove

### Changed

- **Files are flushed to the disk in batches of 1,000 files, 256 MiB or 30 seconds**, whichever
  comes first; a batch was 100 files before. Fewer flushes of the disk for a large run, and a
  slow run, such as a fetch from a mail server, still saves its progress every 30 seconds. When
  a command is stopped or the computer crashes, the last batch is not recorded, and the next run
  does it again
- **On Linux a batch is flushed with one flush of the whole filesystem** when the archive lies on
  ext4, XFS, Btrfs, F2FS or ZFS, no longer file by file. `ossuary ingest` of 3,000 small files on
  Btrfs took 26 s with 0.24.1 and takes half a second now. This also flushes what other programs
  wrote to that filesystem at the moment. An archive on a network share keeps the flush per file
- **`ossuary mailvault fetch` saves its resume point with every batch** instead of every 100
  messages

### Removed

- **`--flush-at-end`**: after a crash of the computer it could leave damaged files that a
  repeated run did not replace. Use `--lazy-flush`, which flushes nearly as rarely and leaves the
  archive intact

### Fixed

- **A batch of files that could not be flushed was recorded anyway**: when the disk was full or a
  network share went away while `ossuary ingest`, `ossuary extract` or `ossuary mailvault fetch`,
  `import` or `add` flushed a batch, up to 99 files of that batch were not stored, but the claims
  about them were written afterwards. `ingest` then treated these files as unchanged and did not
  read them again, and `mailvault fetch` and `import` did not fetch or import these messages
  again. Now the command stops with the error, writes no claims for the batch, and the next run
  does the batch again. `ossuary audit` reports files that are missing from an archive written
  with 0.25.0

## [0.25.0] - 2026-11-16

### Added

- **`--flush-at-end`** flushes what a command writes to the disk only when the command ends, for
  a large run that can be repeated, such as `ossuary extract` over a whole archive. A crash of the
  computer before the end can leave damaged files and claims about them; `ossuary audit` finds
  them. Stopping the command any other way loses nothing

### Changed

- **Files are flushed to the disk in batches of 100**, no longer one at a time, by
  `ossuary extract`, `ossuary ingest`, `ossuary mailvault fetch`, `import` and `add`,
  `ossuary sync` into a directory and `ossuary-fix rehash`. The claims about the files are written
  after them, one bundle per batch. On macOS every file and every bundle of claims used to cost two
  flushes of the disk's cache, which made a large extract slow and wore the SSD. A command that is
  interrupted, or a crash of the computer, loses at most the last batch, and the next run does it
  again

- **`ossuary attributes` lists every attribute in the archive** and counts files only for
  `--count` and `--json`. It used to count them on every call, which took a minute on a network
  share. An attribute whose values were all retracted is now listed too, with a count of 0

## [0.24.1] - 2026-11-15

### Changed

- **The text `ossuary-extract-mail` writes for a message begins with its From, To, Cc, Date and
  Subject**, one line each, followed by the text of the body. `grep` over `derived/` then also finds
  a message by its subject or its sender, and a message with an empty body gets a text file as
  well. The names have no colon, so the text file is not taken for a message itself. For texts
  written before, run `ossuary-fix unextract` and `ossuary extract`

## [0.24.0] - 2026-11-15

### Changed

- **File types are detected with the crate `file-format` instead of `infer`.** `infer` recognizes
  some formats by two bytes, so a text starting with "BM" was recorded as a bitmap and a PGP
  signature as a certificate, and Office files were only `application/x-ole-storage`. Text is now
  `text/plain`, Word, Excel and PowerPoint files and PGP signatures get their own types, and an
  empty file is `application/x-empty`. This applies to `ingest`, `ossuary maintain describe` and
  the entries `ossuary-extract-packed` unpacks; the `unpack` contract examines zip files again
- **`ossuary extract` also records the detected type of a derived file**, beside the type the
  extractor announced, when the bytes are new to the archive. A mail that declares a PDF as
  `application/octet-stream` or a photo as `application/pdf` no longer hides the file from the PDF
  or image extractor. For files derived before, run `ossuary-fix unextract` and `ossuary extract`

### Fixed

- **`ossuary extract` and `ossuary export` accept the run id of an `ossuary mailvault` run.** Both
  refused it with "recorded no files", because a fetched message has no file path. `export` writes
  such a message to `ACCOUNT/FOLDER/<hex name>.eml`, once for each folder it is in, also when the
  message is named by its hex name
- **`ossuary-fix` no longer names a wrong time for the seal ids a rewrite breaks.** It printed the
  time of the earliest claim in the renamed segments, which is years too early when claims were
  dated back with `mailvault add --seen`. It now says how many of the last segments are renamed and
  names the first of them

## [0.23.0] - 2026-11-14

### Added

- **`ossuary-extract-mail` writes the text of a message as a plain text file.** The new contract
  `text` (`ossuary extract mail:text`) takes the text from the body of the message, plain text
  before HTML, and stores it as a derived file in UTF-8, linked to the message. `grep` over
  `derived/` then finds a phrase in a mail whose body is encoded as base64 or quoted-printable
- **`ossuary mailvault add` adds the messages in a directory of files**, one message per file: a
  backup of a mail server, a Maildir copied out of an archive file. The place of a message is the
  account name given with `--account` and the directory the file is in. `--seen` records the claims
  with another time than that of the run, such as the day of the backup
- **`ossuary-fix replace` puts an intact file in the place of a damaged one.** Both are in the
  archive: a message fetched without its body, say, and the complete message added from a backup.
  The damaged file is removed with its claims, and the intact one gets its places, paths, tags and
  comments. `--same mail:message-id` replaces only if both have the same Message-ID. The
  [README of ossuary-fix](ossuary-fix/README.md#example-messages-archived-without-their-bodies)
  shows a whole run
- **`ossuary-fix remove` removes files from the archive**: the file from content/, every claim
  about it from the log, and the files extracted from it. Both fixes rewrite sealed segments, so
  seal ids issued before no longer pass `ossuary seal --check`

### Changed

- **`ossuary-extract-mail` has three contracts instead of one**: `headers`, `attachments` and
  `text`, with the sources `extractor:mail-headers/1`, `extractor:mail-attachments/1` and
  `extractor:mail-text/1`. `ossuary extract mail` runs all three; `mail:headers` or
  `mail:attachments` runs one, on the command line and under `[extract] run`. An archive that does
  not need attachments as files of their own can leave that contract out. The receipts under
  `extractor:mail/1` no longer count: the next `ossuary extract` examines every message again. To
  remove the claims recorded under the old source first, run
  `ossuary-fix unextract extractor:mail`
- **`ossuary-extract-mail` is called with the contract name first** when run by hand:
  `ossuary-extract-mail headers < message.eml`, `ossuary-extract-mail attachments DIR`

### Fixed

- **`ossuary-extract-mail` no longer loses the header after a date in the zone `UT`.** In a message
  with LF line breaks, the header on the line after `Date: … UT` was not recorded, mostly the
  Message-ID; when it was the `Content-Type`, the message's text and attachments were not found
- **`ossuary-extract-mail` reads Chinese, Japanese and Korean charsets.** A subject or name in
  Big5, GB2312, GBK, GB18030, Shift_JIS, EUC-JP, ISO-2022-JP or EUC-KR was recorded as unreadable
  characters. The new sources examine every message again, so no extra step is needed

## [0.22.0] - 2026-11-12

### Added

- **`ossuary-fix unextract` removes the claims of extractors**, and from derived/ the files that no
  other claim names. The next `ossuary extract` examines every file again. With one or more
  sources (`extractor:mail`), only the claims of these extractors are removed. Sealed segments are
  rewritten, so seal ids issued before no longer pass `ossuary seal --check`
- **`ossuary find` searches parts of a value.** `attribute.key` is a member of an object,
  `attribute.N` the element at position N of a list: `geo:position.altitude=2000..`,
  `exif:gps-latitude.0=48/1`. A part takes the same patterns as a value. All terms on parts of one
  attribute must match the same value. A part can also be shown
  (`find file:name geo:position.latitude`) and named in `--missing`
- **`ossuary-extract-image` records where a photo was taken as `geo:position`**, computed from the
  GPS fields of EXIF: latitude and longitude in decimal degrees on WGS 84, negative to the south
  and west, and the altitude in metres. `find geo:position.latitude=48.1..48.2
  geo:position.longitude=11.5..11.6` finds the photos taken in that rectangle. No position is
  recorded when the receiver marked the measurement void or the map datum is not WGS 84; such
  cases are reported. To add the positions to an existing archive, run
  `ossuary-fix unextract extractor:image-exif` and then `ossuary extract`

### Changed

- **`ossuary-extract-image` records each keyword as a value of its own.** A repeated IPTC dataset
  (`iptc:keywords`) and the items of an unordered XMP list (`xmp:dc-subject`) were recorded as one
  list, and `find iptc:keywords=alps` found only images with no other keyword. The items of an
  ordered XMP list (`xmp:dc-creator`) stay one list, in their order. To rewrite the values in an
  existing archive, run `ossuary-fix unextract extractor:image-xmp extractor:image-iptc` and then
  `ossuary extract`
- **`ossuary-extract-mail` records header values in a form that can be searched.** `mail:date` is
  the time in UTC (`2026-03-10T13:22:05Z`), so `mail:date=2026-03-01..2026-04-01` finds the
  messages of March. Address headers give one value per address, with the address in lower case
  (`Erika Muster <erika@example.org>`, `<erika@example.org>`). Message ids and content ids are
  recorded without angle brackets, and `in-reply-to` and `references` give one value per id. A
  value that cannot be read this way is not recorded and is reported with its message. To rewrite
  the values in an existing archive, run `ossuary-fix unextract` and then `ossuary extract`
- **`ossuary extract` names the extractor on every line an extractor reports**, in front of the
  file (`extractor:mail/1 on 04c2d2a6… (cron.eml): …`). Before, only the line that started the
  pass named it

### Fixed

- **A missing segment, a missing open segment and an unfinished seal without its segment file now
  name `ossuary-fix chain --accept-loss`.** The message named `ossuary-fix chain` alone, which
  refuses without the flag. For a missing open segment, copying it back from a copy of the archive
  comes first
- **`ossuary audit` said a damaged segment "does not read"**, and suggested copying back also a
  segment that is unreadable or does not parse, which a copy does not repair. A damaged segment is
  now named as damaged; the others are listed with their error
- **The hint for files in derived/ without claims said to add them again**, which stores a second
  copy in content/. It now names `ossuary extract`
- **The help of `ossuary maintain describe` spoke only of files that have neither size nor type.**
  It also records the one that is missing
- **`ossuary find --missing` with an invalid namespace named an attribute that was not typed**
  (`"Bad!:a"` for `Bad!:`). It now names the term as given
- **`ossuary mailvault` named `cache/mailvault.sqlite` in its messages also when `--cache DIR` or
  `OSSUARY_CACHE` put the file elsewhere**, including the one that says to delete it. The
  messages now name the file where it is
- **The hint after a `skip` entry that is not a folder of the mailbox now includes `--accounts
  FILE`** when the accounts came from such a file. Without it, the suggested `ossuary mailvault
  folders` read the archive's mailvault.toml
- **`ossuary-fix open` named `ossuary-fix chain` of ossuary 0.17 for a gap also in an archive of
  0.18.** 0.17 does not see the open segment of such an archive, and with `--accept-loss` its
  claims would have been lost. The message now names the version that matches the archive
- **`ossuary-fix chain` and `list` described closing a gap as done** also when they then refused
  without `--accept-loss`, and under `--dry-run`. The lines now say what closing the chain does
- **`ossuary-mount` suggested `ossuary ingest` for an empty view also with `--as-of`** and for an
  archive whose files have no recorded path. It gives the hint only for an archive without files
- **`ossuary sync` to a filebridge location named the temporary upload path on the server** when
  reading a file of the archive failed or the file changed while it was read. It now names the
  file in the archive
- **`ossuary-extract-pdf` said "reading the document failed" also when it could not write an
  attachment.** It now says "attachments not extracted" or "document information not read"

## [0.21.1] - 2026-11-11

### Changed

- **`ossuary mailvault init` creates `mailvault.toml` readable and writable for its owner only**
  (mode 0600), since the file may hold a password and its commands run as the user. A file that
  exists keeps its mode; `chmod 600 mailvault.toml` sets it
- **A `cache/mailvault.sqlite` last written by ossuary 0.11.1 or older is no longer emptied on the
  next run.** `ossuary mailvault` stops on such a file with `no such column: state`. Delete the
  file; the next fetch then fetches every folder in full

### Fixed

- **`ossuary mailvault fetch --full` could lose track of a message it still had to fetch.** A
  message the IMAP server refuses is put on the folder's list of messages still to fetch. `--full`
  emptied that list when it started. When it was then interrupted before it reached the message,
  no later run asked for the message again, and nothing reported it. `--full` now keeps the list
  and fetches those messages first
- **A Gmail message fetched from several folders lost a label it still had.** Gmail lists a
  message's labels without the label of the folder being read, and the fetch retracted every tag
  missing from that list. A message under `Work` and in the inbox ended up with the tags of the
  folder fetched last. A fetch no longer retracts the tag of the folder it reads. From Sent,
  Starred, Drafts, Important, Spam and Trash it retracts nothing, because Gmail does not tell
  which of its own labels such a folder stands for; a fetch of All Mail retracts as before
- **A second `ossuary mailvault` on the same archive stopped with `database is locked`** when
  another was fetching or importing: a run kept `cache/mailvault.sqlite` locked while it downloaded
  or read messages. A run now locks the file only for the moment it writes to it
- **`--dry-run` of `ossuary mailvault fetch` and `import` emptied a cache it could not use.** With
  `--cache DIR`, a cache that does not belong to the archive is emptied before the run. A dry run
  did that too, so a mistyped DIR emptied the cache of another archive, which then fetched every
  folder in full. A dry run now leaves such a file as it is, and no longer creates the file when
  there is none
- **`port_cmd` and `tls_cmd` in `mailvault.toml`** were refused with `invalid type: string ""`,
  while the README and the starter file said any key could be given as a command. The two keys
  take no command; the message now says so and names the key, and the documentation lists them
- **`ossuary mailvault init` and `folders` with `--accounts FILE` needed an archive**, though they
  only write or read FILE, and stopped with "not an ossuary archive" outside one. They now run
  anywhere. Without `--accounts` they work on `mailvault.toml` in the archive, as before
- **A Microsoft 365 folder that could not be listed after its resume point had expired** was
  reported as "the server did not list the folder's messages", without the server's answer. The
  report now includes it, such as the HTTP status and Graph's error code
- **The last line of a fetch that failed in part** said "the next run tries the failed ones again"
  also for messages the same report listed as given up. It now says how many were given up and
  that only `--full` fetches those again

## [0.21.0] - 2026-11-10

### Added

- **`--cache DIR` and `OSSUARY_CACHE`** keep the query index and the other caches in a directory
  outside the archive. An archive that cannot be written to can be read that way, also a copy made
  by `ossuary sync`, which has no `cache/`; so far every command failed there with "Permission
  denied" or "attempt to write a readonly database". It also keeps the caches off a network
  share. `ossuary mount`, `ossuary mailvault` and `ossuary fix` take the option too, and `ossuary`
  passes it on to them. Use one directory per archive. A cache outside the archive is used only
  once the archive has a sealed segment (`ossuary seal` makes one); until then every command
  builds the index again, and `ossuary ingest` and `ossuary mailvault fetch` start from nothing
- **`ossuary maintain describe`** records the size and type of files that have neither. The two
  are recorded when a file is new to the archive. A run that was interrupted after it stored a
  file and before it recorded it left the file without them for good: the next run found the file
  stored and recorded only its path. Such a file was never offered to an extractor, and nothing
  reported it. `--dry-run` lists the files and writes nothing
- **`ossuary audit` lists files recorded without size or type**, with the command above as the way
  to fix them. This is not a finding and does not change the exit code. `--json` prints them as
  `{"observation":"undescribed"}` with the missing attributes in `lacks`

### Changed

- **Appending no longer lists the open segment each time.** Every append listed the directory of
  the open segment to see whether it was due to be sealed, which on a network share is most of
  what an append costs. A program now lists it once, with its first append, and counts its own
  appends from there. With several programs writing at once, each counts for itself, so the open
  segment can grow beyond 1000 appends before one of them seals it

### Fixed

- **A seal that was interrupted could block every later write.** The seal left a file behind whose
  name contained the process id, and the next program with the same process id stopped with
  `File exists`. In a container the process id is the same on every start, so the archive stayed
  blocked until the file was removed by hand. The file now has a random name
- **Sealing copies every claim line unchanged.** It used to write each line again in ossuary's own
  JSON spelling. A line that another program had written differently (other spacing, other order
  of the fields) got a new id that way, and a retraction written before the seal no longer applied
  to it: the retracted value was back after the seal. Lines written by ossuary were not affected
- **Commands that read no longer stop at a seal that was interrupted.** `find`, `ls`, `about` and
  the others ended with "a seal is under way or stopped" until a command that writes had finished
  the seal, which nothing can do in an archive that is read-only. They now wait two seconds for a
  seal that is under way and then read the open segment as it is
- **`ossuary audit` no longer reports a missing segment for a seal that was interrupted.** When the
  seal had stopped before its segment was stored, the audit named that segment as missing and
  pointed to `ossuary-fix chain`, although nothing was lost and the next command that writes
  finishes the seal. The audit also skipped the claims of that open segment; it reads them now
- **`ossuary seal` and `ossuary sync` next to another program that writes.** Every program that
  writes seals the open segment when it is full. When one did so at the moment `ossuary seal` was
  about to, the command said there was nothing to seal and printed no id, and `ossuary sync`
  stopped with "the archive holds no claims yet". Both now take the seal the other program made,
  or seal what was written after it
- **Two `ossuary ingest` runs on one archive at the same time.** The second one stopped after five
  seconds with "database is locked", because the first kept its list of files already read locked
  until it ended
- **An `ossuary ingest` that is interrupted keeps what it has done.** The list of files already read
  was only saved when the run ended, so the next run after an interruption read every file again
  and recorded its path, name, host and modification time a second time. The list is now saved
  every 100 files
- **Two claims of the same second no longer depend on how the index was built.** When the same
  value was recorded twice within one second, or two files at one path, the claim the index had
  read last decided: which run or source `ossuary find` names for the value, and which file
  `ossuary mount` shows at the path. An index rebuilt after deleting `cache/` could answer
  differently from the one before. The claim with the larger id now decides in both
- **A copy of `cache/` in another copy of the archive.** When `cache/index.sqlite` was copied into
  a copy of the archive that was some appends behind, or into another archive while neither had a
  sealed segment yet, commands showed claims that archive did not hold. The index is now rebuilt
  in both cases
- **Two directories under `open/`.** The message for two open segments named `ossuary-fix chain`
  as the way out, and that command stopped with the same message. It now says what to do: move
  the directory that does not belong out of `open/`. An open segment next to the directory of an
  interrupted seal is refused the same way; a command that had to seal there never returned
- **A retraction only retracts claims of its own file and attribute.** A retraction names claims by
  id and also carries a file and an attribute of its own. When the two disagreed, the id decided:
  a retraction recorded for one file could retract a claim of another, and `ossuary about` did
  not show it at the file that lost the claim. Such a retraction now retracts nothing.
  `docs/format.md` says so. ossuary never wrote one
- **A seal is safer against a power failure.** The file with the sealed segment is now flushed with
  its directory entry before the seal is decided. Without that, a power failure at that moment
  could leave a seal that no command finishes, to be repaired with `ossuary-fix chain`

## [0.20.3] - 2026-11-10

### Added

- **`ossuary audit --fast`** checks the archive without reading the files in `content/` and
  `derived/`, which shows a missing file but not a damaged one. The claims and the chain of sealed
  segments are checked in full. The report and the last line say that the files were not checked
  against their hashes

### Changed

- **`ossuary audit --json`** prints `{"mode":"fast"}` or `{"mode":"full"}` as its first line, also
  for a sound archive, which used to print nothing. Scripts that test for empty output should test
  the exit code instead

## [0.20.2] - 2026-11-09

### Fixed

- **`ossuary mailvault fetch` reads Proton Mail label folders faster.** With the archive on an SMB
  share, each message a label folder tagged took about a second; the tags of a folder are now
  written together, and the folder takes that second once
- **Commands that read the index wait less with the archive on an SMB share.** Bringing the index
  in `cache/` up to date took up to about 3 seconds there, also when nothing new had to be read,
  and `ossuary mailvault fetch` does it before every Proton Mail folder. It now takes about a
  tenth of a second

## [0.20.1] - 2026-11-09

### Added

- **`ossuary get --path`** prints the path of the stored file in the archive instead of its
  content, for programs that read the file there without a copy. The file is read-only, and in an
  archive with `compress = true` it may be compressed with zstd

## [0.20.0] - 2026-11-08

### Added

- **`skip` in `mailvault.toml`** names folders that a fetch leaves out of an account without a
  `folders` list, such as `skip = ["Junk"]` for the spam folder. A name the mailbox does not have
  is an error, and that account is not fetched. The file `ossuary mailvault init` writes has an
  iCloud Mail example with it

### Fixed

- **Every command shows the archive as an absolute path** with symbolic links resolved, also when
  it runs inside the archive or is given a relative path. `ossuary extract` and the other commands
  of `ossuary` itself showed `archive .`, while `ossuary mailvault` showed the full path

## [0.19.0] - 2026-11-06

### Breaking changes

- **Run `ossuary-fix open` once on every archive, also one that 0.18 wrote.** The open segment's
  directory now lies under `open/` in the archive root, named after the segment sealed last
  (`open/<segment>`, `open/first` before the first seal), so the root holds nothing but the stores,
  `open/`, `cache/` and the two files. Every command refuses an archive in the form of 0.18 or
  earlier and names the fix; the fix moves the open segment, seals it, and does for an archive of
  0.17 or earlier what it did in 0.18. Make a copy of the archive first

### Changed

- **The open segment is sealed by size as well as by count**: an append that has itself written a
  mebibyte since the last seal seals first, so one large append after another no longer grows the
  open segment to a thousand of them
- **`ossuary-fix open` seals the moved open segment** instead of leaving it as one large bundle
- **`ossuary-sync` keeps the copy's open segment under `open/`** as well; a copy made by 0.18 or
  earlier is brought into the current form by the next sync

## [0.18.0] - 2026-11-06

### Breaking changes

- **Run `ossuary-fix open` once on every archive.** The open segment is no longer the file
  `head.jsonl` but a directory, `open-…`, with one file per append, and a retraction no longer
  carries the value it retracts but names the claims it retracts by id. Every command refuses an
  archive that still has `head.jsonl` and names the fix. The fix moves the open segment into its
  directory and rewrites every retraction; the segments from the first rewritten retraction on
  get new names, so seal ids given out for them no longer check, and `ossuary seal` gives the new
  id. Make a copy of the archive first. An archive written by 0.14 or earlier needs
  `ossuary-fix list` of ossuary 0.17 before it
- **`ossuary find --all retract=true` no longer matches a retracted value.** A retraction carries
  no value, so `retract=true file:path=*` finds nothing; `retract=true file:path` lists the files
  with a retraction recorded, with their paths, and `about` shows which claims a retraction took
  back
- **Within a segment, claims are ordered by time, then by their line.** A run's cutoff
  (`--as-of RUN`) and the order of `history` follow that order; two runs within one second in
  the same segment are no longer told apart by the order they were written in
- **The query index is rebuilt once.** `cache/index.sqlite` has a new schema; the first command
  after the update rebuilds it, which takes a moment on a large archive

### Changed

- **Several programs can write to one archive at once**, on one machine or on several over a
  network share: each append is one file that is never written again, and sealing is a rename
  that one process wins. A seal that another process started is finished by the next run that
  writes, which says so; a seal is never waited for with a lock. The open segment is sealed at a
  thousand appends instead of a mebibyte
- **`ossuary audit` reports a seal under way** as an observation, not a finding, and reads the
  chain from the open segment's name meanwhile
- **`ossuary-sync` names the copy's open segment the same way**, as a directory. A copy made by
  0.17 is brought into the current form by the next sync; copies on WebDAV need a server that
  removes a collection on `DELETE`, which every WebDAV server does
- immure 0.3.3

### Added

- **`ossuary-fix open`**: brings an archive of 0.17 or earlier into the current form, see above

## [0.17.1] - 2026-11-05

### Changed

- **`ossuary ingest` is slower for files whose content the archive already holds**: the claims of
  each file are now flushed to disk on their own, which takes a few milliseconds per file
- **Queries read only the claims recorded since the last query**, and nothing when nothing was
  recorded, instead of every claim of the open segment each time. A query index in `cache/` that
  does not match the archive is rebuilt, and the command says so. The first command after the
  update rebuilds it once

### Fixed

- **Claims are on disk before a command reports them written.** Before, a power failure or crash
  could lose the claims of the last seconds while the query index in `cache/` still listed them.
  The query index is rebuilt once after the update, which also removes such claims from it
- **Queries on a read-only archive** work while the query index in `cache/` is up to date
- **A query while another command records claims** no longer fails on a claim that is only half
  written

## [0.17.0] - 2026-11-05

### Added

- **`mailbox:id`**: for a message from Proton Mail Bridge, the id Proton gives it (the header
  `X-Pm-Internal-Id`), recorded as `proton:` and the id by `ossuary mailvault fetch` and
  `ossuary mailvault import`

### Changed

- **Proton Mail label folders are only read for their labels.** Nothing is downloaded from a
  folder under `Labels/`, and it is no longer recorded as the place of a message that has none.
  The label goes to the message from `All Mail`, found by its Proton id. A message that is not in
  the archive yet is tagged by the next run
- **`ossuary mailvault fetch --full` retracts a removed Proton Mail label**, as it does for Gmail:
  from a message that a configured folder still holds and the label's folder no longer does
- **`ossuary mailvault fetch --compare` on a Proton Mail account** lists each folder like `--full`
  and compares by Proton id instead of by Message-ID, so `ossuary extract mail` is not needed first
- **Archives with Proton Mail messages from 0.16.2 or earlier** have no `mailbox:id` on them, so a
  fetch does not find them and downloads them again. Build such an archive anew: import the
  archive of the Python tool mailvault again, or fetch the account into a new archive

### Fixed

- **A Proton Mail message is no longer stored twice.** Proton Mail Bridge hands a message over as
  other bytes after it has rebuilt its local data. Whenever such a message was downloaded again,
  by `--full`, by `--compare`, from a label folder, or because the Bridge renumbered its folders,
  the archive stored it a second time. A fetch from Proton Mail now downloads only the messages
  whose Proton id is not in the archive

## [0.16.2] - 2026-11-04

### Fixed

- **A seal that stopped halfway no longer loses the open segment.** macOS on an SMB mount replaces
  `head.jsonl` in two steps, removing the old file first. A run that stopped in between left only
  `head.jsonl.tmp`, and `ossuary audit` reported the claims since the last seal as lost while every
  run that writes refused. Nothing was lost, and now `ossuary audit` says so and stays sound; the
  next run that writes moves `head.jsonl.tmp` into place and says that it did
- **A power failure right after a seal no longer leaves an empty open segment.** The new
  `head.jsonl` is now written to the disk before it replaces the old one. Before, on some
  filesystems, a power failure in that moment could leave an empty `head.jsonl`, which counts as a
  lost open segment
- **A `head.jsonl.tmp` left over from a failed seal is cleared** by the next run that writes, so
  that it cannot later be mistaken for the open segment. Where it can be neither removed nor
  emptied, the run stops and asks for it to be removed by hand

## [0.16.1] - 2026-11-04

### Changed

- **`ossuary extract` stops at a file it cannot record.** When a derived file or the log cannot be
  written, or the extractor cannot be started, the run ends with an error that names the file. It
  no longer goes on to the next file and lists the failure at the end of the pass. The files
  examined before it stay recorded, and the next run starts again with that file
- **`ossuary extract` reports a file that could not be examined at once**, as soon as the extractor
  has refused it, instead of in a list at the end of the pass. The pass ends with the number of
  such files

### Fixed

- **macOS, SMB mounts**: storing a file in an archive on an SMB mount no longer fails with
  `flushing to device: Operation not supported (os error 45)`
- **A failed examination leaves no claims behind.** When a derived file could not be stored, the
  findings about the examined file were already in the log, without a receipt. Now the derived
  files are stored first and all claims of the examination are written at once
- **The log no longer takes claims it reports as failed.** When the open segment was full and could
  not be sealed into `claims/`, every later claim was still written but reported as an error. An
  `ossuary extract` run then gave every file one claim and no receipt. Now the segment is sealed
  before the next claim is written, and a failed seal writes nothing

## [0.16.0] - 2026-11-03

### Added

- **`ossuary mailvault fetch` records Gmail labels as `mailbox:tag`**, by the name Gmail shows,
  such as `Work`; Gmail's own labels with a slash in place of the backslash, `/Important` for
  `\Important`. The label of the folder being read is not recorded as a tag, since that folder is
  the place. The labels are read when a message is fetched: a label changed on a message fetched
  earlier is seen when the message is fetched again, such as with `--full`, and the tags it no
  longer has are then retracted
- **`ossuary mailvault fetch` records Proton Mail labels as `mailbox:tag`.** After the configured
  folders, a fetch from Proton Mail Bridge reads each folder under `Labels/` that is not configured
  and tags its messages with the label; a message without a place yet gets the label folder as its
  place. The first run downloads the labelled messages once more, later runs only what was added
  to a label. A removed label is not seen

### Changed

- **`ossuary mailvault import` records Gmail and Proton Mail labels as `mailbox:tag`.** The Python
  tool mailvault recorded each label as a folder. The import now reads `mailvault.toml` (or the
  file named with `--accounts`) and needs an account of the same name for each mailbox it imports.
  A folder not in the account's `folders` list is recorded as `mailbox:tag`, as a fetch records
  the label: for a Gmail account every such folder, for any other IMAP account those under
  `Labels/`. A message found under labels only keeps the label folders as its places. A folder in
  the list is recorded under the name written there, also when the archive has it in another
  Unicode form or `INBOX` in another case. `--no-auto-labels` records every place as the archive
  names it and reads no accounts; use it for mailboxes that are no longer fetched
- **An archive imported with an earlier version keeps the Gmail labels as `mailbox:place`.**
  Importing again does not remove them, since places are never retracted. To have the labels only
  as tags, import the Python tool mailvault's archive into a new archive

### Fixed

- **`ossuary mailvault fetch` no longer fails on an empty folder of Proton Mail Bridge**, which
  refused the search for new messages there

## [0.15.0] - 2026-10-30

### Breaking changes

- **Bring an archive of 0.14 or earlier into the new form with `ossuary-fix`.** Make a copy of the
  archive, then run `ossuary-fix --archive DIR --dry-run list` to see what it does, and
  `ossuary-fix --archive DIR list` to do it. If a sealed segment or the open segment is missing
  and no mend recorded the loss, `list` stops; copy the file back from a copy of the archive, or
  pass `--accept-loss`. The rewrite renames the segments, so seal ids given out before no longer
  check: seal again afterwards and keep the new id. A copy kept with `ossuary sync` is refused
  afterwards; sync into a new, empty target. Delete `cache/manifests/`
- **A segment header names the segment sealed before it by one name, `"previous":"3c1e…"`, and the
  sealed segments form one chain.** Archives written by 0.14 or earlier name it in a list, and
  every command refuses them with a message until `ossuary-fix list` has rewritten them
- **`ossuary merge` is removed**, `--rehash` included. `ossuary mailvault` writes into the archive
  it is given, so a mail archive kept apart is no longer needed. To move an archive to another
  hash algorithm, use `ossuary-fix rehash`
- **`ossuary maintain mend` is removed.** A sealed segment that is missing is best copied back from
  a copy of the archive. If there is none, `ossuary-fix chain --accept-loss` closes the chain over
  it, and begins a new open segment when `head.jsonl` is missing; the claims they held are lost.
  `ossuary maintain weed` stays

### Added

- **`ossuary-fix list`** rewrites an archive of 0.14 or earlier into one chain, in the order 0.14
  read it: by the time of each segment's first claim. Segments without claims, the mends and the
  segments that joined merged archives, are removed. It takes the place of `ossuary-fix previous`
- **`ossuary-fix chain`** closes a broken chain: the segment after a missing one is made to name
  the one before the gap, and a missing open segment is begun anew. Nothing that is still linked
  changes its place. It goes on only with `--accept-loss`, since the claims of what is missing are
  lost
- **`ossuary-fix rehash --algorithm NAME TARGET`** copies the archive into a new one at TARGET that
  uses another hash algorithm: every file is hashed anew, and every claim is written there with
  the new names, with its time, source and run unchanged. `config.toml` and `mailvault.toml` come
  along. The archive itself is only read

### Fixed

- **A value retracted later could still be found.** After `ossuary merge` or `ossuary mailvault
  import` had added segments with older timestamps, `find`, `ls`, `ossuary mount` and the other
  queries could count a retraction before the claim it retracted. The order of the record is now
  the order of the log, so a claim written later counts later, whatever its timestamp says
- **`ossuary seal --check` names a segment recorded since the seal that is missing or does not
  read**, instead of saying the record was cut back to an earlier point
- **An interrupted `ossuary-fix` rewrite no longer leaves a query index behind that counts claims
  twice**
- **A command whose output goes to a program that stops reading early no longer fails.**
  `ossuary extract mail | head -1` and similar commands stopped with the message "failed printing
  to stdout" and exit code 101. Now the output stops, the command finishes its work and exits with
  the code it would have had otherwise. The same applies to messages on stderr, as in
  `ossuary ingest DIR 2>&1 | head -1`
- **`ossuary about` exits 1 for a name that matches no file**, as `ossuary get` does, and prints the
  message on stderr. Before, it printed the message on stdout and exited 0
- **`ossuary extract` shows the extractor's own reason when the extractor exits before it has read
  the whole file**, instead of "Broken pipe", and no longer leaves the ended extractor process
  behind until the run is over. If the extractor exits 0 in that case, the file counts as failed
  and is examined again in the next run. A file that cannot be read from the archive is reported as
  such, and an extractor that writes a lot before it has read its input no longer makes the run
  hang
- **`ossuary-extract-pdf` reads a PDF with a memory limit.** A small PDF can be built to
  decompress to gigabytes, and reading it could use up the memory. A PDF that needs more than the
  limit, or on which the PDF library fails, now gets its receipt with a `prov:note` that gives the
  reason, and later runs do not examine it again. `ossuary extract pdf --full FILE` examines it
  again. An embedded file that decompresses to more than 1 GiB is skipped as before, but no longer
  takes that much memory first

### Changed

- **`cache/manifests/` is no longer written or read.** Delete it; nothing in it is used
- **Building ossuary needs Rust 1.88 or newer**, as the code already did. With Rust 1.85 to 1.87 the
  build failed with a compiler error instead of a message naming the required version

## [0.14.0] - 2026-10-28

### Added

- **`ossuary sync TARGET` copies the archive to another directory, a filebridge location or a
  WebDAV folder, and keeps the copy up to date.**
  Each run seals the archive, copies the files and sealed segments the copy lacks, and prints the
  seal id the copy now holds; `ossuary seal --check ID` on the copy checks it. A later run
  copies only what was recorded since. The copy is brought up to the new seal only when everything
  arrived: an interrupted run, or a file that is missing or damaged in the archive, leaves it at the
  seal it had. Nothing in the copy is deleted; `cache/`, `config.toml` and `mailvault.toml` are not
  copied. The target is an existing directory, a folder in a filebridge location named as
  `filebridge+http://HOST:PORT/LOCATION/FOLDER`, or the URL of an existing WebDAV folder, empty for
  the first sync. The token for a filebridge location is read from `OSSUARY_SYNC_TOKEN`, the login
  for a WebDAV server from `OSSUARY_SYNC_USERNAME` and `OSSUARY_SYNC_PASSWORD`, and
  `--accept-any-certificate` accepts a self-signed certificate. On Nextcloud, large files are
  uploaded in parts, so a limit on the upload size does not stop them.
  `--dry-run` shows what would be copied

### Changed

- **`ossuary ls` and `ossuary tree` take a path without the leading /.** It starts at the top level,
  so the names `ls` shows can be given as they are: `ls home` lists /home. Before, such a path was
  refused

## [0.13.0] - 2026-10-26

### Added

- **`ossuary seal` prints an id for everything the archive holds.** It checks every sealed segment
  and the chain they form, closes the open segment, and prints the hash of the last sealed segment
  as the id, the only line on stdout (`--json` prints the algorithm and the hash as two members).
  The id covers every claim recorded up to it and every file they refer to. Kept outside the
  archive, it shows later whether the archive still holds all of that, unchanged. Run again with
  nothing recorded in between, `seal` prints the same id. No seal is made while the chain has a
  finding. `--dry-run` shows what the seal would cover
- **`ossuary seal --check ID` checks a seal.** Every sealed segment the id covers must be present
  and match its hash, every file their claims refer to must be present and match its hash, and the
  open segment must still lead to the seal. `--fast` only looks for each file instead of reading
  it, which shows a removed file but not a changed one
- **[Sealing an archive](docs/sealing.md)** explains, for whoever has to show that the archive was
  not changed, what a seal proves and what it does not, where to keep the id, what to do when a
  seal is refused or does not hold, how to have the id timestamped, and how to check a seal without
  ossuary

### Fixed

- **`ossuary maintain mend` no longer calls the chain complete when the archive's first segment is
  missing.** It names the segment, says that no mend can stand in for it and that a backup of the
  archive brings it back, and exits 1. `ossuary audit` says the same next to the missing segment.
  The same goes for the last segment of a line merged in

### Changed

- **`ossuary seal` prints the id of the seal instead of a sentence.** The open segment it closes is
  part of the seal; what it covers is shown on stderr
- **`ossuary-fix` says which seal ids a rewrite breaks.** A fix that rewrites sealed segments
  renames them, and a seal id is a segment's name: the fix names the time from which seal ids no
  longer check, also with `--dry-run`
- **A lost open segment stops every command that records claims.** When `head.jsonl` is missing or
  empty in an archive with sealed segments, `ingest`, `extract`, `annotate`, `retract`, `merge` and
  `ossuary mailvault` stop before they read anything. Before, a new open segment was started, and
  the record split into two chains. `ossuary maintain mend` records the loss and starts a new open
  segment; the lost claims can then be recorded again
- **`ossuary maintain mend` makes the open segment name every mend.** A mend in front of a sealed
  segment was found only through the segment it stands before; the open segment now names it as
  well, so that the latest segment leads to every segment of the archive, the pieces before a
  break included. When the open segment is missing too, the break in front of it is mended first
- **`ossuary audit` reports a mend that the open segment does not name.** An interrupted `ossuary
  maintain mend` can leave one behind; the segments before its break are then not reached from the
  open segment. Running `ossuary maintain mend` again names it
- **`ossuary seal` seals an open segment without claims when it follows several segments.** After
  a merge, or after a mend, one sealed segment then names every segment before it
- **`ossuary merge` changes nothing when the other archive has nothing new.** Merged again, an
  archive whose record already includes the other archive's last segment is left as it is

## [0.12.6] - 2026-10-22

### Fixed

- **`ossuary-extract-mail` reads a file name split into several encoded words without a space.**
  Exchange splits a long name into encoded words at a line fold. Since 0.12.5, the name got a
  space where the fold was

## [0.12.5] - 2026-10-22

### Added

- **`ossuary-extract-mail` decodes uuencoded attachments.** Older mail programs sent attachments
  with `Content-Transfer-Encoding: x-uuencode`, and they were written out still encoded

### Fixed

- **`ossuary-extract-mail` keeps a damaged part of a mail from affecting the others.** A part now
  ends only at a line that starts with the boundary of its own multipart. Before, the boundary in
  the middle of a line cut a part short, and a damaged part, such as an attached message whose own
  parts were never closed, could run on to the end of the mail: the attachments after it were not
  extracted, and the attached message came out with the rest of the mail in it. An attached
  message that consists of a header only is now extracted too. The README of the extractor lists
  the rules for malformed mails. Run `ossuary extract mail --full` to extract mails again
- **`ossuary-extract-mail` decodes damaged base64 and quoted-printable as far as it goes.** Base64
  without padding lost its last bytes, and an incomplete code at the end of quoted-printable was
  dropped. A stray `==` in quoted-printable, or text after the base64, left the whole attachment
  undecoded
- **`ossuary-extract-mail` extracts attachments whose name starts on a continuation line.** Exchange
  folds a long file name after `name=` or `filename=`, and such an attachment was not extracted. A
  boundary folded the same way left its multipart unsplit
- **`ossuary extract mail` examines attached messages of type message/global.** Such a message,
  for example the returned message in a bounce from Gmail, was extracted but never examined, so
  its headers and attachments were missing

## [0.12.4] - 2026-10-22

### Fixed

- **`ossuary-extract-mail` writes text attachments byte for byte.** A text attachment (plain text,
  CSV, HTML, XML) was written in UTF-8 instead of its own charset, and bytes the charset did not
  cover were replaced with U+FFFD, so the extracted file was not the one that was attached. Run
  `ossuary extract mail --full` to extract them again

## [0.12.3] - 2026-10-21

### Added

- **`ossuary mailvault fetch --compare` fetches only the messages the archive is missing.** It
  lists every message of each folder with its Message-ID and downloads those the archive does not
  hold in that folder under the same Message-ID, and those where the Message-ID cannot tell. Use
  it to find messages an earlier fetch missed, or after an import, which leaves no resume points.
  It needs `ossuary extract mail` to have run: a message without a Message-ID on record is
  downloaded again. A message the Message-ID cannot settle, such as a second copy of a message in
  the same folder, is downloaded by the first `--compare` only. `--compare --dry-run` shows how
  many messages each folder is missing

### Fixed

- **`ossuary mailvault import` reads archives created by the Python tool mailvault 0.18 or
  later.** These archives name their messages with SHA-256, and the import reported every
  message in them as damaged and imported none

## [0.12.2] - 2026-10-17

### Changed

- **`ossuary mailvault` is no longer described as a proof of concept.** Its README calls it
  stable, with less use behind it than the Python mailvault

### Fixed

- **`ossuary mailvault fetch` no longer gets stuck on an IMAP message the server will not hand
  over.** When the server refused such a message, the fetch of its folder stopped there, and every
  later run stopped at the same place, so the messages after it were never fetched. When the
  server sent nothing for it, the message was skipped without a word, and every later run fetched
  everything above it again. Such a message now goes on the folder's list of messages still to
  fetch, as on Microsoft 365, and the resume point moves past it. The next run fetches it first;
  after three refused runs it is given up and named, and `--full` fetches it again. The other
  messages of a refused fetch are asked for one at a time and stored

## [0.12.1] - 2026-10-15

### Added

- **The programs are on crates.io**, all except `ossuary-fix`. The README lists the `cargo install`
  command and how to upgrade

### Fixed

- **`ossuary mailvault fetch` prints a retry on a line of its own.** On a terminal, the line
  about waiting before asking Microsoft 365 again was appended to the progress count. The count
  now continues on the line below it

## [0.12.0] - 2026-10-08

### Changed

- **`cache/mailvault.sqlite` has a new layout.** The resume points of IMAP and Microsoft 365
  folders are in one table, as JSON, next to the list of messages still to fetch. A file with
  the old layout is emptied on the next run, which says so and fetches every folder in full.
  The file is compacted at the end of a fetch once its deleted rows take up a megabyte
- **`ossuary mailvault fetch` says when it waits before asking Microsoft 365 again**, with the
  pause and the attempt, where it was silent for up to a minute

### Fixed

- **`ossuary mailvault fetch` no longer fetches a whole Microsoft 365 folder again after one
  message failed.** The resume point was saved only when every listed message had been fetched,
  so one failed download out of many thousands cost a full fetch of the folder on the next run,
  and a large folder could never get past its first fetch. The resume point is now saved as soon
  as the listing is complete, together with the list of messages still to fetch. A run that is
  interrupted, and a message the server did not return, leave messages on that list; the next
  run fetches those first and then only what changed. A message the server refuses in three
  runs is given up and named; `--full` lists it again. When the server refuses ten messages in
  a row, or stops answering, the rest of the folder is left for the next run instead of being
  tried message by message
- **`ossuary mailvault fetch` retries a download whose response broke off.** A response body
  that timed out or was cut short was reported as a failed message without a second attempt.
  It is now retried like a request that got no response

## [0.11.1] - 2026-10-07

### Changed

- **`ossuary mailvault` reads the accounts from a file outside the archive with
  `--accounts FILE`.** A `KEY_cmd` in `mailvault.toml` runs as the user, and the rest of the file
  decides where the password goes, so the file is only as safe as the directory it lies in. When
  the archive root is writable by others, `init --accounts FILE` writes the file elsewhere and
  `folders` and `fetch` read it from there; `import` refuses the option
- **`ossuary mailvault` runs `KEY_cmd` commands without `--allow-exec`.** The flag protected
  nothing: whoever can write `mailvault.toml` can send the password to another host without any
  command running, and everyone with a `password_cmd` passed the flag on every run. It is
  removed; a call that still passes it is refused. Remove it from cron entries and scripts

## [0.11.0] - 2026-10-07

### Breaking changes

- **`previous` in a segment header is a list.** A sealed segment and the open segment name the
  segments sealed before them as `"previous":["3c1e…"]`, with one name in an archive written as
  one line. A segment can then name the last segments of two lines, which `ossuary merge`
  needs. An archive written by 0.10.1 or earlier is not read until
  `ossuary-fix previous` has rewritten its headers; every command stops at the first segment in
  the old form. `audit` and `maintain mend` read a record with several first segments: a line
  merged into the chain is listed as such and is not a break. No schema version moves

### Added

- **`ossuary merge DIR` takes another archive into the current one.** Every file and every sealed
  segment of the other archive is copied, files already present are skipped, both open segments
  are sealed, and the open segment of the current archive is made to follow the last segment of
  both. Nothing sealed is rewritten in either archive, and the other archive can be merged again
  later. `audit` shows the merged segments as a line merged into the chain. The resume points of
  `ossuary mailvault` are taken over for folders the current archive has not fetched. Both
  archives must use the same hash algorithm; a damaged file, a finding in the other archive's
  chain, or an account name used for different mailboxes in both `mailvault.toml` files stops the
  merge unless `--force` is given. `--dry-run` shows what would be copied. An archive with
  another hash algorithm is merged with `--rehash`: its files are hashed anew on the way in and
  its claims replayed with the new names, with time, source and run unchanged; its chain of
  segments is not carried over. An empty archive created with `init --algorithm` and a
  `merge --rehash` of the old one move an archive to another hash algorithm
- **`ossuary-fix previous` rewrites segment headers into the list form.** It is the first fix that
  rewrites sealed segments: each rewritten segment gets a new name, every segment after it is
  rewritten to name it, the old files are removed from `claims/`, and the query index in `cache/`
  is removed and rebuilt by the next command. Make a copy of the archive first
- **[Reading an archive without ossuary](docs/recovery.md)** shows with examples how to get files
  back from an uncompressed or compressed archive with a shell, `zstd` and `jq`: which file is
  which, restoring every file under its path, and checking the archive

## [0.10.1] - 2026-09-24

### Added

- **`ossuary mailvault init` writes a `mailvault.toml` to start from**, with an example of each
  kind of account: IMAP with all keys, Gmail, Proton Mail through Proton Bridge, and Microsoft 365
  over MS Graph. The examples are commented out, so nothing is fetched until one is filled in. An
  existing `mailvault.toml` is not overwritten
- **`ossuary mailvault folders` lists the folders of the configured accounts**, one
  `account:folder` per line, so the names for the `folders` key can be looked up. It takes
  account names and `--allow-exec` like `fetch`
- **Each release has one tarball per platform with all programs**, instead of one file per
  program. The Homebrew tap installs from it: `brew install sniner/tap/ossuary` installs all eight
  programs on macOS and Linux and picks up a new release within a day

### Changed

- **`ossuary mailvault` has subcommands.** `ossuary mailvault fetch` replaces the bare
  `ossuary mailvault`, with the same options and account names.
  `ossuary mailvault import DIR [MAILBOX...]` replaces `--from-vault DIR` for importing an archive
  of the Python tool mailvault
- **`ossuary mailvault` separates account and folder in `mailbox:place` with a colon**:
  `gmail.com:[Gmail]/All Mail` instead of `gmail.com/[Gmail]/All Mail`, so the account stands
  apart from the folder's own slashes. A folder known without its account is written `:old mail`
- **`ossuary mailvault import` records each place with the time from the Python mailvault's
  log** as the claim's own time, the way a fetch's claim carries the time of the fetch.
  `--as-of` then shows the mailboxes as the Python mailvault knew them at that time.
  `mailbox:seen` is no longer written

## [0.10.0] - 2026-09-23

### Added

- **`ossuary-mailvault` fetches Microsoft 365 mailboxes over MS Graph.** An account with
  `backend = "msgraph"` in `mailvault.toml` names a tenant, an application and its secret
  (`client_secret` or `client_secret_cmd`, run under `--allow-exec`) and the mailbox to read as
  `user`; it takes no host and no password, and the keys of an IMAP account are refused on it.
  The folders are the ones Outlook shows, a folder inside another as `Inbox/Projects`; every
  message goes in with its `mailbox:place` as over IMAP. Where a run carries on is the server's
  delta link, kept in `cache/`: the next run is handed only what changed, a link the server no
  longer honours costs one whole round, and the link moves forward only once every message the
  round offered has landed. Throttling and gateway trouble are waited out and asked again
- **A Microsoft 365 mailbox's categories go on the record as `mailbox:tag`**, by the name
  Outlook shows. A category is state, not history: a fetch says the marks it sees on a message
  and takes back the ones that stood and are gone, so `find mailbox:tag=Invoice` answers with
  the marks as of the last sighting and `--as-of` with the marks as of then. A message
  recategorised in the meantime comes round again on its own. The verdict counts the marks
  taken back
- **Any key of a `mailvault.toml` account can be given as `KEY_cmd`**, the way mailvault takes
  them: a command whose first line is the value, `tenant_id_cmd` and `client_id_cmd` as readily
  as `password_cmd`. It runs only under `--allow-exec`, and only when the account is reached, so
  a command that fails costs that account alone. A command's value wins over the key given
  outright; `name`, `backend` and `folders` take no command

## [0.9.1] - 2026-09-22

### Added

- **A mail's attachment says its place inside the mail.** `ossuary-extract-mail` now records the
  name the mail spelled as an `@`-led `file:path` beside `file:name`, the spelling every inner
  place has, the way a PDF's attachment and a zip's entry already do: `find file:path=*.pdf`
  reaches an attachment wherever it lay, and an attachment that was also saved to disk shows both
  places, the disk's and `@invoice.pdf`. An `@`-led place places nothing by itself, as before. A
  forwarded message nobody named says no place, as it says no name. Mails already examined keep
  their receipts; `ossuary extract --full` says the places for them

## [0.9.0] - 2026-09-22

### Added

- **`find --with-origin` answers each match with where it came from.** The same shape as
  `--with-derived` read from the other end: the farthest origin heads the tree, the match stands
  at its bottom, and every origin shows its kind ahead of what the question shows, so a mail and
  its attachment stand the same way whichever of them was asked for. A file won out of two others
  answers once per line of descent; with `--with-derived` as well, the whole line stands in one
  tree. Under `--id` the names come flat, origin first, the order `export` wants; under `--json`
  the tree nests under `derived` from the origin down; the count says `3 file(s), 2 origin(s)`
- **`ossuary-extract-image` reads XMP, under a contract of its own.** `ossuary extract image:xmp`
  records every property of a picture's XMP packet under `xmp:`, the schema prefix folded into the
  name: `xmp:dc-subject` holds the keywords, `xmp:dc-title` the title in its default language,
  `xmp:photoshop-city` the place, `xmp:xmp-rating` the stars. Lists stand with every item,
  structures fold their fields into the path, and a list of structures, such as the edit history,
  piles each field up in order. Read from JPEG (the extended packet included), PNG, TIFF, WebP and
  the HEIF family. The source is `extractor:image-xmp/1`
- **`ossuary-extract-image` reads IPTC, under a contract of its own.** `ossuary extract image:iptc`
  records the IPTC-IIM record, the press vocabulary older than XMP that still rides in JPEGs and
  TIFFs: `iptc:keywords`, `iptc:caption-abstract`, `iptc:by-line`, `iptc:credit`,
  `iptc:copyright-notice`, `iptc:date-created` and the rest, each dataset by its own name. The
  source is `extractor:image-iptc/1`
- **The `raster` contract reads the HEIF family.** A HEIC or AVIF now says its width, height, bits
  per channel, alpha plane and colour model from its `meta` box, the codestream unopened; a grid of
  tiles answers as one picture
- **`ossuary-extract-pdf` brings a document's attachments out, under a contract of its own.** A
  ZUGFeRD or Factur-X invoice is a PDF with the invoice's XML embedded; `ossuary extract
  pdf:attachments` writes every embedded file out as a derived file, tied to its document by
  `prov:origin`, named as the document names it (`file:name`), placed as `@factur-x.xml`
  (`file:path`, the spelling every inner place has), announced with the kind the document declares,
  and carrying what the document said about it: `pdf:desc`, `pdf:af-relationship`,
  `pdf:creation-date`, `pdf:mod-date`. Both the catalog's embedded files and page attachments are
  found. What will not come out stays inside with a `prov:note` saying why

### Changed

- **`find --with-derived` draws its answer the way `tree` does.** Each derived file hangs on a
  branch beneath its origin, `├──` and `└──` with the bar between, and a file's pairs stand under
  its name beside the bar that leads to its first branch. `find` without the option keeps its
  plain blocks; `--id` and `--json` are as they were
- **The `exif` contract leaves a TIFF's layout out.** `StripOffsets`, `StripByteCounts`,
  `RowsPerStrip`, the tile equivalents, the thumbnail's offset and length and the pointers to the
  other directories say where bytes lie and nothing about the picture; a scan's strip offsets were
  thousands of numbers under one attribute. What the picture is, `ImageWidth`, `BitsPerSample`,
  `Compression`, still stands. Claims already written stay in the log; `ossuary extract image
  --full` does not take them back
- **`about` spells the run as `[run:…]`, bracketed beside the source.** A line now ends
  `[extractor:mail/1] [run:c7a1e2d4-…]` instead of `[extractor:mail/1]  run c7a1e2d4-…`; the
  same words, one shape
- **The PDF extractor's text contract is now named `text`, its source `extractor:pdf-text/1`.** The
  program of one trade became one of two, and each contract's source names it, the way
  `extractor:packed-list/1` does. The old receipts under `extractor:pdf/1` no longer count: every
  PDF is examined again on the next `ossuary extract pdf`, which says the same text and info again

## [0.8.0] - 2026-09-21

### Breaking changes

- **A place inside an archive is spelled with a leading `@`, and stands as `file:path` on the
  unpacked entry and as `packed:path` on the archive; `zip:entry` and `zip:path` are gone.** One
  term now reaches a file wherever it lay: `find file:path=*/2026-03.pdf` finds it on a disk or in
  an archive, and which archive format it was is nobody's concern. The inventory and the entry say
  the same value from either end, so "which archive holds this" and "where did this lie" are one
  question. An `@`-led place places nothing by itself: the entry is present while its archive is,
  as before. `export` lays an unpacked entry out under its path in the archive, so two entries
  named alike in different folders stay apart; the mount leaves inner places out of its tree.
  Nothing on an existing record is rewritten: `ossuary-fix packed` says every old inventory line
  and entry path again in the new words, `@` in front, with the old claim's moment, source and run.
  No schema version and no extractor generation moves

## [0.7.0] - 2026-09-21

### Breaking changes

- **A derived file's origin is `prov:origin`, no longer `derive:derived-from`.** Where a blob came
  from is provenance, so it stands beside `prov:examined` instead of alone in a namespace of its
  own, and the one attribute that was a predicate is now a noun like every other, so a term reads as
  one: `find prov:origin=e9ed…`. Nothing on an existing record is rewritten, the log being what it is,
  but the present is asked in the new words: a derived file whose origin stands only under the old
  name is held, not placed, until said again. `ossuary-fix origin` says every such origin again in
  seconds, with the old claim's moment, source and run; the old claims stay on the record as they
  were said. No schema version moves

### Added

- **`ossuary-fix`, a repair tool for the scars a 0.x archive collects.** One fix per scar, each
  reading the whole log and writing exactly what is missing, a second run finding nothing to do;
  `--dry-run` says what would be written. The first fix is `origin`, above
- **`find --with-derived` answers each match with what was won out of it.** Every derived file
  stands indented beneath its origin, as far as the derivations go, showing its kind ahead of what
  the question shows: a mail, its attachment, the attachment's text, in one answer instead of a
  copied id and a second `find prov:origin=…`. Under `--id` the names come flat, ready for
  `export`; under `--json` they nest under `derived`; the count says `3 file(s), 5 derived`

### Changed

- **A derived file carries a `file:name` only where the extractor said one.** The name an
  extractor announces a file under is a handle in its working directory; the record used to learn it
  as `file:name`, so every text excerpt was called `text.txt` and an attachment whose name had to
  yield to a collision stood under the made-up one as well. Mail attachments and zip entries keep
  their names, said by the extractor; extracted text has none. Names already on the record stay
  there, the log being what it is; `ossuary retract` takes one back where it bothers

## [0.6.3] - 2026-09-21

### Fixed

- **`find`, `ls`, `tree` and the mount answer in well under a second again.** Asking the
  present, the default scope, walked from every placed file to what was derived from it without an
  index, and took the better part of a minute on an archive of some thirty thousand files; the walk
  now goes through the index the cache already had. Nothing on the record changes, and the cache
  needs no rebuild

## [0.6.2] - 2026-09-20

### Changed

- **The same programs as 0.6.1, released from a commit whose CI run passed.** 0.6.1 was tagged
  on a commit that failed CI on an unused import in a test module; nothing in the shipped binaries
  differs

## [0.6.1] - 2026-09-20

### Fixed

- **A date alone means the same at every door.** `ossuary-mount --as-of 2026-09-01` read the date
  as the day's start where `ossuary --as-of` closes at its end; both now close at the end, and the
  mount takes a run id in place of the time, as the README already said. `find time=` reads a date
  the same way: `time=..2026-09-01` now includes the first, `time=2026-09-01` is the whole day, and a
  bound that names no moment is refused instead of compared as text
- **`export RUN` and `extract RUN` no longer deny a run that named no file.** A run of retractions,
  tags or findings alone is on the record, and `history` lists it; both now say the run named no
  file, and keep "no run on the record" for an id no claim carries
- **`ingest --emptied DIR` takes a directory that is no more.** It used to fail on resolving the
  name and take nothing back; the word now covers the plainest case, and every place on record
  under the vanished directory is taken back
- **A carried file's name no longer fails the whole examination.** An attachment or zip entry
  named longer than a filesystem takes, or with control characters in its name, made
  `ossuary-extract-mail` and `ossuary-extract-packed` fail the mail or zip on every run. The file
  now waits under a name cut to fit, and the spelled name goes on the record as `file:name`, the
  way a name that had to yield to a collision always did
- **`ossuary-extract-packed` streams each entry** into its file instead of holding it in memory
  whole, and an entry that unpacks to more than 1 GiB stays inside with the reason on the record,
  like an encrypted one
- **`ossuary mailvault` gives up a server that falls silent.** A connection that accepts and then
  says nothing held the run for good; a read or write that gets nothing for five minutes now fails,
  and the folder is named in the tally
- **`ossuary history` counts claims one way.** The line said "203 claim(s), 7 taken back" where the
  JSON said 210 claims; the line now reads "210 claim(s), 7 of them taken back", the JSON's reading.
  Two runs begun in the same second are listed in the order they began even when one went on past a
  seal
- **`ossuary mailvault` refuses `tls = false` against any host but this machine.** The README
  always said plaintext is for a bridge on loopback; the config is now read that way, and a password
  never crosses the network in the clear by a slip in the file. A takeover that fails halfway keeps
  the messages it took in remembered, and a call refused for its config or its accounts no longer
  leaves an empty memo behind
- **`ossuary-mount`** never plants a `.` or `..` from a place on record as a name in the view
- **`ossuary audit`** no longer hedges its two observations with "not a finding"; the JSON
  `observation` key says it. `ossuary ingest --help` counts six claims per file, as the record has
  since 0.6.0

## [0.6.0] - 2026-09-19

### Breaking changes

- **Every claim names its run.** A claim gains a seventh field, `run`: the id of the call that wrote
  it, the same dashed id the verdicts have always named. Ingest, extract, mailvault, annotate and
  retract all stamp it, on assertions and retractions alike, so "arrived together" and "taken back
  in one sweep" are exact for every kind of call. The `prov:run` attribute is no longer written; it
  said the same thing, for files a run took in only. Claims written before this version have no
  `run`, read as they always did, and still carry their `prov:run` where they had one — but no
  `run=` term and no `history` line reaches them; `find prov:run=ID` does, as before. The index
  cache has a new column: delete `cache/index.sqlite`, and the next call folds it anew
- **`ossuary find --all` asks the record.** It used to ask the standing set for every file held, at
  a place or not; it now asks every claim ever written, retractions included, on every file held. A
  value taken back answers again under `--all`, and a shown pair is a value once said, standing or
  not; `about` tells which

### Added

- **`ossuary history`** lists every run on the record, oldest first: the moment it closed, spelled
  the way `--as-of` takes it, its id, how many files and claims it wrote, how many of them took
  something back, and who spoke in it. `--json` answers one object per run, `--as-of` narrows it to
  the runs closed by then
- **Field terms in `ossuary find`.** A term whose name has no colon names a field of the claim —
  `subject`, `attribute`, `value`, `time`, `source`, `run`, `retract` — and asks about the claim
  behind a value, for every attribute term at once: `find run=ID file:name` is what a run named,
  `find source=user user:tag` what you tagged yourself, `find time=2026-09-01..` what was written
  since September, `find --all retract=true file:path` what was ever taken back, the paths shown.
  Patterns read like attribute patterns, in the field's own spelling. A field term shows nothing of
  itself; a bare field name shows the field's values on each match. Under the standing set a value
  said twice answers for the run that said it last; `retract` is refused without `--all`, because a
  retraction never stands
- **`--as-of RUN`** wherever `--as-of` stands: a run id in place of the time closes the view after
  that run's last claim, so two runs within one second still come apart

### Changed

- **`ossuary about`** ends each line with the claim's run, `[ingest]  run 315e…`; a claim from
  before runs ends with its source as before. `--json` carries the field as the log spells it
- **Every writing verb names its run.** `extract` closes with `2 file(s) examined in all, 1 derived
  file(s) taken in; run …` whenever it examined something, where it used to name the run only when
  files were derived; `annotate` and `retract` close with `…, run …` too
- **`export RUN` and `extract RUN`** read the run field: a run's files are the ones whose place or
  name it wrote, exactly as before for runs of this version. A run from before this version is not
  found by them; `find --id prov:run=ID | xargs ossuary export DIR` still is
- **The index cache's view of runs** is `v_runs`, one row per run with first and last moment, file
  and claim counts and retractions, where `v_arrivals` counted `prov:run` claims

## [0.5.0] - 2026-09-18

### Changed

- **`ossuary ingest` notices what is gone.** A file no longer at a place the record stands by, under a
  directory the run walked, has that `file:path` taken back: one retraction under the run's own
  source, nothing erased. The bytes stay, everything else known about the file stays, and
  `--as-of` before the run still shows it where it was. What the walk did not cover is not judged:
  a directory that would not open, a path config.toml excludes, a root named as a single file, a
  place last seen on another host, and a directory the walk meets not one file under while places
  stand on record there, which is what a mount point looks like with nothing mounted. `--dry-run`
  counts what would be taken back. The verdict reads `2 no longer at their place, taken off the
  record`, or `1 directory met empty, nothing judged there`
- **`ossuary find` answers with the present.** Only files still lying somewhere answer: a
  `file:path` or `mailbox:place` standing on them, or, for what a tool won out of another file, on
  their origin. A file gone from every place it was seen at is still held and still answers
  `--as-of` a day it lay there, but not a question about today

### Added

- **`ossuary find --all`** asks for every file the archive holds, at a place or not
- **`ossuary ingest --collect`** takes in what is there and judges nothing gone: for a directory
  that is emptied after every run, an inbox, whose files are meant to live on in the archive
- **`ossuary ingest --emptied`** is the word that the named directories were emptied on purpose:
  every place on record under them is taken back, however little the walk meets

- **`ossuary maintain weed`** takes out of `derived/` what `content/` holds as well: a file won as
  an attachment first and taken in as an original later stands in both stores under the same name,
  and only the original ever answers. Both copies are read whole and proved against their name
  before anything goes; a damaged derived copy of a sound original goes too. Where the original is
  the damaged one and the derived copy sound, the file stays and says so, and `--repair` sets the
  damaged original aside under its `.corrupt` name and stores the sound bytes in its place. Damaged
  in both stores, or unreadable, it stays. `--dry-run` says what would go; `--verbose` names every
  file taken out. Exits 1 when a file was left standing
- **`ossuary audit` notes files held by both stores**, not as a finding, with the way to `maintain
  weed`, and says how many of them have a damaged original beside a sound derived copy. `--json`
  answers each as `{"observation":"twin", …}` with how both copies fared

## [0.4.1] - 2026-09-18

### Changed

- **Verdicts read plainer.** `ossuary ingest` closes with `5 file(s) stored; 35 claim(s) written, run
  …`, a repeated run with `0 file(s) stored, 5 unchanged since the last run; 0 claims written`, and
  `ossuary mailvault` counts `stored`, `already stored` and `already on record` the same way; an
  archive met on the walk reads `ossuary archive, skipped`

## [0.4.0] - 2026-09-17

### Changed

- **The receipt names who looked.** A `prov:examined` claim's value is now the extractor's source,
  `"extractor:image-exif/1"`, where it was `true`; the claim's own source says the same word. The
  worklist, `--full`'s list and the one-file check read the standing set for it, so a retracted
  `file:mime` takes a file off an extractor's list and a retracted receipt puts it back, which
  neither did before. Receipts reading `true` no longer count: the next `ossuary extract` examines
  every file once more, and thereafter only when a generation is raised
- **The index cache has a new shape.** Subjects, attributes, sources and segments now stand in
  tables of their own and appear in the claim history and the standing set as integer ids; the
  standing set carries each value's newest moment, so a mount without `--as-of` reads it instead of
  replaying the history; and the connection waits up to five seconds for a fold running beside it
  instead of failing at once. Four views are for a look with `sqlite3`: `v_claims` and `v_standing` show both
  tables with names in place of the ids, `v_places` every standing `file:path` bare, `v_arrivals` what
  each run took in. The cache is a cache: delete `cache/index.sqlite` before the first
  call of this version, and the next call folds it anew. An old file left in place fails with an
  SQLite error naming a missing column, which is the same message

- **`ossuary extract` names the file an extractor speaks about.** What an extractor writes on
  stderr â the PDF extractor's "mostly not text, discarded", say â used to pass through bare, and
  no reader could tell which file it meant. Every line now comes with the file's digest and name in
  front, the program's own name dropped where it prefixed the line; `-q` silences it like the rest
  of the narration. When an extractor gives up on a file, what it said is the reason in the
  failure list

### Fixed

- **`find` with a single term** named a file once per standing value that matched, so a file
  under two names ending in `.jpg` answered twice and was counted twice. Every file answers once

## [0.3.0] - 2026-09-16

### Added

- **`raster` contract of the image extractor** â what a file's header says about its pixel grid,
  as numbers to search by: `raster:width` and `raster:height` in pixels, `raster:depth` in bits
  per channel, `raster:alpha`, and `raster:color` (`gray`, `rgb`, `cmyk`, `indexed`). Read from the
  header alone, no pixel decoded, for JPEG, PNG, TIFF and WebP; `ossuary extract image:raster` runs
  it on its own. See [the vocabulary](docs/vocabulary.md)
- **`ossuary maintain mend`** â the first verb of a new family, repairs that add to the archive and
  rewrite nothing. Where the audit finds the chain of sealed segments in pieces, this closes each
  break with a mend: a segment of no claims that names the two ends it joins, stored like any
  other. Nothing already sealed is touched, and the segment after the break still names what it
  named, so the record keeps saying what was lost and where. A break behind a segment that is
  held but damaged is left open, and the run exits 1. `--dry-run` says what would be mended
- **Mends in the segment format** â a header member `mend`, with `before` (the segment the mend
  stands in front of) and `replaces` (the lost segment's name, when known); see
  [`docs/format.md`](docs/format.md). Generation 1 gains a member, as it was allowed to
- **Library: `Log::mend`, `Log::head_follows`, `mend`** â store a mend; make the open head name a
  segment; close one `Break` the audit reported
- **`ossuary attributes`** â every attribute standing on the record, sorted, one per line: the
  words a question can be asked in, bare so they paste into `find`. Namespaces like `exif:`
  narrow the answer, `--count` puts the number of files each attribute stands on in front of it,
  `--json` answers one object per attribute, `--as-of TIME` answers for a moment past. An
  attribute every value of which was retracted is not among the words, since no `find` could
  reach it
- **Library: `Index::attributes`** â every standing attribute with the number of subjects it
  stands on

### Changed

- **Extractors say their generation, not their release.** The number in an extractor's source,
  `extractor:mail/1` where it read `extractor:mail/0.2.0`, is now raised by hand and only when the
  extractor sees more or differently than before; it no longer moves with each ossuary release,
  which had every release write the whole extractor record anew. The next `ossuary extract`
  examines every file once more under the new sources, and thereafter only when a generation is
  raised. Every claim already written stands as it was said
- **`ossuary-extract-exif` is now `ossuary-extract-image`**, a program of two contracts: `exif`,
  which is the old extractor unchanged, and `raster`. `ossuary extract image` runs both,
  `ossuary extract image:exif` the one; a config naming `exif` under `[extract] run` names `image`
  now. The EXIF source reads `extractor:image-exif/1`, so the next `ossuary extract` examines every
  image once more
- **`ossuary audit`** now names a broken chain for what it is. A segment naming no predecessor,
  beyond the one the archive begins with, stands where the open head was lost and begun anew, and
  the lost head's claims went with it: a finding (`head-lost` under `--json`), where it was an
  observation before. The answer lists every piece of the chain with its ends, its claim count
  and its span, and each break with what the record says of it and what to do. A break a mend
  has closed is noted, not counted (`mended` under `--json`), and so is a mend whose loss was
  made good since, the segment restored from a copy (`restored`); a chain that runs in a circle
  is a finding (`chain-loop`). The `unchained` observation is gone
- **Library: `LogAudit`** answers `chains`, `breaks`, `mended`, `restored`, `idle_mends` and
  `looped` in place of `unchained`; `predecessor_missing` leaves out what a mend stands in for

## [0.2.0] - 2026-09-11

### Added

- **Segment chain** â from the second segment of an archive on, a segment's header names the
  one sealed before it (`previous`, its digest), so the record hangs together from the open head
  back to the first segment
- **`ossuary audit`** follows the chain: a segment named as sealed before another, or as the last
  one sealed before the open head, that no store holds is a finding â a sealed segment is gone
  (`missing-segment` under `--json`). More than one segment naming no predecessor is noted, not
  counted (`unchained` under `--json`)
- **`ossuary mailvault`** â a new outside verb, [`ossuary-mailvault`](ossuary-mailvault/README.md):
  whole mailboxes fetched over IMAP into the archive. The mailboxes stand in `mailvault.toml` in
  the archive root, one `[[account]]` table each (`password_cmd` runs only under `--allow-exec`);
  naming accounts fetches those alone. Every message goes in once, however many folders carry it,
  with the place it was seen in as a `mailbox:place` claim â account and folder, one value. Each
  folder's fetch carries on where the last one left off: its UIDVALIDITY and highest fetched UID
  are remembered in `cache/`, and the server is asked only for what lies above; `--full` fetches
  every folder whole, `--dry-run` says what a run would fetch and writes nothing
- **`ossuary mailvault --from-vault DIR`** takes an archive of the Python mailvault over whole:
  every message with every mailbox and folder its log saw it in, and the date the log first saw
  it there, held against its own name on the way. Interrupted, the next call carries on where it
  left off
- **`mailbox:` namespace** in the [vocabulary](docs/vocabulary.md): `mailbox:place`, where a
  message was seen; `mailbox:seen`, when a takeover's vault saw it there
- **Library: `admit` and `record`** â the two steps through which content enters an ossuary
  archive: `admit` streams bytes into the content store and answers what it saw (subject, whether
  new, size, sniffed kind); `record` puts an admission on the record with the taker's
  `Sighting` â its facts, the run, the user's tags â and the day-one facts. `ingest` goes through
  both now. A taker that knows what it holds says the kind itself, on every sighting, so a message
  first taken in as a file and later fetched from its server is `message/rfc822` all the same

### Changed

- **Segment header** â a reader passes over header members it does not know; generation 1 may
  gain members that add to what a header says without a new generation. What a reader must
  understand to read the claims stays a matter for a new generation ([docs/format.md](docs/format.md)).
  0.1.0 refused every member it did not know, so a 0.1.0 build reads no archive this version has
  sealed in â the way back is this version, which reads 0.1.0 archives unchanged

## [0.1.0] - 2026-09-09

### Added

- **Archive format, generation 1** â the reading contract in [docs/format.md](docs/format.md):
  content, derived content and claims as three [immure](https://github.com/sniner/immure) stores
  ranked by what losing them costs â what was taken in and what tools made of it never mingle â
  an append-only claim log in sealed segments, disposable caches, and recovery with shell
  tools alone
- **Attribute vocabulary** â [docs/vocabulary.md](docs/vocabulary.md): what each attribute means
  and how standing claims become an answer â every attribute is a set of standing values,
  deduplicated at fold time; narrowing to one value is the reader's own policy; extractors
  record verbatim, interpretation stays at query time â and when an examiner has something to
  say that its harvest cannot, one sentence in its own words goes on the record as `prov:note`
- **`ossuary init`** begins an archive â or completes one already standing: nothing standing is
  remade or edited, and what is missing (today: `config.toml`) is added
- **`config.toml`** in the archive root: `[ingest] exclude` glob patterns (`.DS_Store` and
  friends never go in; an excluded directory is not walked), `[store] compress` (zstd for new
  entries, in the content and derived stores alike â what one holds is as sensitive as the
  other; what is already stored keeps its form, and reading understands both) and
  `[extract] run` (the extractors a bare `ossuary extract` runs, in order). A missing
  file means the defaults; an unknown key is refused rather than half-applied
- **`ossuary ingest PATHâ¦`** takes directory trees and single files in, any mix, several per
  call â a glob's expansion included â all under one run id, so "arrived together" stays an
  askable fact; a path that will not resolve is named in the verdict and costs only itself.
  Every regular file goes
  into the content store, seven day-one claims per new blob into the log â a blob met again gets
  its sighting only, and every place and name it sat under goes on the record; the mtime is
  recorded at the precision the filesystem observed it. `--tag TAG` (repeatable) says the
  user's own word at arrival: a `user:tag` claim under the source `user` on every file the run
  records. A repeated run remembers what
  it already observed (in `cache/`) and leaves unchanged files in peace: not read, not hashed,
  no claims â tags among them, and the verdict says so; `--full` looks at everything anew. An
  archive met on the walk is left whole and counted in the verdict, and naming one â or a path
  inside one â refuses the call: an archive never takes in an archive, its own least of all.
  `--dry-run` walks, counts and measures â same excludes, same memory â and writes nothing:
  "would take in 1,204 file(s), 3.7 GiB" is the answer a forgotten ISO shows up in
- **`ossuary seal`** closes the open segment; its claims become part of the sealed log. The open
  segment also closes itself once it grows to 1 MiB â a few thousand claims â no matter which
  command was writing; the command remains for sealing on demand, before a backup or right away
- **Per-segment manifests** in `cache/manifests/` â one small memo per sealed segment (claim
  count, time range, namespaces, a bloom filter over the subjects), filed at sealing time and
  rebuilt in passing when missing: commands that walk the log no longer read every sealed
  segment just to put them in order. Like every cache, deletable at any time â the next walk
  refills it
- **`ossuary about SUBJECT`** answers everything on the record about one file, oldest first; a
  beginning of the digest is enough while it names only one file, and naming attributes (or a
  namespace, like `exif:`) narrows the answer to them
- **`ossuary find TERMâ¦`** answers which files match: terms are `attribute=value` and must all
  hold, `*` and `?` match within text values, `low..high` asks for a value inside the range
  (either side open â `file:modified=2026-09-01..` is "changed since September"; bounds compare
  in the attribute's own spelling; a value in double quotes is literal), and
  `--missing ATTRIBUTE` (or a namespace like `exif:`) asks for what a file lacks. Only standing
  values count â a retracted value no longer answers. The question is also the projection: each
  match answers as a block â the file's name (shortened like a git hash, growing as the archive
  does) on a line of its own, the shown attributes indented beneath it as the
  `attribute=value` pairs a query would use â a pair pastes back into a refined query, quotes
  and all, and every standing value is shown. The filters show themselves until a bare
  attribute stands among the terms; then only the bare ones show â explicit beats implicit,
  and `find file:name=*.pdf file:modified` answers with the times alone. A namespace like
  `exif:` shows all of it, and with only bare attributes every file on the record answers. `--id` answers with the full names
  alone, one per line, ready to pipe; `--json` answers one JSON object per match with the
  values as lists
- **`ossuary ls [PLACE]`** and **`ossuary tree [PLACE]`** browse the record's places: every place
  a file was ever seen at and still stands answers â the record, not a disk, so every machine's
  paths stand in one forest and outlive the disks they were on. `ls` shows one level â folders
  with a trailing slash, one line per file with its short name first, the way `export --dry-run`
  speaks â and `--json` answers one object per entry, the names spelled in full. `tree` draws
  the whole subtree, short names bracketed beside the files. Without a PLACE the roots answer;
  one name may honestly carry several files, when different bytes stood there over time, and a
  retracted place no longer answers
- **`ossuary mount DIR`** grafts the whole forest onto a directory, read-only â the archive's
  files readable in place by any program, browsable in a file manager. The command stays in the
  foreground and Ctrl-C gives the directory back; `umount` and the Finder's eject work too. A
  mountpoint the command created goes with the mount when it ends. A door for each platform,
  neither asking for root nor installing anything kernel-side: on macOS the room is served over
  NFS on 127.0.0.1 and mounted by the system's own client, on Linux it is a FUSE filesystem
  mounted through `fusermount3` from the fuse3 package every distribution ships.
  Where the record says more than a filesystem can, the view narrows by declared policy: of
  several files standing at one name the newest wins, and a name standing as file and folder at
  once keeps the folder, the file stepping aside under a name carrying its digest.
  `--as-of TIME` shows the record as it was known at that moment (UTC): files since retracted
  stand again, files since arrived are absent, and a place whose file changed shows the old
  bytes â mount today and last year side by side and compare
- **Outside verbs**: an unrecognised command looks for its own program â `ossuary mount â¦` runs
  `ossuary-mount â¦` from the `PATH`, the resolved archive travelling as `OSSUARY_ARCHIVE` in
  the environment and the rest of the line passed through word for word â so heavier tools
  arrive without weighing `ossuary` itself down
- **`ossuary annotate SUBJECTâ¦ --comment TEXT --tag TAG`** puts the user's own word on files
  already on the record: each comment and tag becomes a claim (`user:comment`, `user:tag`)
  under the source `user`, on every named file â beside what `ingest --tag` said at arrival.
  Both options repeat, several files go in one call, and every name is resolved before
  anything is written, so a mistyped name refuses the whole call.
  `ossuary find --id â¦ | xargs ossuary annotate --tag â¦` is the after-the-fact batch tagging
- **`ossuary retract TARGETâ¦`** takes a statement back: what it names no longer stands, and the
  record keeps the whole story â the retraction is one more claim, under the source `user`,
  never an edit. Targets mix freely, told apart by shape: a hex name (or a beginning) names a
  file, `attribute=value` names what to take back on every named file, `attribute=..` takes
  back every standing value of the attribute. A pair speaks the answers' own language â a line
  from `standing` pastes back â and is taken literally: double quotes mean the characters
  themselves, globs and ranges are refused, and `find --id â¦ | xargs ossuary retract` takes
  back across a found set. Everything resolves before anything is written: a pair standing on
  none of the named files refuses the whole call. Anything on the record can be taken back,
  the machines' word included â a later `extract --full` or a new extractor version may
  honestly assert it again; the user's own word returns with `annotate`. `--as-of` still
  answers for the day before, and exporting a whole run keeps speaking what the run recorded.
  `--dry-run` shows what would fall, and writes nothing
- **`ossuary standing SUBJECT [ATTRIBUTEâ¦]`** answers what currently stands on one file â
  retractions applied, repeats collapsed â where `about` answers with everything ever said.
  Without attributes the whole standing comes, one `attribute=value` pair per line in the query
  spelling, so a pair pastes into `find` as a term; attributes narrow it, `exif:` names a whole
  namespace, and exactly one attribute answers bare â the values alone, one per line, strings
  without quotes, ready for a script. Several lines mean the attribute honestly holds several
  values, and choosing among them stays the caller's policy. Exits 1 when nothing stands, so a
  script can test for it
- **`--json`** on `about` and `standing` answers ready for `jq`: `about --json` gives each claim
  exactly as the log spells it, `standing --json` one object with every shown attribute's
  values as a list
- **`--archive DIR`** on every command names the archive to work in; standing in it is enough,
  and so is the environment â `OSSUARY_ARCHIVE` holds the name for a whole shell session, the
  flag still outranking it
- **`--quiet`** on every command keeps the run's narration off stderr â counts, progress, hints;
  answers and errors still come
- **`ossuary get SUBJECT`** hands a file's bytes back, to stdout or `--output FILE`; short
  digests resolve against the content and derived stores, from six characters up
- **`ossuary export PATH IDâ¦`** lays files back out of the archive, as they arrived: each ID is
  one file (its hex name, or a beginning) or a whole run â the id an ingest or extract verdict
  names, spelled out whole â and both kinds mix in one call. A run's files land under the paths
  that run recorded, kept relative: the folders all the exported files share are trimmed away,
  unrelated places become sibling folders under PATH, and what lay side by side lands side by
  side. A file named alone lands at every place still standing on its record â no place is
  preferred over another, and a retracted one no longer counts; a derived file, which never sat
  anywhere, flat under its recorded names; the same bytes standing at two places come out as two
  files, the way they stand. Nothing standing at PATH is ever overwritten â a
  file already there with the same bytes counts as done, different bytes are a named failure â
  and `--dry-run` answers what would land where without writing anything. A destination inside
  the archive is refused â exports land outside it.
  `ossuary find --id â¦ | xargs ossuary export DIR` exports a found set
- **`--as-of TIME`** on `find`, `ls`, `tree`, `standing`, `about` and `export`: the same
  question, answered with what the archive knew at TIME â claims recorded later sit out,
  assertions and retractions alike. The axis is claim time, never the file's own: a file
  changed in March and taken in come June appears in the June view. RFC 3339 UTC; a date
  alone closes at that day's end â "as of the first" means the first has happened. A re-ingested
  file's earlier bytes answer at its path, because the newest claim before TIME still carries
  the old digest
- **`ossuary audit`** proves the archive intact from its own files alone â the cache plays no
  part. Every file in the content and derived stores is read back whole and its bytes re-hashed
  against its name; every sealed segment and the open head must read back claim by claim; and
  every file the claims speak of â as a claim's subject, or named as what a derived file came
  from â must be held by a store, because nothing is ever deliberately removed from an archive.
  Files held that no claim speaks of are noted, not counted as findings: an interrupted run
  leaves such files, and the next arrival records them. The answer counts what it finds, up to a
  handful of names spelled out right there; `--json` answers one object per finding, ready for a
  script, and a sound archive answers an empty stream. Exits 0 when the archive is sound, 1 when
  findings stand
- **`--verbose`** on every command: answers in full, every name spelled out where a count would
  stand â today `audit` is the one command with more to say
- **`ossuary id FILE`** names a file the way the archive would â hashed from its bytes, the file
  only read â and says whether the archive already holds it; works before an ingest as well as
  after
- **`ossuary extract [NAME]`** runs one extractor â its own program, `ossuary-extract-NAME`
  found on PATH â or, with no NAME, the archive's own list from `[extract] run`, in rounds
  until a whole round finds nothing left to examine: what one extractor hands back, the next
  round offers to whichever extractor reads it, so a single call drives a chain like
  mail â attachment â text to its end (list order costs at most an extra round, and a call cut
  short continues next time â the worklist is refolded from log and receipts, not queued). A
  listed extractor that cannot answer `--identify` is skipped with its reason while the healthy
  ones still run. Each goes over every file of a kind it reads that it has not examined yet:
  findings go on the record under the extractor's name, and every examined file gets a receipt,
  found something or not, so a repeated run costs only what is new and a new extractor version
  looks at everything again. Every derived file taken in is stamped `prov:run` with the call's
  own run id â the same anchor an ingest run leaves â so "won together" stays an askable fact. An extractor can hand back files as well as findings â an unpacked attachment,
  extracted text â and each goes into the archive's derived store as content of its own, named
  and typed in the extractor's words (`file:name`, `file:mime`) and tied to its origin
  (`derive:derived-from`) â apart from the originals, so nothing that ever tidies derived
  content can reach what was taken in. Bytes the archive already holds as an ingested
  original â the attachment that was also saved as a file â are recorded without a second
  copy: a digest is store-agnostic, and the bytes answer from the content store;
  `--temp-dir` says where derived files wait on their way in, for when the archive sits on a
  slow share. The closing line names the call's run id whenever files were derived, so the
  batch is one paste away from `export` or another `extract`. Naming files narrows the run to
  them â `extract pdf SUBJECT` examines one file
  now instead of everything that waits, a beginning of the digest is enough, and a named file
  is handed over even when its kind is not one the extractor reads; a whole run's files are
  named by its dashed id, runs and files mixed freely â the grammar `export` speaks.
  `--dry-run` runs the extractor over the named files and shows what it would record â the
  claims, and each derived file with name, kind and size â then drops it all, receipt
  included: nothing written. It demands named files, because a rehearsal over everything that
  waits would examine the whole archive and keep none of it. `--full` examines anew,
  receipted or not: the named files, or everything of a kind the extractor reads â for the
  extractor upgrade that is worth a fresh look at the archive. The pipe protocol, open to any
  language, is [docs/extractors.md](docs/extractors.md)
- **Extractor contracts** â one program may carry several separately receipted capabilities:
  `--identify` answers one JSON line per contract, each with its own name, source, MIME list and
  `derives` flag, and each runs over its own worklist onto its own receipts. `ossuary extract
  NAME` runs every contract the program offers; `ossuary extract NAME:CONTRACT` runs one, and
  the same spelling holds in `[extract] run` â so "inventory the archives, never unpack them"
  can stand in `config.toml` as `"packed:list"`. Single-contract extractors are untouched: one
  identify line, spoken to exactly as before
- **`ossuary-extract-exif`** â the first extractor: EXIF fields verbatim, tag names kebab-cased
  under `exif:`, values as the format stores them (`"2019:07:14 11:02:41"`, `"28/10"`)
- **`ossuary-extract-pdf`** â the first deriving extractor: a PDF's plain text, extracted
  through poppler's `pdftotext` (which must be on PATH), goes into the archive as a `text/plain`
  file of its own beside the document information verbatim under `pdf:` (`pdf:title`,
  `pdf:creation-date` â dates as the document spells them). A document with no text to give â
  scanned pages, an unreadable file â is examined all the same, with nothing found; a harvest
  that is mostly not text at all â glyph numbers from fonts that do not say what they spell â
  is discarded rather than archived as noise, and the reason goes on the record as a
  `prov:note`
- **`ossuary-extract-mail`** â the mail extractor: a message's own headers verbatim under
  `mail:` (`mail:from`, `mail:subject`, `mail:date` â unfolded and their encoded words decoded,
  otherwise as the mail spells them; the transport's trail stays untold), and what the mail
  carries handed over as content of its own â named attachments and nested messages, each typed
  as the mail declared it, an attachment's content-id on its record. It reads `text/plain`
  deliberately, because a mail on disk sniffs as plain text: bytes that are no message are
  examined with nothing found, and a recognized mail gains the sharper `file:mime` of
  `message/rfc822` beside the sniffed word. An mbox is a mailbox, not a message: it stays
  shut, but gains its own kind, `application/mbox`, the same way
- **`ossuary-extract-packed`** â the archive extractor, and the first program of two contracts:
  `list` inventories a zip without unpacking a byte â one `zip:entry` claim per entry, standing
  on the archive itself, so "which zip holds a file so named" becomes a question the record
  answers â and `unpack` hands every entry over as content of its own, flattened to its bare
  name (colliding names yield to a counter, the spelled name kept as `file:name`), its place
  inside the zip on the record as `zip:path`, its kind sniffed the way ingest sniffs, since a
  zip declares none. A zip that is really a document wearing zip as its envelope â epub and the
  OpenDocument family by their `mimetype` first entry, Word, Excel and PowerPoint by their type
  manifest â is recognized from the bytes, left shut, and gains its sharper `file:mime` instead;
  a jar promises nothing about its insides and is treated as the archive it is. Encrypted or
  damaged entries stay inside â there is no password to offer â and each says why as a
  `prov:note` on the record, so a zip that unpacked incompletely never reads like one that
  unpacked whole; bytes that do not read as a zip are examined with nothing found
