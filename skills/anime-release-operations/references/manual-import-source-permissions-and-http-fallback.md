# Manual-import source permissions and direct-HTTP fallback

## Move-import permission preflight

A `--mode move` import needs more than readable media files. Sonarr must be able to rename/remove directory entries in the staging folder, so the **source directory must be writable by Sonarr's group**.

For a dedicated staging folder under `/data/downloads`:

```sh
chgrp -R media '<staging-folder>'
chmod 775 '<staging-folder>'
chmod 664 '<staging-folder>'/*.{mkv,mp4} 2>/dev/null || true
```

Then dry-run the exact mapping:

```sh
arr sonarr-anime import '<staging-folder>' \
  --series '<id-or-title>' --match '<distinct-prefix>' \
  --map abs --mode move --dry-run
```

A source folder such as `0775 hermes:hermes` is traversable but is not writable by a Sonarr process in group `media`. World-readable files alone are insufficient.

## False-success hazard

Do not trust only `ManualImport completed` / `Manually imported N files`. A move can report success after deleting existing destination files while leaving every source file behind.

Immediately check all relevant ground truths:

```sh
arr sonarr-anime seasons '<id-or-title>'
arr sonarr-anime files '<id-or-title>' --full
arr sonarr-anime tracks '<id-or-title>' --missing-audio eng
arr jellyfin has '<title>'
```

For move mode, also confirm the source files disappeared and destination files exist. If the source remains and Sonarr reports no files on disk, correct source-directory group/write permissions and rerun the already-reviewed import. Use `--mode copy` when making the source writable is undesirable.

## Direct-HTTP fallback when torrent transport is unavailable

If a vetted anime release is stalled because the torrent client's VPN/tunnel has no connectivity, do **not** disable the VPN or bind the client to the public interface. A reputable direct-HTTP mirror of the same release can be safer and faster; Internet Archive often exposes original files individually.

Workflow:

1. Query the provider's metadata/API and require an exact episode inventory.
2. Download into a dedicated staging folder with resumable requests and bounded parallelism.
3. Verify expected byte sizes and run `ffprobe` on every file for required audio/subtitle streams.
4. Rename to explicit absolute numbering, e.g. `Series - 001 - Title.mkv`.
5. Apply the move-import permission preflight above.
6. Dry-run `--map abs` and require exact 1:1 episode coverage.
7. Import in batches; verify Sonarr coverage/tracks and wait for Jellyfin's episode count to converge.

The durable lesson is the verified fallback path, not a claim that torrenting or a particular VPN is generally broken.