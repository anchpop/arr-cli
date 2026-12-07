# Jellyfin series misidentification repair

## Trigger

Use when Jellyfin shows an unexpected series, the arrs and Seerr have no corresponding request, and the Jellyfin item's path points at a different, legitimate show folder.

## Diagnosis

1. Run:
   ```bash
   arr where '<unexpected Jellyfin title>'
   arr seerr requests '<unexpected Jellyfin title>'
   ```
2. Load the API environment without printing secret values:
   ```bash
   set -a
   source /run/secrets/rendered/arr-cli.env
   set +a
   ```
3. Query Jellyfin `/Items` with `SearchTerm`, `Recursive=true`, and `Fields=Path,ProviderIds,DateCreated`. Record the Series item ID, path, and currently assigned IDs.
4. Inspect child episode paths. If they consistently belong to another show, resolve that show in Sonarr:
   ```bash
   arr sonarr info '<actual title>'
   ```
5. Require agreement among Sonarr path, file names, year, and provider IDs before changing Jellyfin.

## Search for the exact identity

POST a `SeriesInfoRemoteSearchQuery` to `/Items/RemoteSearch/Series`:

```json
{
  "SearchInfo": {
    "Name": "Correct Series Title",
    "Path": "/data/media/tv/Correct Series Folder",
    "MetadataLanguage": "en",
    "MetadataCountryCode": "US",
    "ProviderIds": {
      "Tvdb": "TVDB_ID",
      "Tmdb": "TMDB_ID",
      "Imdb": "IMDB_ID"
    },
    "Year": 2020,
    "IsAutomated": false
  },
  "ItemId": "JELLYFIN_ITEM_ID",
  "IncludeDisabledProviders": false
}
```

Inspect the returned `RemoteSearchResult` array. Continue only when exactly one result has the same identity and provider IDs as Sonarr.

## Apply

POST the full selected `RemoteSearchResult` to:

```text
/Items/RemoteSearch/Apply/{itemId}?replaceAllImages=true
```

Expected status: HTTP 204.

## Verify

1. Read the item back with:
   ```text
   /Items?Ids={itemId}&Fields=Path,ProviderIds&Recursive=true
   ```
   Verify corrected title, year, unchanged path, and exact provider IDs.
2. Query child episodes by `ParentId={itemId}` and verify their paths remain under the intended folder and their series metadata now belongs to the intended show.
3. Run `arr where '<correct title>'`.
4. Trigger a Jellyfin refresh if needed, then poll until Jellyfin's episode count equals Sonarr's on-disk count. A refresh command that only confirms the Series parent is visible is not enough.

## Worked failure pattern

A Jellyfin Series may display an unrelated show and provider IDs even though every child file is correctly named and stored under another show's folder. In that case there is no mystery requester and no bad download: it is purely a provider-match error. Correcting the parent identity through remote search updates the parent and child metadata while leaving media untouched.
