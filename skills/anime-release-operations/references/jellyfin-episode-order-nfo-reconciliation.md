# Jellyfin anime episode-order reconciliation with NFO sidecars

Use this when Sonarr reports complete coverage but Jellyfin shows **Season Unknown**, splits one season into multiple groups, or gives files the wrong episode titles/order.

## Root cause pattern

Anime can have incompatible numbering schemes across providers:

- Sonarr anime uses TVDB season/absolute mappings and may associate a file with an episode whose `episodeNumber` differs from `absoluteEpisodeNumber`.
- Jellyfin may use AniDB/TMDb canonical order and primarily parse `SxxExx` from filenames.
- Absolute-only anime names such as `[Group] Show_E01.mkv` can become unnumbered episodes in Jellyfin 10.10+, producing a virtual **Season Unknown**.
- A filename such as `S01E05.Jamming.with.Edward` may be correctly tracked by Sonarr under TVDB's broadcast ordering while Jellyfin interprets it as canonical episode 5 and displays the wrong title.

Do not blindly rename files to canonical `S01E##`: Sonarr may then remap them to the wrong TVDB episode. Reconcile provider order explicitly.

## Diagnose before changing anything

1. Run `arr where '<show>'`, `arr coverage '<show>' --tracks`, and `arr <svc> audit '<show>'`.
2. Query Jellyfin's series, seasons, and episodes. Compare each episode's `Path`, `ParentIndexNumber`, `IndexNumber`, and `Name`.
3. Query Sonarr `/episode?seriesId=<id>` and `/episodefile?seriesId=<id>`, joining `episodeFileId` to file paths. Record both `episodeNumber` and `absoluteEpisodeNumber`.
4. Confirm that the Sonarr path-to-absolute-number map is one-to-one and covers the expected range before writing metadata.
5. For uncertain/manual imports, inspect embedded subtitle headers or actual content rather than trusting a contradictory filename.

## Safe fix: minimal episode NFO sidecars

Create one NFO beside each video, with the same basename:

```xml
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<episodedetails>
  <title>Canonical Episode Title</title>
  <season>1</season>
  <episode>9</episode>
</episodedetails>
```

Choose the intended ordering explicitly. For an absolute-order reconciliation, generate `<episode>` from Sonarr's validated `absoluteEpisodeNumber`. For an already-correct season/episode library whose Jellyfin provider merely supplies conflicting titles (especially OVAs), preserve Sonarr's `seasonNumber` and `episodeNumber`; specials often have no absolute number. Match each sidecar through `episodeFileId` to the actual managed path, and validate the title against the release. Strip provider prefixes such as `Session #9:` only when appropriate.

Important:

- Refuse duplicate, missing, or null absolute numbers.
- Do not replace or rename video files merely to repair Jellyfin presentation.
- Sidecars under `/data/media` must be Jellyfin-readable: mode `0664` or `0644`. File tools may create them as `0600`; verify and correct permissions.
- NFO local metadata overrides filename/provider ambiguity while leaving Sonarr tracking intact.

## Refresh and verification

Request a full metadata refresh for the Jellyfin series:

```text
POST /Items/{seriesId}/Refresh?metadataRefreshMode=FullRefresh&imageRefreshMode=Default&replaceAllMetadata=true&replaceAllImages=false
```

Poll the asynchronous refresh. Verify:

1. The seasons endpoint returns only intended seasons; **Season Unknown** is absent.
2. Every episode has non-null season and episode indexes.
3. `(season, episode)` pairs form the exact expected sequence with no duplicates.
4. Episode names match the content/path mapping.
5. `arr where`, `arr coverage --tracks`, and `arr audit` remain healthy.
6. No video file was moved, replaced, or deleted.

This remains durable across Jellyfin rescans because ordering metadata lives beside each media file.