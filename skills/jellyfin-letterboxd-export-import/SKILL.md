---
name: jellyfin-letterboxd-export-import
description: Import a trusted user's Letterboxd export zip into the custom Jellyfin Letterboxd plugin cache and verify it survives RSS sync. Use when a user uploads a Letterboxd data export zip or asks about the Letterboxd/Jellyfin backfill protocol.
---

# Jellyfin Letterboxd Export Import

Use this when someone uploads a Letterboxd data export zip for the custom Jellyfin Letterboxd plugin on Andre's media server.

## Why exports matter

- Letterboxd RSS only exposes recent activity, usually around ~50 film entries.
- Full historical backfills should use user-provided Letterboxd export zips whenever possible.
- The importer parses `watched.csv`, `diary.csv`, `ratings.csv`, `reviews.csv`, and optionally `likes/films.csv`, then merges them into the live plugin cache.
- Do **not** conflate these states:
  - export received but not inspected,
  - backfill data generated but not installed,
  - live Jellyfin cache updated and verified.

## Known identity mappings

Use these exact `--user` tuples when importing exports:

- Alex: `Alex:alexandriasage:alexandria:162299305300852737`
- Nick: `Nick:MrDwarfyDwarf:Nick:146370567732199424`
- Ivy: `Ivy:ivesamarch:ivesamarch:360034134913187842`
- Zia: `Zia:zzzia::`
- Quincy: `Quincy:quincymanson::628726861257637936`
- Greg: `Greg:greg7mdp:gregp:286614389061058561`

Danny's Letterboxd username is not known yet; ask before importing for Danny.

## Registering Letterboxd users before an export arrives

When Andre provides or confirms a trusted user's Letterboxd username/profile, register that user in the live Jellyfin Letterboxd plugin configuration immediately; do not wait for the full export zip. Registration enables RSS/recent activity sync now, while the export import later provides full history.

1. Fetch the current full plugin config:

   ```bash
   curl -fsS -H "X-Emby-Token: $JELLYFIN_API_KEY" \
     http://localhost:8096/Plugins/b7e3f1a2-4c6d-4e8a-9f01-2a3b4c5d6e7f/Configuration > /tmp/letterboxd_plugin_config.json
   ```

2. Upsert the user in `.Users[]` with `DisplayName`, `JellyfinUserName`, `DiscordUserId`, `LetterboxdUsername`, and `Enabled=true`. POST the **full** config back; do not hand-edit Jellyfin XML files.

3. Trigger and verify sync:

   ```bash
   curl -fsS -X POST -H "X-Emby-Token: $JELLYFIN_API_KEY" http://localhost:8096/Letterboxd/Sync
   curl -fsS -H "X-Emby-Token: $JELLYFIN_API_KEY" http://localhost:8096/Letterboxd/Users \
     | jq -r '.[] | [.DisplayName, .LetterboxdUsername, .JellyfinUserName, .DiscordUserId, (.Entries|length)] | @tsv'
   ```

4. Report registration separately from historical import. A user can be registered with `0` cached entries if RSS exposes nothing; that is still correct and means the full-history import is blocked on receiving the export zip.

## Protocol when an export zip arrives

1. **Locate the zip.** The message it came with names its path (`[attached: …]`). Attachments are
   copied to the bot's inbox in the workdir:

   ```bash
   /data/hermes/inbox/$PLURALBOT_BOT/<message id>/letterboxd-<username>-*.zip
   ```

   Use file/search tools; do not ask the user to paste zip contents.

2. **Inspect the archive** before importing:

   ```bash
   unzip -l '<zip>' | sed -n '1,120p'
   ```

   Verify expected files exist:

   - `profile.csv`
   - `watched.csv`
   - `diary.csv`
   - `ratings.csv`
   - `reviews.csv`
   - optionally `likes/films.csv`

3. **Back up the live cache** before writing:

   ```bash
   cp /data/.nixflix/jellyfin/plugins/Jellyfin.Plugin.Letterboxd/letterboxd-cache.json \
     /data/.nixflix/jellyfin/plugins/Jellyfin.Plugin.Letterboxd/letterboxd-cache.json.bak.$(date -u +%Y%m%dT%H%M%SZ)
   ```

   Preserve and report the backup path.

4. **Run the importer** from the plugin repo. Example for Alex:

   ```bash
   cd /data/hermes/hermes-plugins/jellyfin-letterboxd
   nix shell nixpkgs#python3 nixpkgs#python3Packages.requests nixpkgs#python3Packages.beautifulsoup4 --command \
     python scripts/import_letterboxd_export.py '<zip>' \
       --user 'Alex:alexandriasage:alexandria:162299305300852737' \
       --merge-cache /data/.nixflix/jellyfin/plugins/Jellyfin.Plugin.Letterboxd/letterboxd-cache.json
   ```

   For another user, replace the tuple with `DisplayName:letterboxdUsername:jellyfinUserName:discordUserId`.

5. **Trigger plugin sync and Jellyfin refresh**. Keep API keys out of chat.

   ```bash
   curl -fsS -X POST -H "X-Emby-Token: $JELLYFIN_API_KEY" \
     http://localhost:8096/Letterboxd/Sync

   curl -fsS -X POST \
     "http://localhost:8096/Library/Refresh?api_key=$JELLYFIN_API_KEY"
   ```

6. **Verify live state**:

   ```bash
   curl -fsS -H "X-Emby-Token: $JELLYFIN_API_KEY" \
     http://localhost:8096/Letterboxd/Users | jq '.[] | {displayName, letterboxdUsername, count:(.entries|length)}'
   ```

   Also verify at least one known imported title:

   ```bash
   curl -fsS -H "X-Emby-Token: $JELLYFIN_API_KEY" \
     http://localhost:8096/Letterboxd/Film/<tmdbId> | jq '.[] | select(.letterboxdUsername=="<username>")'
   ```

   Run `/Letterboxd/Sync` again or inspect its result to confirm RSS merge preserves imported history instead of collapsing to RSS-only.

7. **Report clearly**:

   - whether live cache was updated and verified,
   - parsed unique film count,
   - TMDb-resolved count,
   - likes/reviews count if available,
   - cache backup path,
   - any failures or rows without TMDb IDs.

## Pitfalls

- When running `scripts/import_letterboxd_export.py` in a Nix environment, ensure the Python interpreter actually has `requests` and `beautifulsoup4`. If `nix shell nixpkgs#python3 nixpkgs#python3Packages.requests ...` still yields `ModuleNotFoundError: requests`, use:

  ```bash
  nix-shell -p 'python3.withPackages (ps: [ ps.requests ps.beautifulsoup4 ])' unzip --run \
    "python scripts/import_letterboxd_export.py '<zip>' --user '<DisplayName:letterboxd:jellyfin:discord>' --merge-cache /data/.nixflix/jellyfin/plugins/Jellyfin.Plugin.Letterboxd/letterboxd-cache.json"
  ```

- Verify both `/Letterboxd/Users` and at least one `/Letterboxd/Film/<tmdbId>` entry after sync. The film endpoint may have `DisplayName` null while `LetterboxdUsername`, title/rating/review fields are present; treat username + film data as the reliable verification handle.
- `media-server-operations` references may be regenerated by Nix rebuilds; keep this protocol in this Hermes-owned skill.
- Do not hand-edit Jellyfin plugin XML config files. If plugin config must change, use Jellyfin plugin configuration APIs and POST the full config.
- Registering a Letterboxd username in plugin config is not the same as importing the export. Be explicit in reports: "registered for RSS sync" vs "live cache backfilled from export and verified."
- Plugin API JSON uses C# property casing (`DisplayName`, `LetterboxdUsername`, `Entries`), not lower camel-case. Use those keys when verifying counts with `jq`.
- Export CSVs can use different Letterboxd short URLs for the same movie across files; merge by title+year first, then TMDb where available.
- RSS sync must merge with existing/backfilled cache, not replace it wholesale.
- If write access fails, say backfill data was generated but not installed; do not claim Jellyfin was updated.
