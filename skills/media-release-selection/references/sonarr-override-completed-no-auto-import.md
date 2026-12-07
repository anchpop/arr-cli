# Sonarr override grab that completes but does not auto-import

Use this when an exact episode release is available but rejected by profile limits, the user explicitly approves an override, and the download later disappears from Sonarr's queue without increasing episode coverage.

## Select and push one exact release

1. Identify the exact missing episode and its numeric episode ID:
   ```bash
   arr sonarr episodes <series-id> --missing --monitored
   ```
   Also inspect unmonitored missing episodes when the series-level status and disk count disagree.
2. List candidates with `arr sonarr releases <series-id> --season N --timeout 300`.
3. Prefer a single-episode release over a season pack when only one or two gaps need repair. Pick the strongest sensible source/codec among the available candidates.
4. Preview the exact push:
   ```bash
   arr sonarr grab <series-id> --episode <episode-id> \
     --override --match '<unique release substring>' --dry-run
   ```
5. Require exactly one proposed release, then run the same command without `--dry-run`. Add `--requester <discord-id>` when the download belongs to a requester.

## Do not equate `pushed` or SAB `Completed` with imported

Verify all layers:

```bash
arr where '<series>'
arr sonarr queue
arr sonarr history <series-id>
arr sab history '<release substring>'
```

A specific failure mode is:

- override push reports success;
- SAB reports `Completed`;
- Sonarr queue is empty;
- Sonarr history has `grabbed` but no later `downloadFolderImported`;
- coverage remains unchanged.

This is especially likely for an explicitly forced release targeting an unmonitored episode or a release rejected by normal profile rules. Do not push it again: the payload already exists.

## Recover with an explicit manual import

Get the completed payload's `storage` path from SAB history (CLI output may abbreviate it, so use the SAB API when necessary). Then dry-run an exact, one-file import:

```bash
arr sonarr import '<completed-release-folder>' \
  --series <series-id> --match '<SxxExx token>' --season N \
  --map se --mode move --dry-run
```

Review the mapping. It must show exactly the intended file and episode. Then rerun without `--dry-run` and wait for the returned command ID:

```bash
arr sonarr wait <command-id> --timeout 180
```

## Final verification

1. `arr where '<series>'` must show complete on-disk coverage.
2. Trigger a Jellyfin refresh if needed.
3. Verify Jellyfin's episode count reaches Sonarr's count. `arr jellyfin refresh --wait` only proves the Series object is visible and can return before its child episodes finish scanning, so poll the episode count briefly.
4. Do not report completion until both Sonarr and Jellyfin show the imported episode(s).
