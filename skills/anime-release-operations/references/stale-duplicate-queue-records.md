# Stale duplicate Sonarr Anime queue records

Use this when a completed anime release creates many `importPending` warning rows, but the mapped episodes may already be managed on disk.

## Safe sequence

1. Run `arr sonarr-anime stuck` to inspect the live warnings.
2. Run `arr coverage '<title>'` before clearing anything. Only classify a row as satisfied when the warned season/episodes are already on disk.
3. Preview `arr sonarr-anime stuck --fix`. A plan of `satisfied — already on disk; would clear stale queue record` is safe to apply.
4. Apply with `arr sonarr-anime stuck --fix --yes`.
5. If it stops on `DELETE /queue/<id> -> 404`, re-read `stuck` and the queue. Sonarr may have removed sibling per-episode rows while the CLI was walking an older snapshot; never keep retrying the obsolete ID.
6. Prefer clearing the freshly listed title IDs through `arr ... queue-rm --keep-files --yes`. If that path cannot converge, fetch the live Sonarr queue and delete only rows matching all of:
   - the intended series ID;
   - `status == completed`;
   - `trackedDownloadStatus == warning`;
   - coverage proves the warned episodes are already present.

   Use `removeFromClient=false&blocklist=false`. Treat a concurrent 404 as already gone. This clears bookkeeping without deleting payloads or poisoning a valid release in the blocklist.
7. Verify `arr sonarr-anime stuck` has no relevant rows and rerun coverage to ensure disk state is unchanged.

## Why it happens

Multi-episode and alternate-numbering anime downloads can expose one queue row per mapped episode, all backed by the same completed release. Once the files have imported under the intended mapping, the remaining warning rows are duplicate bookkeeping rather than dead releases.

## Do not overgeneralize

A completed client job is not enough evidence. If coverage is missing any warned episode, use the manual-import / anime-numbering workflow instead of stale-record cleanup.