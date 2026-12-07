---
name: anime-release-operations
description: "Acquire, compare, replace, deduplicate, and verify anime season/episode releases across Sonarr Anime, Prowlarr, qBittorrent, SABnzbd, and Jellyfin. Use when anime searches are slow, a season pack is oversized/stalled/wrong, direct Prowlarr grabs bypass Sonarr, overlapping searches create duplicates, or anime numbering/import tracking needs verification. Complements the general media-server-operations skill with anime-specific release handling."
version: 1.1.0
author: Hermes Agent
license: MIT
metadata:
  hermes:
    tags: [anime, sonarr-anime, prowlarr, qbittorrent, release-selection, season-pack]
    related_skills: [media-server-operations]
---

# Anime Release Operations

Use this skill for anime-specific acquisition and replacement work. Continue to use `media-server-operations` for general queue, subtitle, requester-notification, and library policy.

## Principles

- Prefer title-first `arr` commands, but target `sonarr-anime` explicitly when changing queue state or tags.
- Report per-season coverage; missing specials do not make the main show incomplete.
- Release names and actual stream probes are stronger evidence than Sonarr's language labels.
- Legacy AVI fansubs may burn English text into video and expose no subtitle stream. If `coverage --tracks` reports zero subs for such a release, inspect actual dialogue frames from every dialogue-bearing episode (including DVD bonuses) before rejecting it. Report burned-in subs explicitly; preserve language requirement tags, but warn that stream-only notifier checks can falsely flag them. Do not fabricate sidecar tracks to satisfy the check.
- `jellyfin refresh --wait <title>` can return early on a same-name book. Verify the exact Series type, library path, provider IDs, and each episode's season/index mapping before claiming the anime is available.
- Big files are acceptable, but raw discs are not importable. A smaller healthy encode can be a better operational choice than a huge remux when both meet the user's quality needs.
- Never claim a replacement worked from a grab command alone. Verify the download client, category, Sonarr queue tracking, and actual progress.
- Sonarr completeness does not prove Jellyfin episode ordering is correct. When anime provider orders disagree or Jellyfin creates **Season Unknown**, compare Sonarr's `episodeNumber` and `absoluteEpisodeNumber` to Jellyfin's path/index mapping before renaming anything. Prefer minimal same-basename NFO sidecars over video renames when the two systems require different numbering schemes.

## Search strategy

1. Start with `arr where '<title>'` and preserve requester / language-verification tags. For dub requests, treat `--require-audio eng` as a ready-time verification requirement, not proof that automatic selection excludes Japanese-only releases. Inspect candidate track descriptions before grabbing, then verify English audio across every imported episode with `arr sonarr-anime coverage '<title>' --tracks`. Report dubbed episode coverage separately from total disk coverage.
2. Prefer a season search when the need is season-scoped. Avoid launching overlapping `SeriesSearch` and `SeasonSearch` jobs unless necessary; they can select the same release twice. A command lingering at `Processing release N/N` is not by itself a failed search: inspect `arr sonarr-anime searches <id>` and the current queue before intervening, and recheck immediately before a manual grab because the original search may finish meanwhile. Do not repeatedly call `grab` merely to wait on the same running command.
3. If Sonarr's release query times out while an automatic search is running, first re-read `arr where '<title>'` and `arr sonarr-anime searches <id>`: the background search may have grabbed a pack while the foreground query was waiting. A release-list timeout does not prove that no usable release exists. Only if the fresh state still needs investigation, search Prowlarr directly and compare candidates by:
   - source and resolution;
   - codec and importability;
   - dual-audio / subtitle claims;
   - batch completeness and numbering style;
   - size, seeders, and current client health.
4. Before accepting a partial pack such as `E01-E12`, explicitly search for complete-season alternatives using `Batch`, `Complete`, `S01`, and full episode-range tokens. Automatic scoring may prefer a larger partial FLAC pack while overlooking a smaller complete dual-audio Blu-ray batch. If the partial pack has already imported, keep those managed files and let the complete batch fill missing episodes; do not delete good episodes just to make the pack uniform.
5. When the requester names a codec, fansub script, or subtitle group—and especially when the recommendation may be old—add the canonical series with `--no-search` first. This prevents an automatic search from grabbing an explicitly unwanted release while you investigate.
6. If Sonarr/Prowlarr's broad release output hides the candidate, query Nyaa's RSS endpoint with narrow independent terms such as `<title> AV1`, `<title> Opus`, and `<title> <group>`. Inspect the candidate detail page's track table for actual codec, language, subtitle title, and default disposition. Presence of a desired subtitle is not the same as it being enabled by default.
7. Dry-run a direct grab with a unique full-title token. Refuse broad matches that would grab multiple releases.
8. Use `arr --help` for syntax discovery, not `arr prowlarr grab --help`: the latter can treat `--help` as a search query and enter grab selection rather than showing help.
9. For multi-season batches, validate the client's complete file inventory against Sonarr's season/episode table, including finale specials and individual OVAs. A pack named `S01-04` may appear as only S1 queue rows even when all seasons are present; count distinct download IDs and verify all seasons again after import. If a newly added, correctly categorized job is absent from the queue, `arr sonarr-anime raw POST /command '{"name":"RefreshMonitoredDownloads"}'` refreshes tracking without launching another release search.

**Sensitive-output pitfall:** `arr prowlarr search --json` can expose API keys inside localhost `downloadUrl` fields. Reduce JSON to safe fields before printing or retaining it; never paste the raw result into reports or references.

See `references/source-track-targeting.md` for the full codec/fansub/default-track selection workflow.

## Direct-grab handoff

A direct Prowlarr grab bypasses normal Sonarr selection and may use a generic download-client category. The CLI's successful `qbit+` / `sab+` message proves only that the client accepted the job; it does not prove Sonarr Anime can see it. For every direct anime grab:

1. Verify the exact torrent/NZB exists in the download client.
2. Confirm its category is the anime instance's configured category, not the main Sonarr category. Check both qBittorrent and SABnzbd; direct grabs can miscategorize either protocol.
3. Correct the category if needed. For SABnzbd, category changes use top-level `mode=change_cat`, not `mode=queue&name=change_cat`.
4. Wait until `sonarr-anime` shows the replacement in its queue (or, for a direct SAB job, at minimum verify the corrected category and confirm it appears in the cross-client pipeline view).
5. Only then remove or blocklist the inferior old release.

This ordering avoids deleting the only tracked copy after a superficially successful direct grab.

### Direct SAB post-processing and import handoff

A direct SAB grab of an anime batch that Sonarr labels `Unable to parse release` may download successfully but never appear in Sonarr's queue. Treat download, post-processing, import, and language verification as separate gates:

1. Check the matching SAB slot's `cat`, `status`, percentage, and remaining bytes. A vanished queue slot is not completion by itself; it may have moved to SAB history for verification, repair, or unpacking.
2. Poll the matching SAB history item until terminal `Completed` or `Failed`. Large multi-episode batches can remain in `Verifying` for many minutes because PAR2 checks and repairs run per file. Do not call the title ready during this phase.
3. After `Completed`, re-check `arr where '<title>'`, the anime queue, history, and disk coverage. If the release still is not tracked/imported, locate its completed folder and use `arr sonarr-anime import <folder> --series <id> --match '<distinct token>' --map abs --dry-run` (or `--map se` when filenames clearly use season/episode numbering). Review every mapping before the real import.
4. Verify all expected aired episodes landed in coverage, Jellyfin sees the series, and `arr sonarr-anime coverage '<title>' --tracks` confirms the requested audio/subtitle languages from actual streams or sidecars.
5. Only then report that all episodes are ready. Before then, report the precise state: queued, downloading, verifying/repairing, awaiting import, or partially imported.

Requester and `require-audio-*` / `require-subs-*` tags are useful but do not replace these checks when a direct grab bypasses Sonarr parsing. A quiet `arr ... watch --until in-jellyfin --verify-audio ... --verify-subs ... --once` job is appropriate for asynchronous follow-up, but it must not be used as evidence that the current import already succeeded.

**Security pitfall:** SAB history records can embed Prowlarr download URLs containing API keys. Query only selected safe fields with `jq` (for example `name,status,category,storage,fail_message,nzo_id`) and never paste or persist a full raw history record.

## Queue interpretation and deduplication

For progress questions, start with a fresh `arr where '<title>'` rather than another release search. Report the precise gate: searching, grabbed/queued, transferring, post-processing, imported, or visible in Jellyfin. No queued release means only that nothing has been grabbed yet—not that no valid candidates were found. Quote a download ETA only when current client/pipeline output supplies one, mark it approximate, and keep import/processing time separate. A `0% downloading` row proves a tracked job exists, not healthy transfer speed; inspect client progress before promising it is moving normally.

If the requester says they submitted a website request but `where` reports none, cross-check `arr seerr requests '<title>'` before concluding it is absent. A failed Seerr request may coexist with a healthy direct Sonarr download; report those states separately rather than treating the stale website failure as a download failure.

Sonarr can expose one queue row per mapped episode for a single season pack. Group by `downloadId`; do not interpret 24 rows as 24 downloads. Repeated identical pack ETAs belong to the underlying job; report that ETA once, not as separate episode downloads or a summed duration.

When overlapping searches grab the same pack twice:

- retain the healthy/progressed copy;
- remove the fresh duplicate without blocklisting, because the retained release is still wanted;
- one mapped queue-row ID is sufficient to remove the underlying client job.

For completed releases whose episodes are already on disk, preview `arr sonarr-anime stuck --fix` and verify the warned episodes with `arr coverage '<title>'` before applying. `--fix --yes` may clear the first mapped row and then stop on `DELETE /queue/<id> -> 404`: Sonarr removed sibling per-episode rows while the CLI was walking an older snapshot, so the 404 can mean convergence rather than failure. Re-read current state before retrying. If satisfied rows remain, preserve the payload and clear only fresh title matches with `arr sonarr-anime queue '<title>' --ids | xargs -r arr sonarr-anime queue-rm --keep-files --yes`. If the CLI path still cannot converge, use the live Sonarr queue only after coverage validation, restrict cleanup to the intended series with `status=completed` and `trackedDownloadStatus=warning`, and delete with `removeFromClient=false&blocklist=false`; a concurrent 404 is already gone. Treat fresh `stuck`, `queue`, and per-season coverage as authoritative—not the intermediate delete transcript. See `references/stale-duplicate-queue-records.md`.

When replacing a genuinely unwanted release, remove it with `--blocklist` after the replacement is tracked. Avoid `--research` when a hand-picked replacement is already downloading, or another overlapping search may create more duplicates.

### Selective recovery of partially imported packs

Before applying `stuck --fix --yes`, reject plans that map creditless openings/endings, samples, or other extras onto regular episodes, or replace already-managed files without a replacement request. For partial packs, inventory missing episode IDs and import only those files using exact-filename `--match`, reviewed `--map abs|se`, and `--mode copy` for torrent payloads. Recheck `hasFile` before each import so concurrent recovery cannot overwrite a newly satisfied episode. A pack-level warning mentioning samples does not make the actual episodes junk. See `references/manual-import-verification.md` for the selective-import recipe.

### Manual-import completion must be verified

Do not trust a `ManualImport` command's `completed` / `successful` result by itself: Sonarr can report `Manually imported N files` while every per-file transfer failed. After any force/manual import, require the expected results from `arr sonarr-anime files '<title>'`, per-season `arr status '<title>'`, and fresh `downloadFolderImported` history rows.

For `--mode move`, preflight the **source directory**, not only the files: Sonarr needs group write permission on the staging directory to rename/remove entries. A robust staging layout is `chgrp -R media <folder>`, directory mode `0775`, and media mode `0664`. A readable but non-writable source directory can produce a particularly dangerous false success: Sonarr may delete existing destination files, report `Manually imported N files`, leave every source file in place, and then show no files on disk.

If a torrent move-import fails because Sonarr cannot delete the source (`UnauthorizedAccessException` / `Permission denied`), either correct the staging directory's group/write mode and rerun the reviewed mapping, or retry with explicit `--mode copy` when making the source writable is undesirable. Afterward, verify source-vs-destination file presence in addition to Sonarr status, files, tracks, and history. Once all expected episodes are verified on disk, clear any stale import-blocked queue row without blocklisting; then re-run `stuck` and require zero relevant items. Do not blindly repeat `stuck --fix --yes`, which may retry the same failing move or replace files that already landed. See `references/manual-import-verification.md` and `references/manual-import-source-permissions-and-http-fallback.md`.

When the selected torrent is healthy in principle but the client's protected VPN path is unavailable, do not bypass the VPN. A reputable direct-HTTP mirror can be staged instead: require an exact episode inventory, verify every file's size and streams with `ffprobe`, rename to explicit absolute numbering, dry-run a 1:1 `--map abs` import, then import and verify Sonarr plus Jellyfin. The worked checklist is in `references/manual-import-source-permissions-and-http-fallback.md`.

## Verification checklist

Before reporting success:

- [ ] Intended season and episode range are clear.
- [ ] Replacement is present in qBittorrent/SABnzbd.
- [ ] Correct `sonarr-anime` category is set.
- [ ] Sonarr Anime tracks the download.
- [ ] Underlying jobs are counted by `downloadId`, with duplicates removed.
- [ ] Peers/progress or Usenet progress are real, not inferred only from stale Sonarr warnings.
- [ ] Requester and language-verification tags remain attached.
- [ ] Finished files are later verified for numbering, audio, subtitles, and—when requested—the intended default subtitle disposition/group.

## References

- `references/season-pack-replacement.md` — exact API/CLI patterns, queue grouping, category repair, and safe replacement order.
- `references/stale-duplicate-queue-records.md` — coverage-gated cleanup when one completed anime release leaves many stale per-episode warning rows.
- `references/manual-import-verification.md` — detect false-success ManualImport results, recover torrent move-permission failures with copy mode, and clear stale queue state safely.
- `references/manual-import-source-permissions-and-http-fallback.md` — preflight source-directory write permissions for move imports, detect destination-deletion false success, and use a fully verified direct-HTTP fallback without bypassing torrent VPN protections.
- `references/jellyfin-episode-order-nfo-reconciliation.md` — diagnose Sonarr/Jellyfin anime-order disagreements and repair Season Unknown or wrong titles with validated NFO sidecars.
