# Bazarr ad-hoc search for an unprofiled subtitle language

Use this when a notifier `require-subs-<lang>` tag fails but Bazarr does not list the movie as wanted for that language.

## Diagnose before searching

```bash
arr radarr tracks <id>
arr bazarr wanted '<title>'
arr bazarr raw GET /movies | jq '.data[] | select(.radarrId == <id>)'
```

Compare the notifier-required language with Bazarr's `missing_subtitles`. If the list is empty, `arr bazarr search --movie <id>` only searches languages in the assigned Bazarr profile; it does not infer Radarr's `require-subs-*` tags.

## Search one language without changing the profile

```bash
arr bazarr raw PATCH /movies/subtitles \
  'radarrid=<id>&language=<ISO-639-1>&forced=false&hi=false'
```

Map the notifier's ISO-639-2 code to Bazarr's two-letter code (for example, `hin` → `hi`).

A `204` / `(empty response)` means only that Bazarr accepted the request. It does not prove a provider found or saved anything. Re-run `arr radarr tracks <id>` and, when useful, inspect the media directory or Bazarr history. Report success only when the requested embedded stream or world-readable sidecar exists.

## When providers find nothing

- Check alternate/localized titles and exact year variants.
- Search Radarr/Prowlarr for a release that plausibly carries the language, but treat names such as `ESubs`, `Multi-Subs`, or a language name as hints—not stream proof.
- Prefer `arr radarr subtitle-harvest <id> --subs <lang>` over replacing a good movie file when a candidate may contain the subtitle.
- If harvest reports an existing job, inspect the language in its name (for example, `m580.eng`). A job for another language does not satisfy the current requirement and must not be counted as progress.
- Never clear `require-subs-*` merely to silence the notifier, and never machine-translate subtitles. Transcribe original audio only when Andre explicitly requests it.
- If no verified human subtitle or qualifying release exists, report that the requirement remains unmet and summarize the searches attempted.
