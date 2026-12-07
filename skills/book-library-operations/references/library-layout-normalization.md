# Normalizing mixed book-library layouts

Use this when Jellyfin Books shows a mixture of author folders and bare root-level books.

## Diagnose before moving

1. Compare the physical tree under `/data/media/books` with Jellyfin item `Path` values. Do not assume Jellyfin's grouping is metadata-only.
2. Identify the import path:
   - Bindery typically creates `Author/Title (Year)/Title - Author.ext`.
   - A direct Shelfmark download may leave `Title.ext` and `Title-poster.jpg` at the library root.
3. Read embedded metadata before choosing a destination. For EPUB, parse the OPF identified by `META-INF/container.xml`; collect title, every creator, language, and date/year. Use the resolved provider metadata when embedded creator ordering is inverted (`Family, Given`) or the full subtitle is absent.
4. Treat root artwork as part of the same item. Jellyfin may create `folder.jpg` in the destination during a scan while the old root-level `Title-poster.jpg` still exists.

## Safe canonical migration

Canonical shape:

```text
/data/media/books/<Author [ & Author...]>/<Title> (<Year>)/<Title> - <Author [ & Author...]>.epub
```

If no trustworthy year exists, omit the parenthesized year rather than inventing one.

1. Build the complete source→destination plan first. Sanitize `/`, `\\`, NUL, control characters, and `.`/`..` path components.
2. Refuse symlinked sources, symlinked destination components, non-regular files, or any destination outside the canonical library root.
3. Preflight every destination before moving anything. Never overwrite an existing book or different artwork.
4. Record `sha256sum` for each source book.
5. Create the author/title directory, preserving the library's setgid/group behavior.
6. Move the book on the same filesystem. Prefer an atomic no-clobber operation; a hard-link followed by unlink is retryable and avoids Unix `rename` overwriting an unexpected destination.
7. Move companion artwork into the book folder:
   - no existing art → `folder.jpg`
   - existing `folder.jpg` → preserve the incoming image as `poster.jpg`
   - if the destination artwork already exists, delete the source copy only after byte/hash equality is proven
8. Do not make chmod mandatory. Shelfmark files can be owned by `bindery:media`; group-readable or world-readable is sufficient for Jellyfin.
9. Recompute book hashes at the destination and confirm they match the pre-move values.
10. Trigger a Jellyfin refresh, then query recursively with `Fields=Path` and verify every exact destination path. Jellyfin may index an EPUB under its embedded short title, so if `Title: Subtitle` does not match, retry with the title prefix before the colon.
11. Confirm no loose root-level book or poster remains for migrated titles.

## Extending `arr book add`

Keep the default synchronous path simple: after Shelfmark reports completion, organize using the already-resolved title/authors/year, then refresh and verify Jellyfin.

Supporting `--no-wait` is a separate concurrency feature, not a small extension. It requires:

- durable metadata written before the queue request
- collision-free source-ID keys
- atomic, ownership-aware claims shared by `book add` and `book status`
- no-clobber movement and recoverable partial moves
- cleanup that never removes another process's reservation or claim
- stale-claim recovery tested with two simultaneous reclaimers and crash points that leave empty owner records

Do not commit a no-wait implementation merely because happy-path tests pass. Run independent pre-commit review focused on data loss and concurrency. If the gate fails after the allowed fix cycles, preserve the diff outside the repo and restore the source tree rather than leaving unapproved staged code active.
