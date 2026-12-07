# Verifying anime manual imports and recovering move-permission failures

## Failure pattern

A Sonarr `ManualImport` command can finish with `status=completed`, `result=successful`, and `Manually imported N files` even though every file transfer failed. The command summary describes attempted work; it is not proof that episode files reached the library.

For torrent payloads, a frequent cause is a move-import that can read/link the source but cannot delete it. Sonarr logs show:

- `ImportApprovedEpisodes|Couldn't import episode`
- `UnauthorizedAccessException`
- `IOException: Permission denied`
- a stack path through `TransferFilePatched(... move)`

Do not blocklist the release: the content is valid and the failure is local transfer semantics.

## Recovery recipe

1. Review the proposed episode mappings semantically: release identity, inner filenames, and Sonarr targets must agree.
2. Apply the normal repair only after that review.
3. Regardless of the command result, verify:

   ```bash
   arr sonarr-anime files '<title>'
   arr status '<title>'
   arr sonarr-anime history '<title>'
   ```

   Require the expected file count/coverage and fresh `downloadFolderImported` rows.
4. If files remain absent, inspect Sonarr's application log around the import command. When the error is inability to delete a torrent source, retry explicitly in copy mode:

   ```bash
   arr sonarr-anime import '<completed-folder>' \
     --series <id> --match '<distinct token>' --season <N> \
     --map se --mode copy --dry-run

   arr sonarr-anime import '<completed-folder>' \
     --series <id> --match '<distinct token>' --season <N> \
     --map se --mode copy
   ```

   Use `--map abs` instead when the release uses anime absolute numbering. Review every dry-run mapping.
5. Repeat files/status/history verification. Never infer success from the second command summary alone.
6. If coverage is now complete but the original queue warning remains, obtain its live queue ID and preview removal:

   ```bash
   arr sonarr-anime queue '<title>' --ids
   arr sonarr-anime queue-rm <id>
   ```

   Apply with `--yes` and **without `--blocklist`**, because the release was valid. Removing from the client is safe only after the copied library files and import history are verified; use `--keep-files` where preserving client payload is still required.
7. Finish by requiring `arr sonarr-anime stuck` to report zero relevant items and by rechecking per-season coverage. Mention absent unmonitored specials separately rather than calling the main season incomplete.

## Selective recovery when a season pack partially imported

1. Read `/episode?seriesId=<id>` and build the missing set from the intended season's `hasFile=false` rows. Preserve existing managed files, even when the pack offers a different resolution or audio mix; a queue-repair wake is not permission to replace them.
2. Inventory the completed pack's episode filenames. Match number and episode title to Sonarr targets; exclude creditless openings/endings, samples, and extras explicitly. A broad `stuck --fix` plan can parse an opening numbered `01` as episode 1, so syntactically plausible mappings are insufficient.
3. Avoid staging when the CLI can select the original files directly. For each missing episode, use its full basename as the substring selector:

   ```bash
   arr sonarr-anime import '<completed-folder>' --series <id> \
     --match '<exact episode basename>' --map abs --mode copy --dry-run
   ```

   Require exactly one intended mapping per command. Validate the complete selected set against the missing inventory before applying anything. Use `--map se` for season/episode filenames instead.
4. Immediately before each real import, re-read that episode's `hasFile`; skip it if another importer has filled it. Run the reviewed command without `--dry-run`. Copy mode preserves the original torrent payload for seeding.
5. Verify fresh coverage and actual streams with `arr coverage '<title>' --tracks`; then refresh Jellyfin. Report any pre-existing audio gap separately rather than replacing a good managed file merely to make the pack uniform.
6. Once every intended episode is verified present, clear the pack's stale queue state without blocklisting or removing the client payload. If the CLI cannot express that scope, select a live row by both exact `seriesId` and `downloadId`, then use `DELETE /queue/<id>?removeFromClient=false&blocklist=false&skipRedownload=true`. Re-read the queue: removing one row may clear all sibling episode rows for the same download. Require zero rows for that download before claiming cleanup succeeded.

## Guardrails

- Do not re-run `stuck --fix --yes` blindly after a false-success result; it may repeatedly attempt the same move or replace already imported files.
- A queue row remaining after a successful copy-import is stale state, not evidence that the files failed again.
- For active verification/repair in SAB or qBittorrent, leave the client job alone until it reaches a terminal state; queue rows may reappear during client polling.
