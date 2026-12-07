# Jellyfin “Recently Added” date repair

Use when newly imported media is visible and playable in Jellyfin but missing from **Recently Added**.

## Diagnosis

Query the item with `DateCreated`, then compare it with the media file timestamps:

```bash
curl -fsS -H "X-Emby-Token: $JELLYFIN_API_KEY" \
  'http://localhost:8096/Items?Recursive=true&SearchTerm=TITLE&IncludeItemTypes=Movie&Fields=Path,DateCreated,ProviderIds&Limit=20' \
  | jq '.Items[] | {Id,Name,ProductionYear,DateCreated,Path,ProviderIds}'

stat -c 'birth=%w\nmodified=%y\nchanged=%z' '/data/media/.../movie.mkv'
```

Jellyfin may derive `DateCreated` from the file's preserved modification time. A file imported today can therefore sort as though it were added months or years ago.

## Repair

Do not delete/re-import the item or alter media contents. Update only the main media file's mtime, then refresh that exact Jellyfin item:

```bash
touch '/data/media/.../movie.mkv'
curl -fsS -o /dev/null -w '%{http_code}\n' \
  -H "X-Emby-Token: $JELLYFIN_API_KEY" -X POST \
  'http://localhost:8096/Items/ITEM_ID/Refresh?Recursive=true&MetadataRefreshMode=FullRefresh&ImageRefreshMode=Default&ReplaceAllMetadata=false&ReplaceAllImages=false'
```

A successful refresh returns HTTP 204. Re-query the item and confirm `DateCreated` is current.

## User-visible verification

Verify through the affected user's actual Latest endpoint:

```bash
curl -fsS -G -H "X-Emby-Token: $JELLYFIN_API_KEY" \
  'http://localhost:8096/Users/USER_ID/Items/Latest' \
  --data-urlencode 'IncludeItemTypes=Movie' \
  --data-urlencode 'Limit=20' \
  --data-urlencode 'Fields=DateCreated,Path' \
  | jq '.[] | {Name,ProductionYear,DateCreated,Path}'
```

## Pitfalls

- A refresh alone may preserve the stale date if the file mtime remains old; `touch` first.
- `POST /Items/{itemId}` is unnecessary and may fail because item edits have elevated-auth/body requirements. Prefer `touch` plus `/Refresh`.
- Never use `DELETE /Items/{itemId}` to force re-indexing: it also deletes the media file.
- Preserve sidecars and artwork; only the main media file needs the timestamp correction.
