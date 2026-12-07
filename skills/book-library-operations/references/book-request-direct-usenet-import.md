# Direct Usenet import when Bindery API access is unavailable

Use this fallback only when the normal Bindery workflow cannot be authenticated or cannot find the requested book. It applies to ebooks obtained through the existing Prowlarr → SABnzbd stack.

## Resolve the exact edition

Confirm title, authors, and all relevant ISBNs before grabbing. A requester may provide the print ISBN while an indexed release uses a hardcover or ebook ISBN. Check publisher metadata for edition-equivalent ISBNs; do not reject a result solely because its ISBN differs.

Search Prowlarr by title as well as each ISBN. Restrict candidates to book categories (`7000`, especially `7020`) and inspect title, size, indexer, protocol, and categories. Broad title searches can return unrelated or adult media, so require one exact, unambiguous book candidate.

Prowlarr versions may expect repeated category parameters; a comma-packed `categories=7000,7020` can return HTTP 400. Searching without categories is acceptable for discovery only if the response candidate is then explicitly checked for book categories.

## Queue through SABnzbd

Send the selected Prowlarr `downloadUrl` to SAB's `mode=addurl` endpoint with category `books`. Resolve and submit the URL inside one script/process because it contains a Prowlarr API key. Log only the release title, indexer, size, and SAB job ID.

Poll the specific SAB job until it reaches `Completed`, then capture its `storage` path. Stop on failed, encrypted, or malformed jobs.

## Validate an EPUB

1. Confirm it is a valid ZIP and `ZipFile.testzip()` succeeds.
2. Read `META-INF/container.xml` to locate the OPF package.
3. Verify title, every creator, language, identifiers, and publication date.
4. Compare embedded ISBNs with the edition-equivalent ISBNs resolved earlier.

If metadata omits a known coauthor, correct a copied EPUB—not the original completed download. Write `mimetype` first with `ZIP_STORED`, preserve all other ZIP entries, update only the OPF, and run another integrity test.

## Import and verify

Copy the validated artifact to a hierarchy such as:

```text
/data/media/books/<Author(s)>/<Title (Year)>/<Title - Author(s)>.epub
```

Set mode `0664` and group `media`. Trigger `POST /Library/Refresh` with Jellyfin API authentication, then poll recursive item search using the exact title and `Fields=Path`. Success requires Jellyfin to return the exact library path as type `Book`; file existence alone is not enough.

Do not delete the SAB payload as incidental cleanup, and do not expose internal paths, API URLs, credentials, hashes, or job IDs in the requester-facing success message.