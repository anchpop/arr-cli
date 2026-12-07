# Stale local artwork after a Jellyfin identity collision

Use this when the media files and parent provider IDs are correct, but Jellyfin still shows another same-named title's poster, backdrop, episode titles, descriptions, or thumbnails.

## Failure mode

A wrong match can leave local images beside the media:

- `folder.jpg`, `backdrop.jpg`, `landscape.jpg`, `logo.png`
- `seasonNN-poster.jpg`
- episode `*-thumb.jpg` files

Jellyfin's local-image provider may continue to prefer them after a folder rename and ordinary library refresh. Replacing videos at the same normalized paths can preserve stale episode thumbnails too. Consequently, correct file counts, filenames, and even a correct parent provider ID do not prove the rendered library entry is fixed.

## Repair procedure

1. **Verify media identity independently.** Sample actual frames from every file and inspect embedded subtitle dialogue/credits when necessary. Do not infer semantic identity from filenames, release names, Sonarr mappings, or counts alone.
2. **Read back parent and children.** Query Jellyfin with `Fields=Path,ProviderIds,Overview,People`; inventory episode number, title, provider ID, overview, and path.
3. **Inspect local artwork with vision.** Open the poster/backdrop and suspicious episode thumbs. A stale same-title collision is often immediately visible.
4. **Quarantine stale image sidecars.** Move only image files under the affected media root to a timestamped directory beneath `/data/hermes/quarantine/`, preserving relative paths. Leave video and subtitle files untouched.
5. **Force full replacement.** Refresh the parent and every child explicitly:

   ```bash
   params='metadataRefreshMode=FullRefresh&imageRefreshMode=FullRefresh&replaceAllMetadata=true&replaceAllImages=true'
   curl -fsS -X POST -H "X-Emby-Token: $JELLYFIN_API_KEY" \
     "http://localhost:8096/Items/$item_id/Refresh?$params"
   ```

   Do not assume refreshing the parent corrected every episode.
6. **Poll exact terminal conditions.** Require exact title/year/provider IDs and a child count matching the owning arr's disk count. Avoid substring title matching.
7. **Verify what Jellyfin actually renders.** Download current images from `/Items/{id}/Images/Primary` and `/Items/{id}/Images/Backdrop`. Build a numbered contact sheet of every episode Primary image and inspect it. If Jellyfin writes images beside media, inspect the regenerated local files too.
8. **Report the layers separately.** State which of these were verified: video identity, audio language/default, episode coverage, title/overview/provider IDs, poster/backdrop, and every episode thumbnail.

## Import-race guard for replacement packs

A completed SAB job is not a completed Sonarr import. During multi-episode replacement, Sonarr can temporarily show 9/10 while history already contains one successful import. A watcher must wait for all of the following before READY:

- SAB no longer has the job;
- Sonarr has no active queue rows for it;
- disk coverage equals the expected aired count;
- `arr <svc> tracks '<show>'` lists every expected file and confirms required/default audio;
- Jellyfin's recursive child count equals disk coverage after refresh.

Never stop on the first `downloadFolderImported` event.

## False assurances to avoid

- `arr where` sees the item: proves visibility, not semantic correctness.
- Correct Sonarr filenames/titles: does not prove file contents.
- Correct Jellyfin parent provider ID: does not prove child metadata or images.
- A normal scan: may preserve local stale images.
- One sampled episode: does not validate a season pack.
