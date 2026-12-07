# Jellyfin yearless-folder identity collision repair

## Trigger

Use when Sonarr has complete files for `Title (Year)`, but Jellyfin assigns the same folder to an older or longer same-prefix series (for example, a request for `Title` resolves to `Title of Somewhere`). This is distinct from an ordinary provider mismatch when the existing path itself is safe to preserve.

## Diagnostic signature

- `arr status '<correct title>'` shows the expected episode files on disk.
- `arr where '<correct title>'` reports a different same-prefix Jellyfin series, or a parent with zero episodes.
- Jellyfin's wrong item points to the exact Sonarr path.
- The Sonarr folder is yearless, such as `/data/media/tv/Title`, making stale identity reuse plausible.
- Jellyfin's current provider IDs belong to the wrong series.

Do not trust title-substring success from `arr where` or `arr jellyfin refresh --wait`: `Title of Somewhere` may satisfy a wait for `Title`. Verify exact title, year, provider IDs, path, Jellyfin item ID, and recursive episode count.

## Repair

When the folder path itself is colliding with a stale Jellyfin identity, give it an unambiguous `Title (Year)` path through Sonarr. Never move the files directly behind Sonarr's back.

1. Confirm the destination folder does not already exist or contain unrelated media.
2. Fetch the complete Sonarr series object from `/api/v3/series/{id}`.
3. Change only its `path` to `/data/media/tv/Title (Year)`.
4. PUT the complete object to `/api/v3/series/{id}?moveFiles=true`.
5. Verify Sonarr still reports the same episode-file count and now reports the new path.
6. Trigger a Jellyfin library refresh.
7. Find the newly created exact Jellyfin series and record its item ID.
8. Poll child episodes using that exact item ID until the recursive episode count equals Sonarr's on-disk count.
9. Confirm the stale/wrong Jellyfin item no longer owns the new path.

## Why this path is preferable

Remote-search apply can correct metadata while retaining the path, and remains the smallest fix for a pure provider mismatch. But when a reusable yearless folder is the collision source, an arr-managed move to `Title (Year)` removes the ambiguity at the source and prevents the stale identity from being reattached on later scans.

## Completion criteria

Do not report the title ready merely because its Series parent exists. Completion requires all of:

- exact title and production year;
- expected Sonarr/Jellyfin path;
- correct provider identity;
- Jellyfin episode count equal to Sonarr's imported count;
- a working deep link to the exact Jellyfin item.
