# Jellyfin Favorites API and Delivery Recipes

## List a user's favorite movies

Resolve the Jellyfin user from `GET /Users`, then request:

```http
GET /Users/{userId}/Items?Recursive=true&IncludeItemTypes=Movie&Filters=IsFavorite&SortBy=SortName&SortOrder=Ascending&Fields=ProductionYear
X-Emby-Token: $JELLYFIN_API_KEY
```

Use `TotalRecordCount` for the count and render `Name` plus `ProductionYear`. To include shows, add `Series` to `IncludeItemTypes` or query the relevant type separately.

## Resolve an item safely

Use a user-aware item query so returned `UserData` belongs to the intended account:

```http
GET /Items?Recursive=true&SearchTerm={title}&IncludeItemTypes={type}&Limit=20&UserId={userId}
```

Require one exact case-insensitive title match and verify `Type`; use `ProductionYear` or provider IDs to disambiguate remakes and same-title items.

## Set favorite state

Add a favorite:

```http
POST /Users/{userId}/FavoriteItems/{itemId}
X-Emby-Token: $JELLYFIN_API_KEY
```

Remove a favorite:

```http
DELETE /Users/{userId}/FavoriteItems/{itemId}
X-Emby-Token: $JELLYFIN_API_KEY
```

Verify afterward:

```http
GET /Users/{userId}/Items/{itemId}
X-Emby-Token: $JELLYFIN_API_KEY
```

Only report success when `.UserData.IsFavorite` matches the requested state.

## Letterboxd distinction

The custom Letterboxd plugin's cached likes are not Jellyfin favorites. A query against `/Letterboxd/Users` can correctly return zero Letterboxd likes while the same person has many native Jellyfin favorites. Treat "hearted" as ambiguous unless the service is explicit from the wording or immediate context.

## Long Discord lists

A list of hundreds of titles can exceed practical DM limits, and a `.txt` attachment sent through the normal response gateway may not reach the recipient. On the first reported attachment failure:

1. Read the generated list.
2. Split on line boundaries into chunks of roughly 1,700–1,800 characters, leaving room for a heading and `(N/M)` label.
3. Send each chunk with `discord-dm <discord_user_id> "..."`.
4. Require a success result for every chunk.

Do not retry the same failed attachment delivery repeatedly, and do not fall back to a public Discord channel when the request is for a DM.
