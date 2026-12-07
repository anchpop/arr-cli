---
name: user-transcript-caption-sidecar
description: "Use when importing supplied transcripts as captions."
---
# Supplied transcript to separate captions

- Load media-server-operations, resolve exact episode with arr, and ffprobe the video. Formatting provided text is not permission to run ASR or translate.
- Inspect codecs and existing sidecars. Bitmap DVD subtitles have no ASS styles: do not guess dialogue/trivia separation. Preserve originals; only combine trivia when identifiable ASS styles/events prove safe selection.
- Parse timestamp-only mm:ss lines; validate nonempty blocks and monotonic starts. Merge equal starts in input order; preserve uncertain words, Japanese lyrics and ambiguous repeated speech.
- Shorten only pathological vocalization runs, never the entire timestamp block: meaningful speech may follow hundreds of H/o characters or Buh- repetitions. Assert following speech survives.
- Infer bounded ends before next distinct start; split long text into two-line pages without dropping words. Verify positive durations, no overlaps, video bounds, ffprobe packet count, and flag dense blocks. Report estimated page boundaries/end times and lack of audio review.
- Compare video duration/start offset and existing packet timestamps. Broad bounds are not proof of exact alignment; do not invent an offset.
- Exclusive-create `<stem>.English Dub captions (user transcript - unreviewed).eng.srt`, chmod 0644/0664, and SHA256 existing files before/after to verify preservation.
- POST exact episode `/Items/{id}/Refresh?Recursive=false&MetadataRefreshMode=ValidationOnly&ImageRefreshMode=None&ReplaceAllMetadata=false&ReplaceAllImages=false` with environment credentials in a header; never print secrets.
- Read back `/Items?Ids={id}&Fields=MediaStreams,Path,MediaSources` to verify path, episode, title, external language and original subtitle count. Direct GET `/Items/{id}` may return HTTP 400 here; filtered Items works.
- Obtain subtitle index from refreshed MediaSources: indices may reorder. GET `/Videos/{itemId}/{mediaSourceId}/Subtitles/{index}/Stream.srt` and check first/last content to verify actual readability, not just metadata.
- Return exact paths, displayed label, episode link and accuracy/timing/trivia limitations. Never claim unreviewed provided text is accurate accessibility-grade CC.
