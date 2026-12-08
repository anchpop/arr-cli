---
name: notifier-events
description: What to do when the download-notifier wakes you with a webhook event (language-gap, download-failed, queue-stuck). Read this whenever a `webhook <name>` event arrives.
---

# Download-notifier webhook events

`arr-notifierd` (the download-notifier daemon, source `/data/arr/crates/arr-notifierd`)
POSTs these to beefbot. They arrive as `webhook <event>` events with the JSON body.
The requester's DM updates itself as things change, so these don't need a Discord
message from you. Reply with an empty `messages` list, or a short note in #bot when
you did something worth knowing about. Long fixes are good subagent work.

For a progress discrepancy, compare the active card with `arr where '<title>'`.
Sonarr repeats one pack’s byte counters and ETA on every mapped episode row;
count the `downloadId` once. A single pack's percentage is transferred bytes,
not episodes ready to watch. It can be corrected downward as the client learns
the total size. In an episode chart the headline counts watchable episodes;
a season-pack line underneath it shows the transfer percentage.

## language-gap

`{title, kind, inst, iid, gaps, files}`: the item is ready in Jellyfin but fails its
require-subs/require-audio check.

- Missing subs on main sonarr/radarr: `arr bazarr search --series/--movie <id>` (one
  kick was already sent at ready-time). If Bazarr still finds nothing, try alternate
  titles or a subbed release.
- Subs on sonarr-anime, or missing audio (a dub): find a dual-audio or subbed release
  (`arr {inst} releases {iid} --season N --audio <lang> --timeout 600`), then grab or
  import the best match, replacing files if needed.
- Verify with `arr {inst} tracks {iid}`. The notifier re-probes every few minutes for
  48h and updates the requester's DM ("🔎 … ✓") by itself, so there's no need to DM
  them or add a watch job.

## download-failed

`{title, kind, inst, iid, fails, last}`: repeated failed attempts.

- If the title no longer exists in `{inst}` at all, it was deleted on purpose after
  the alert was queued. Don't re-add it or grab anything.
- Otherwise `arr {inst} status` / `arr {inst} queue`. If an attempt is progressing,
  leave it alone.
- With nothing viable in flight: `arr {inst} history` (failure reasons),
  `arr {inst} releases {iid}` (candidates with reject reasons), `arr prowlarr search`
  (cross-indexer and torrents; grab auto-routes), `--via-sab` for NZBs the search
  cache misses. Blocklist dead releases as you go.
- If nothing viable exists anywhere, say so in #bot so the requester learns the title
  is currently unobtainable.

## queue-stuck

`{count, items}`: queue items stuck for over 15 minutes.

- `arr <svc> stuck` shows current state with reasons; some will have resolved by now.
- `arr <svc> stuck --fix` plans the safe repairs (dry run first, then `--yes`): maps
  import-blocked season packs and title mismatches, clears satisfied or stale
  records, flags junk (.exe/.scr/sample) releases for the blocklist.
- Genuinely dead releases: `queue-rm --blocklist` so the arr grabs an alternative.
  Unimportable-but-real content: force-import per the media-server-operations skill.
