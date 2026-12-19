# Letterboxd Export Follow-up and Import Workflow

Use this when Andre asks whether a trusted user has provided a Letterboxd export, asks to send them the same instructions another person received, or asks to import the export into the Jellyfin Letterboxd plugin.

## Check before re-sending instructions

1. Check persistent/user memory for the person's Letterboxd username/profile.
2. Search past sessions for whether they already supplied a username or export.
3. Check for an export zip they already sent before asking again. In this conversation, it shows as an `[attached: daemon:<path>]` note on their message. In older Discord history (`pluralbot history`), look for a `.zip` filename on their message; it was saved under the bot's inbox on `daemon`, in a folder named after that message id. To search the inbox itself, run on `machine: "daemon"`, with `BOT` set to your bot's name:

```sh
find "/data/state/bots/$BOT/inbox" -maxdepth 2 -type f \
  \( -iname '*letterboxd*.zip' -o -iname '*<username>*' \) \
  -printf '%TY-%Tm-%Td %TH:%TM %p\n' | sort
```

If no export is present, send the export instructions; if an export is present, import first and only message if needed.

## DM instructions template

Send it as a reply message addressed to `dm:<discord_user_id>` (allowlisted users only) when a direct message is requested.

Template:

```text
Hey <Name> — Andre asked me to send you the Letterboxd export instructions so I can import your history into Jellyfin.

1. Go to: https://letterboxd.com/settings/data/
2. Log in if needed.
3. Open the Import & Export / Data settings page.
4. Click Export your data.
5. Letterboxd should generate/download a .zip file.
6. Send/upload that .zip to me here, and I’ll import it into the Jellyfin Letterboxd plugin for you.

The export is better than scraping because it should include your full history, not just the recent RSS feed.
```

If a quoting mistake sent a malformed DM, immediately send a short correction that clarifies the `.zip` step; do not pretend the original message was perfect.

## Import command pattern

The importer lives in the Jellyfin Letterboxd plugin repo, on box. Copy the zip there first (`pluralbot copy daemon:<path of the zip> box:/data/hermes/letterboxd/`), then run on `machine: "box"`:

```sh
cd /data/hermes/hermes-plugins/jellyfin-letterboxd
python scripts/import_letterboxd_export.py /data/hermes/letterboxd/<export.zip> \
  --user 'DisplayName:letterboxdUsername:jellyfinUserName:discordUserId' \
  --merge-cache /data/.nixflix/jellyfin/plugins/Jellyfin.Plugin.Letterboxd/letterboxd-cache.json
```

If the system Python lacks `requests`/`beautifulsoup4`, run the importer in the same Nix/Python environment used for the plugin backfill tooling rather than rewriting the workflow.

After import:

1. Trigger plugin sync: `POST /Letterboxd/Sync` with the local Jellyfin API key.
2. Verify `/Letterboxd/Users` shows the expected user and count.
3. Verify `/Letterboxd/Film/<tmdbId>` or `/Letterboxd/Search?query=<known title>` returns at least one imported entry.
4. Report clearly whether the live cache was updated and verified, or whether the task is blocked waiting on the user to upload the zip.

## Reporting pattern

Be explicit about the state:

- “No export uploaded yet; instructions sent; import is blocked until the zip arrives.”
- “Export found at `<path>`; imported N entries, M with TMDb IDs; sync preserved the import; verified via API.”

Do not claim import completion just because instructions were sent.