---
name: jellyfin-library-metadata-operations
description: Diagnose and repair Jellyfin library identity, provider-ID, title, artwork, and scan-state problems without altering the underlying media. Use when a series/movie is misidentified, an unexpected title appears with no matching request, metadata points at the wrong provider record, or Jellyfin's child-item count remains stale after Sonarr/Radarr imports.
version: 1.2.0
author: Hermes Agent
license: MIT
metadata:
  hermes:
    tags: [jellyfin, metadata, library, provider-ids, scanning, sonarr, radarr]
---

# Jellyfin Library Metadata Operations

Use this class-level skill for Jellyfin metadata and library-index repairs. It complements `media-server-operations`: that skill handles requests, acquisition, queues, and imports; this one handles the identity and scan state Jellyfin presents after files exist.

## Safety model

- Use filesystem paths, filenames, and the owning Sonarr/Radarr record to trace identity, then verify against the actual media. Neither a filename nor a Jellyfin display title proves which film is inside; a mislabeled release can make both agree incorrectly.
- Prefer metadata-only repairs. Exception: when a stale Jellyfin identity is bound to an ambiguous yearless folder, rename/move the folder only through the owning Sonarr/Radarr API so its database stays authoritative; never move files behind the arr's back.
- Never identify an ambiguous or mixed-content folder. Resolve the owning arr item and inspect child paths first.
- Preserve provider consistency: use the intended item's TVDB/TMDB/IMDb IDs from Sonarr or Radarr, not a title-only guess.

## Core workflow

1. **Establish the mismatch.** Run `arr where '<displayed title>'`, inspect Seerr requests, and query Jellyfin with `Fields=Path,ProviderIds,DateCreated`. An unexpected Jellyfin title with no arr/Seerr record often points at a correctly downloaded show folder that was matched to the wrong provider record.
2. **Resolve the intended identity.** Use `arr sonarr info '<actual title>'` or `arr radarr info '<actual title>'`. Verify title, year, path, and provider IDs against the files. For an original-versus-remake report, distinguish a wrong film from a foreign dub: inspect audio tracks and actual content before relabeling or replacing. Resolve the requested edition with `arr radarr lookup '<title>'` and its exact year/provider ID. If a full-title lookup misses, retry a distinctive fragment or punctuation variant before declaring the item absent; `and` and `&` need not match.
3. **Choose the smallest repair.** For a wrong series/movie identity, use Jellyfin remote search with exact provider IDs and apply the single matching result. For a stale scan only, trigger a library refresh rather than re-identifying the item. If an ambiguous yearless folder is being reused under a stale Jellyfin identity, change it to `Title (Year)` through Sonarr/Radarr's move-files API before rescanning.
4. **Verify the parent item.** Re-query by Jellyfin item ID and confirm title, year, path, provider IDs, overview, cast, and current image tags.
5. **Verify children semantically.** Check episode/movie-version paths and counts, but also titles, provider IDs, overviews, and images. A visible parent Series object does not prove that newly imported episodes have scanned in or inherited the correct identity.
6. **Inspect local image sidecars after any identity collision.** `folder.jpg`, backdrops, season posters, logos, and `*-thumb.jpg` files can preserve the previous title indefinitely. Load suspicious files with vision; quarantine stale images before forcing replacement metadata/images for the parent and every child.
7. **Verify rendered output, not only API text.** Download Jellyfin's current poster/backdrop and every episode Primary image, inspect them, and confirm regenerated local images if enabled.
8. **Cross-check the stack.** `arr where '<correct title>'` should agree across arr disk coverage and Jellyfin child count. For replacement packs, wait for exact disk coverage, every expected track row, and matching Jellyfin child count—not merely one successful import event. Treat acquiring the requested edition and correcting the existing mislabeled listing as separate acceptance criteria: starting a correct download does not repair the old listing. Report each independently, and explicitly name any unresolved identity or access blocker rather than calling the whole repair complete.

## Critical pitfalls

- **A normal library scan does not replace stale local artwork.** After a same-title or yearless-folder collision, old `folder.jpg`, `backdrop.jpg`, `landscape.jpg`, `logo.png`, season posters, and episode `*-thumb.jpg` files may remain authoritative. Quarantine them, then call full metadata/image replacement on the exact parent and every child. Verify by downloading and visually inspecting Jellyfin's rendered images.
- **File counts and names are structural evidence, not semantic evidence.** Before saying a wrong-show repair is complete, sample the actual contents of every replacement file and separately verify metadata, artwork, and language defaults.
- **A completed download is not a completed season-pack import.** Do not declare READY on the first `downloadFolderImported` history event; require exact aired disk coverage, every expected track row, an empty relevant queue, and matching Jellyfin child count.
- A newly imported, playable item can be absent from **Recently Added** because Jellyfin adopted a preserved old file-modification timestamp as `DateCreated`. Compare `DateCreated` with the media file's mtime; if they match and are stale, `touch` the main media file, refresh that exact Jellyfin item, and verify through the affected user's `/Users/{userId}/Items/Latest` endpoint.
- Jellyfin can attach an entirely unrelated title and provider IDs to the correct media folder. Do not answer “who requested this?” from the displayed title alone; trace its `Path` and correlate that folder to Seerr and Sonarr/Radarr.
- `arr jellyfin refresh --wait '<title>'` can return immediately because the pre-existing parent object is visible while child episodes are still refreshing. It and `arr where` may also accept a longer same-prefix title as a substring match. Poll the exact Jellyfin item ID and require exact title/year/provider IDs plus an episode count matching the arr's on-disk count.
- On the current Jellyfin API, `GET /Items/{itemId}` may return HTTP 400 for this verification path. Query `/Items?Ids={itemId}&Fields=Path,ProviderIds&Recursive=true` instead.
- A successful remote-search apply is HTTP 204, but completion still requires read-back verification. Never report a repair based only on the write response.
- Require exactly one remote-search result with provider IDs matching the owning arr item. If several results remain, stop and disambiguate rather than choosing by title similarity.

## Detailed procedures

- `references/jellyfin-series-misidentification-repair.md` — trace an unexpected series back to its actual folder, apply the correct Sonarr identity through Jellyfin remote search, and verify child episodes after refresh.
- `references/jellyfin-yearless-folder-identity-collision.md` — repair stale same-prefix identity reuse by moving an ambiguous yearless folder to `Title (Year)` through Sonarr/Radarr, then verify the exact Jellyfin item and child count.
- `references/jellyfin-stale-local-artwork-repair.md` — quarantine artwork left by a same-title collision, force full parent/child replacement, visually verify rendered images, and avoid premature READY during season-pack import races.
- `references/jellyfin-recently-added-date-repair.md` — diagnose a stale `DateCreated` inherited from file mtime, repair it without deleting media, and verify the affected user's Recently Added feed.

## Relationship to other skills

- Use `media-server-operations` for Seerr requests, Sonarr/Radarr coverage, downloads, manual imports, and queue repair.
- Use `media-release-selection` when the underlying file itself must be replaced or a rejected release must be forced.
- Use this skill only when the media is correct and Jellyfin's metadata or scan state is wrong.
