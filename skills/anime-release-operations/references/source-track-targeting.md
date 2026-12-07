# Targeting an anime release by codec and subtitle track

Use this when a requester names a specific encode, fansub script, or unwanted subtitle group, especially when the recommendation may be old.

## Workflow

1. Add the canonical series to `sonarr-anime` with `--no-search`, the requester tag, and any `--require-subs` requirement. This establishes identity and monitoring without allowing an automatic search to grab the explicitly unwanted release first.
2. Search Sonarr/Prowlarr for the codec, encoder, and subtitle group. If the ordinary release listing is very broad or the candidate is omitted, query Nyaa's RSS endpoint narrowly:
   `https://nyaa.si/?page=rss&q=<URL-ENCODED-QUERY>&c=1_2&f=0`
   Useful independent queries include `<title> AV1`, `<title> Opus`, and `<title> <fansub-group>`.
3. Open the candidate's Nyaa detail page and verify current swarm health, complete episode range, size, source, and its media-track table. The table can establish codec, audio language, subtitle titles, and which subtitle is marked default. Do not infer "Asenshi is enabled" merely because Asenshi appears somewhere in the description.
4. Prefer a release whose container already marks the requested subtitle track default and the unwanted track non-default. This avoids a later remux and makes the intended behavior work in Jellyfin immediately after import.
5. Dry-run an exact Sonarr override using a distinct full-title substring. Proceed only when exactly one logical release is selected; mirrored indexer results can otherwise duplicate the download.
6. Verify the torrent in qBittorrent by exact name/hash, including `category=sonarr-anime`, real progress, seeds, and content path. Sonarr saying "queued" while qBittorrent is fetching metadata is an intermediate state, not final transfer verification.
7. After import, verify the actual files with ffprobe/`arr ... tracks`; release-page metadata is strong selection evidence but not proof of the imported payload.

## Safe output handling

`arr prowlarr search --json` may include localhost `downloadUrl` values containing an API key. Parse and print only selected safe fields such as title, size, protocol, indexer, seeders, publish date, and GUID. Never paste or persist the full raw JSON result.

## Worked pattern

For a recommendation like “AV1/Opus, use Asenshi rather than Commie,” search codec and group names independently. A current candidate may advertise both subtitle groups; the decisive evidence is the track table showing Asenshi as the default and Commie as non-default, not the mere presence of either group.