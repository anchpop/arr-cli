# Letterboxd registration without export zip

When a trusted user's Letterboxd username is known, register the user in the live Jellyfin Letterboxd plugin config even before the full export zip arrives. This enables RSS/recent-activity sync immediately, but it is not a full historical backfill.

## Key distinction

- **Registering a user**: add Letterboxd username/Jellyfin username/Discord ID to the plugin config and run `/Letterboxd/Sync`; this may produce a small recent RSS cache.
- **Importing a dump/export**: process the uploaded Letterboxd `.zip` with the importer and merge historical watched/ratings/reviews/likes into `letterboxd-cache.json`.

Report these separately. Do not tell the user a full import happened if only RSS registration/sync happened.

## Verification pattern

After registration/sync, verify users and entry counts:

```bash
curl -fsS -H "X-Emby-Token: $JELLYFIN_API_KEY" \
  http://localhost:8096/Letterboxd/Users \
  | jq -r '.[] | [.DisplayName, .LetterboxdUsername, .JellyfinUserName, .DiscordUserId, (.Entries|length)] | @tsv'
```

If a user has `0` or only a small number of entries, ask/wait for the Letterboxd export zip before claiming full-history import.

## Known mapping examples

- Alex: `Alex:alexandriasage:alexandria:162299305300852737`
- Ivy: `Ivy:ivesamarch:ivesamarch:360034134913187842`
- Quincy: `Quincy:quincymanson::628726861257637936`

Keep new durable Letterboxd procedures in this Hermes-owned skill, not in generated/regenerated media-server notes.
