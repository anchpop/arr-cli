# Sonarr same-title mixed-season repair

Use when an ambiguous series title has produced a stale Jellyfin identity, a patchwork of episode releases, or uncertainty about actual episode contents and language.

## Failure pattern

A show can look complete in Sonarr while several independent problems coexist:

- a yearless folder is inherited by the wrong same-prefix Jellyfin series;
- `arr jellyfin refresh --wait '<title>'` matches that wrong series by substring;
- per-episode grabs come from mixed release groups and language variants;
- an English stream exists but a foreign stream is marked default;
- existing files cause readiness checks to pass while a corrective season pack is still downloading.

The key mistake is treating filenames, counts, or “English present” as end-to-end verification.

## Evidence-first workflow

1. Record Sonarr title, year, IDs, path, files, history, and track layout.
2. Query Jellyfin for the exact item and verify title, year, provider IDs, path, and child count—not a substring search result.
3. Sample two frames per episode (for example, 5 and 20 minutes) into a contact sheet.
4. Extract English subtitle dialogue around the same points. Character names and story-specific terms provide semantic evidence even when a screenshot has no recognizable lead actor.
5. Classify each episode as correct, wrong, or uncertain. Do not overwrite evidence before this classification.

## Coherent replacement

When user confidence is already damaged or the patchwork remains uncertain, choose one reputable full-season release with the exact title and year. Prefer a source/group with explicit English audio, such as an English AMZN/Showtime WEB-DL. Use an exact dry-run match and refine it until only one logical candidate appears; the base posting and `-xpost` variant can both match the same substring.

If using direct SAB:

- verify exactly one SAB job and its Sonarr category;
- monitor that specific job rather than generic title readiness;
- require a new import-history event or changed file identities/mtimes;
- if auto-import rejects it as “not an upgrade,” inspect and manually import only after verifying the replacement is correct.

## Post-import acceptance

Accept the repair only when all are true:

- all regular-season episode payloads semantically match the requested show;
- episode mapping and durations are plausible;
- every episode has English audio;
- English is marked default where multiple audio tracks exist;
- Jellyfin exact provider IDs/path are correct and all episode children point at the replacement files.

If only the default disposition is wrong, preserve the verified payload and perform a stream-copy remux to set English default; do not spend bandwidth replacing correct video merely to change a flag.
