# Radarr subtitle-harvest and bulk subtitle hunts

Use subtitle harvesting when the managed movie file is good but lacks a requested subtitle language and Bazarr cannot supply a sidecar. The harvest path mines subtitles from a temporary release without asking Radarr to replace the movie.

## Command roles

- `arr radarr subtitle-harvest <id|query> --subs LANG` ranks candidates using release-name evidence.
- Add `--grab --match '<unique substring>'` to queue one exact candidate in SAB's `subs-harvest` category.
- `--fallback 'candidate 2 || candidate 3'` registers ordered alternatives.
- `arr radarr subtitle-harvest --collect` processes finished payloads, probes streams/files/text-script evidence, extracts matching sidecars, records failures, deletes expendable payloads, and advances registered fallbacks.
- `arr radarr subtitle-harvest --status` reports harvest state.
- `--col` is not a command flag; when the user's abbreviation clearly means collection, use `--collect`.

## Safety and verification

1. Keep the existing Radarr-managed movie intact during harvesting.
2. Treat release names as ranking hints only. Success requires the requested language in the payload and the resulting sidecar on disk.
3. Ensure sidecars are Jellyfin-readable (`0644` or `0664`).
4. Let `--collect` own `subs-harvest` payload cleanup; do not use global Radarr stuck cleanup for them.
5. A completed payload without the requested language is a failed attempt, not a successful subtitle repair.
6. Never retry a candidate already recorded as failed.

## Bounded collection polling

When harvest downloads span several hours:

1. Run `--collect` once immediately and verify the result.
2. Schedule a deterministic script-only poll every two hours for roughly one day.
3. Append timestamp, exit code, and output to a durable log.
4. Emit no stdout on successful routine passes; emit one concise alert only on nonzero failure.
5. Use a finite repeat count. Immediate + 11 future runs gives 12 passes over about 22 hours; schedule 12 future runs only when the exact 24-hour boundary matters.

## Bulk-hunt sequencing

Separate initial acquisition from recurring audit cadence:

- If the user asks to start every title now, queue/register one viable initial candidate for every unresolved title in the first pass. Do not let a five-item audit batch stretch acquisition over weeks.
- The slower recurring job should inspect the whole manifest, collect completed payloads, retry failures/no-candidate entries, and verify disk evidence.
- If only the current known-noncompliant release exists, report `no_candidate`; re-downloading it is not progress.
- Persist exact Radarr identity, requested language, attempted release titles, active job, and disk-verification evidence.

## Coordination with replacement cleanup

Every automation touching the same movie must share one acceptance predicate: the requested subtitle language is present on disk. Mere Jellyfin presence or download completion is insufficient.

- The harvest collector owns `subs-harvest` payloads.
- Requirement-aware Radarr cleanup owns import-blocked replacement rows.
- Neither should cancel an actively progressing job from the other path.
- Before removing a completed replacement as “already imported,” probe it. If it contains the requested subtitle, import or extract it instead of discarding it because a movie already exists in Jellyfin.
