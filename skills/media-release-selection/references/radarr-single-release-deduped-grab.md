# Radarr: grab one release when identical candidates appear on multiple indexers

## Trigger

`arr radarr releases <movie> ...` shows the same release title from multiple indexers, and the desired release is rejected only because an existing file has higher preference—for example, replacing a high-quality file that lacks required audio.

## Pitfall

`arr radarr grab <movie> --override --match '<release title>'` acts on **every matching candidate**, not one logical release. If two indexers carry the same title, it can queue duplicate downloads. Always run `--dry-run` and count the proposed pushes.

A generic `arr prowlarr grab` is not automatically a safe substitute. Its routing/category inference can be wrong for a movie; inspect the dry-run destination and category. If it says anything other than the Radarr category, do not push it directly to the client. A direct SAB job may download successfully but remain untracked by Radarr and therefore not auto-import.

## Safe procedure

1. Check for an already-active corrective grab before initiating another one. A notifier or webhook may have acted while the old library file still fails `tracks`:
   ```sh
   arr radarr queue '<movie title>'
   arr sab queue
   arr radarr history <movie-id>
   ```
2. Confirm the current file really fails the requirement:
   ```sh
   arr radarr tracks <movie-id>
   ```
3. List and vet candidates:
   ```sh
   arr radarr releases <movie-id> --audio <lang> --timeout 600
   ```
4. Preview the targeted override:
   ```sh
   arr radarr grab <movie-id> --override --match '<distinct substring>' --dry-run
   ```
5. If the preview shows exactly one push, run it normally.
6. If identical candidates from multiple indexers make the preview show multiple pushes, do **not** hand-roll repeated raw Radarr `POST /release` calls. Select one indexer explicitly through Prowlarr, dry-run it, and execute only when it resolves to one result:
   ```sh
   arr prowlarr grab '<exact release title>' --indexer '<indexer>' --dry-run
   arr prowlarr grab '<exact release title>' --indexer '<indexer>'
   ```
7. Verify convergence from both sides immediately:
   ```sh
   arr radarr queue '<movie title>'
   arr sab queue
   ```
   There should be one SAB job in category `radarr` and a corresponding Radarr queue row. `[DUPLICATE]` in Radarr is expected when intentionally replacing an existing movie file; confirm the client actually has only one matching job.
8. After import, verify actual streams:
   ```sh
   arr radarr tracks <movie-id>
   ```

## Recovery when a direct Prowlarr grab has the wrong SAB category

Direct Prowlarr-to-SAB routing can choose the wrong service category. If SAB has exactly one intended job but Radarr cannot see it, inspect the job's `cat` before deleting and redownloading it. While the job is active, SAB can correct the category in place:

```text
mode=change_cat&value=<NZO_ID>&value2=radarr
```

This is a top-level `mode=change_cat` API call. `mode=queue&name=change_cat...` only returns queue data and does not change the category.

Afterward, re-query SAB and verify `cat=radarr`, then rerun `arr radarr queue '<movie title>'`. Keep the job only if Radarr now tracks it; otherwise remove the untracked job before trying another path. Never leave two copies running.

## Reporting

For a large replacement still downloading, report that the corrective replacement is queued and final stream verification is pending import. Do not claim the language is fixed until `arr radarr tracks` sees the replacement file.