---
name: jellyfin-user-state-operations
description: Inspect and safely edit per-user Jellyfin state such as favorites, watched status, and item-level user data; use when someone asks what a Jellyfin user hearted or requests favorite-state changes.
---

# Jellyfin User State Operations

Use this skill for per-user Jellyfin state. It complements broad media-server administration: the library item may be shared, but favorites and watched state belong to a specific Jellyfin account.

## Core distinctions

- A Jellyfin **favorite/heart** is `UserData.IsFavorite` for one Jellyfin user.
- A Letterboxd **like/heart** is separate data, even when surfaced by a Jellyfin plugin.
- Resolve the service before querying. If the user explicitly says Jellyfin, use Jellyfin's native user-item APIs—not the Letterboxd plugin cache.
- A requested title may resolve to a movie, series, season, or episode. Do not assume every named title is a movie.

## Safe workflow

1. Resolve the target account from `GET /Users` by exact case-insensitive username.
2. Resolve each library item unambiguously by title, type, and year where needed.
3. Read or mutate only that user's item state.
4. Verify every mutation by reading the item back with the target user's context.
5. Report title corrections and type mismatches explicitly—for example, when a requested "movie" is actually a series.

Never expose Jellyfin API keys, internal user IDs, or item IDs in chat.

## Favorites

For exact endpoints, verification examples, and Discord delivery guidance, see [`references/jellyfin-favorites.md`](references/jellyfin-favorites.md).

When listing many favorites, include the total and sort by title. If a generated attachment does not arrive, switch immediately to numbered plain-text DM chunks below the platform's message limit; do not keep retrying the same failed delivery method.

## Watched-state queries and notification eligibility

1. Resolve the exact Jellyfin account, then query movies in that user's context with user data and provider IDs included; paginate the complete result rather than treating one response page as the library.
2. Use `UserData.Played` for requests about movies marked watched. Do not substitute favorites, download completion, or another user's watched state.
3. Describe the result as **Jellyfin's recorded watched state**, not proof of lifetime viewing: manual marks and imported history may qualify, while reset or deleted history may be absent. If actual playback or a viewing date is required, obtain separate evidence rather than inferring it from `Played`.
4. Match external review/catalog entries by TMDb or IMDb identity. Resolve remakes and release years before accepting a match; leave multi-film specials or unresolved entries out rather than forcing a title-only association.
5. For recurring notifications, use `idempotent-notification-automation`; keep movie identity separate from the review/content identity so multiple editions of a library item cannot cause duplicate review DMs.

## Permission and identity discipline

- Apply changes only to the account the requester named or clearly owns.
- Changes to another person's favorites require an explicit request naming that person and the titles/state to change.
- Do not infer that one user's favorites should be copied to another account.
- When a DM is requested, send privately to the allowlisted recipient; never substitute a public channel.

## Verification standard

A successful mutation response alone is insufficient. Fetch `/Users/{userId}/Items/{itemId}` and require `UserData.IsFavorite` to equal the intended state before reporting success.
