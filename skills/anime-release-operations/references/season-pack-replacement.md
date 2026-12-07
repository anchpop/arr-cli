# Season-pack replacement: direct Prowlarr grab into Sonarr Anime

This reference captures the durable workflow for replacing an inferior anime season pack with a hand-picked Prowlarr result.

## 1. Inspect candidates

Use `arr sonarr-anime releases '<title>' --season N --timeout 600` when responsive. If the Sonarr search is occupied by long-running commands, search Prowlarr directly instead. Compare title, source, codec, batch scope, audio/subtitle markers, size, and seeders.

A direct Prowlarr query remains useful when Sonarr's interactive release endpoint times out behind long `SeriesSearch` / `SeasonSearch` jobs:

```bash
curl -fsS --max-time 180 \
  -H "X-Api-Key: $PROWLARR_API_KEY" \
  --get 'http://localhost:9696/api/v1/search' \
  --data-urlencode 'query=<title> Season N' \
  --data-urlencode 'type=search' \
  --data-urlencode 'categories=5000'
```

Search explicitly for `Batch`, `Complete`, season tokens, and full episode ranges before settling for a partial pack. Automatic scoring can select a high-bitrate `E01-E12` release while a complete 24-episode dual-audio batch is available. A smaller well-seeded HEVC Blu-ray encode may be operationally better than a 100+ GiB remux when both satisfy the request.

Dry-run until the match is unique:

```bash
arr prowlarr grab '<title> Season N' \
  --indexer 'Nyaa.si' \
  --match '<distinct release token>' \
  --dry-run
```

Then rerun without `--dry-run`.

## 2. Verify and repair the client category

A successful direct grab may land in qBittorrent's generic `sonarr` category. Sonarr Anime will not track/import it there.

Inspect matching torrents through the authenticated qBittorrent API or UI. Relevant API calls:

```text
GET  /api/v2/torrents/info?filter=all
POST /api/v2/torrents/setCategory
     hashes=<torrent hash>&category=<anime category>
```

Use the actual category configured for the anime instance (currently `sonarr-anime` on this server). After changing it, wait for the release to appear in Sonarr Anime's queue.

Direct Usenet grabs can have the same problem in SABnzbd. Inspect the queue, identify the exact `nzo_id`, and change its category with the **top-level** API mode:

```bash
curl -fsS --get 'http://localhost:8085/api' \
  --data-urlencode 'mode=queue' \
  --data-urlencode 'output=json' \
  --data-urlencode "apikey=$SABNZBD_API_KEY"

curl -fsS --get 'http://localhost:8085/api' \
  --data-urlencode 'mode=change_cat' \
  --data-urlencode 'value=<nzo_id>' \
  --data-urlencode 'value2=sonarr-anime' \
  --data-urlencode 'output=json' \
  --data-urlencode "apikey=$SABNZBD_API_KEY"
```

Do **not** use `mode=queue&name=change_cat`; SABnzbd can return ordinary queue JSON without changing anything. Read the job back and verify `cat=sonarr-anime`.

## 3. Count downloads correctly

Sonarr's queue API can return one record per mapped episode. Group by `downloadId` to identify underlying jobs:

```bash
curl -fsS -H "X-Api-Key: $SONARR_ANIME_API_KEY" \
  'http://localhost:8990/api/v3/queue?page=1&pageSize=200&includeUnknownSeriesItems=true' \
| jq '.records | group_by(.downloadId) | map({downloadId: .[0].downloadId, rows: length, title: .[0].title, size: .[0].size, sizeleft: .[0].sizeleft})'
```

Filter by `seriesId` before grouping when the queue is busy.

## 4. Remove the old release only after handoff

Once the replacement is visible in both qBittorrent and Sonarr Anime:

1. Select any one queue-row `id` belonging to the old `downloadId`.
2. Remove the old release and blocklist it:

   ```bash
   arr sonarr-anime queue-rm <queue-row-id> --blocklist --yes
   ```

Do not add `--research` when the replacement is already downloading.

For an accidental duplicate of the **same wanted release**, remove the less-progressed copy **without** blocklisting:

```bash
arr sonarr-anime queue-rm <duplicate-row-id> --yes
```

Blocklisting a duplicate can poison selection of the retained wanted release.

## 5. Verify outcome

- Query qBittorrent for category, state, progress, seed count, and size.
- Query Sonarr Anime and group by `downloadId` again.
- Confirm the old job is gone and exactly one intended replacement remains.
- Keep requester and `require-subs-*` / `require-audio-*` tags intact; final stream verification still happens after import.

## Search-overlap pitfall

`SeriesSearch` and `SeasonSearch` may run concurrently and grab the same batch more than once. Sonarr may reject cancellation of an already-started command. If so, let it finish, deduplicate by `downloadId`, and avoid launching further automatic searches while the hand-picked replacement is in flight.