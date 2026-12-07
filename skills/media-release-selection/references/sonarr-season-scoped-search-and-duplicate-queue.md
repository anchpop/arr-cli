# Sonarr season-scoped requests and duplicate downloader jobs

Use this when a requester wants one season of an existing series and other seasons are already complete.

## Safe sequence

1. Run `arr where '<show>'` and confirm the requested season is the only intended gap.
2. Monitor only that season using the title-first `monitor` command. Check `arr <svc> monitor --help` rather than guessing if the installed CLI's flags differ.
3. Start only a season-scoped search: `arr <svc> grab '<show>' --season N --requester <discordId>`.
4. Verify with both `arr where '<show>'` and `arr sab queue`.

## Why generic monitoring grabs are risky

A generic `arr <svc> grab <id> --monitor` may correctly monitor the missing season but queue a broad `SeriesSearch`. That broad search can grab upgrades for earlier seasons that are already complete. If a narrow season search is then launched concurrently, overlapping results can enqueue exact duplicate jobs.

For a one-season request, separate monitoring from searching and keep the search season-scoped.

## Reading queue output correctly

- Sonarr's queue is episode-oriented. One season-pack downloader job can appear as many identical Sonarr rows—one per mapped episode. This is not duplication.
- `arr sab queue` is the canonical unique-job view. Exact duplicate titles there are actual duplicate transfers.
- If exact duplicate SAB jobs exist, keep one and delete only the extra job by its `nzo_id`. Verify the downloader queue afterward. Sonarr may show stale duplicate queue rows until its next refresh.

## Recovery after an accidental broad search

1. Compare `arr <svc> queue '<show>'` with `arr sab queue`.
2. Remove only unwanted newly queued upgrades for seasons outside the request; do not alter existing library files.
3. Remove exact duplicate SAB jobs while retaining one copy of each intended release.
4. Re-run `arr sab queue` and `arr where '<show>'`. The final state should contain one downloader job per chosen episode or season pack and no jobs for seasons outside the request.
