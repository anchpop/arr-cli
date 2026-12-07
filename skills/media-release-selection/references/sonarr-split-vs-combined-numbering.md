# Split-vs-combined episode numbering repair

Use this when one episode has the wrong language, runs roughly twice as long as neighboring files, and appears to jump ahead in the story. Korean broadcasts are especially prone to being indexed in both 32 × ~30-minute and 16 × ~60-minute schemes.

## Diagnosis

1. Resolve the exact series identity and Sonarr ID. Punctuation or alternate-title differences can make title-first lookup miss even when the series exists; use `arr sonarr lookup '<title>'`, then use the numeric ID.
2. Compare the suspect file with adjacent episodes using `ffprobe`: duration, audio-language tags, embedded subtitle languages, and stream layout. A ~58-minute outlier among ~29-minute files is strong evidence.
3. Extract the first embedded subtitle lines. They may identify the displayed episode number and clarify which numbering scheme the file follows.
4. Check `arr sonarr releases <id> --season N`. A catalog containing both original-language half-hour releases and dubbed hour-long releases confirms competing numbering conventions.
5. Screenshots can establish that the file belongs to the same show but contains later story material; do not infer “wrong show” from the jump alone.

## Exact replacement

Target the original-language split episode rather than running a broad search:

```bash
arr sonarr grab <series-id> --season <N> --override \
  --match 'S01E06.1080p.KCW' --dry-run
arr sonarr grab <series-id> --season <N> --override \
  --match 'S01E06.1080p.KCW'
```

`--override` is appropriate when the candidate is rejected only because the existing incorrect file meets the quality cutoff. Keep `--match` narrow and always dry-run first.

## Verification

Wait for Sonarr—not just SAB—to finish importing, then verify:

- Sonarr history shows deletion/replacement followed by `downloadFolderImported`.
- Both Sonarr and SAB queues are empty.
- Replacement duration matches neighboring split episodes.
- `ffprobe` shows original-language audio and expected subtitles.
- A short ffmpeg decode test succeeds.
- Extracted subtitle opening identifies the expected episode.
- `arr sonarr coverage <id> --tracks` still reports complete coverage and subtitles.

SAB's aggregate “0 MB left” can briefly disagree with Sonarr's per-item remaining bytes. Treat Sonarr's queue and import history as the completion authority.