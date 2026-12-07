---
name: jellyfin-playback-troubleshooting
description: Diagnose Jellyfin playback pauses, buffering, failed starts, corrupt media, transcoding bottlenecks, subtitle-related stalls, client codec incompatibility, and network throughput problems using live sessions, logs, media probes, and system telemetry.
version: 1.0.0
author: Hermes Agent
license: MIT
metadata:
  hermes:
    tags: [jellyfin, playback, buffering, direct-play, transcoding, network, ffmpeg]
    related_skills: [media-server-operations]
---

# Jellyfin Playback Troubleshooting

Use this skill when a viewer reports pauses, buffering, failure to start, wrong playback behavior, or a problem apparently tied to subtitles, quality, codec, or one specific title. It complements `media-server-operations`: that umbrella handles the whole media stack, while this one provides a reusable evidence-first playback diagnosis.

## Principle

Do not jump from “it pauses” to “the server is overloaded” or “subtitles are broken.” First determine the actual playback path, then isolate file, decode/transcode, storage, server network, Internet route, and client network in that order.

## Workflow

1. **Identify the live session.** Query Jellyfin `/Sessions` and match user, device, and title. Record:
   - `PlayState.PlayMethod`
   - pause position and current state
   - `SubtitleStreamIndex` and `AudioStreamIndex`
   - `TranscodingInfo`
   - exact item path and media streams
2. **Classify the path.** Distinguish DirectPlay, remux/direct stream, and transcode. Do not investigate GPU transcoding for a DirectPlay session unless another workload is degrading the host.
3. **Inspect the media.** Run `ffprobe` for codec, dimensions, average bitrate, audio, subtitles, and container. Decode-test the exact file from a representative timestamp with ffmpeg. A successful metadata probe alone does not prove the essence decodes cleanly.
4. **Check server health live.** Inspect CPU, memory, `/proc/pressure/{cpu,io,memory}`, filesystem free space, I/O wait, GPU state when relevant, and competing encodes. High load average alone is not proof of a streaming bottleneck; direct play can remain healthy when CPU is busy if storage and scheduling pressure are low.
5. **Read Jellyfin’s file logs.** Correlate the device’s `/Videos/<id>/stream.*` requests, playback progress, stops, WebSocket disconnects, and ffmpeg logs. Use several requests or titles when possible. Filter and redact request query credentials (`ApiKey`, `api_key`, access tokens) before emitting log excerpts; ordinary playback URLs can contain user credentials. Prefer the matching FFmpeg log for codec/filter failures rather than dumping full HTTP request lines.
6. **Measure both network directions correctly.** A server download test only proves inbound capacity. Run an outbound upload probe before declaring the server uplink healthy. Compare remote-device delivery with the source bitrate and leave headroom for bitrate peaks.
7. **Conclude narrowly.** State which layers were ruled out and where the remaining bottleneck lies. Use “client path” when evidence cannot distinguish the viewer’s Wi-Fi, home ISP, peering route, or TV implementation.
8. **Mitigate.** If the client path cannot sustain DirectPlay, set playback quality below measured sustainable throughput to force transcoding. Leave margin; Ethernet or stronger 5 GHz Wi-Fi is the durable fix when the client LAN is implicated.

## Read-only format and appearance checks

- Treat “why does this look like that?” and explicit “do not fix it” requests as read-only investigations: inspect metadata or a requested timestamp without remuxing, replacing, changing defaults, or restarting playback.
- For “is my copy 4K HDR?”, resolve the actual file from `arr <svc> get <id>` and probe it with `ffprobe -v error -select_streams v:0 -show_entries stream=codec_name,width,height,pix_fmt,color_space,color_transfer,color_primaries:stream_side_data -of json <path>`. Report dimensions, bit depth, transfer characteristics and Dolby Vision metadata rather than trusting a release name. Separate source-file capability from whether the current client is actually displaying HDR.
- For suspected AI frame-rate interpolation, probe `r_frame_rate` and `avg_frame_rate` on the actual video streams. Inspect every episode before making a whole-season claim. A roughly 24 fps stream establishes that the file is not a high-frame-rate encode; it does not prove no processing occurred or rule out playback-device interpolation. Describe that evidence boundary explicitly, and ask for the device/player before attributing the appearance to its settings.
- For overlapping subtitle text, distinguish selectable subtitle streams from text already embedded in video pixels. A stream listing alone cannot confirm burned-in text or explain fading. Request the episode and timestamp or a screenshot before asserting the mechanism; keep proposed explanations labeled as hypotheses.
- If the viewer's menu shows unrelated movie titles instead of language choices, ask for the app/device and a screenshot rather than repeating generic audio-selection instructions. File-level English-track presence does not prove the viewer is in the correct menu or that the client exposes that track.

## Important pitfalls

- On this Jellyfin 12 deployment, authenticate REST requests with `Authorization: MediaBrowser Token="<key>"`; legacy `X-Emby-Token` returns 401 even with the correct key. Use the existing service credential without printing it. For item details, use `/Items?Ids=<id>&Fields=Path,MediaSources` or `/Shows/<seriesId>/Episodes?Fields=Path,MediaSources`; do not assume `/Items/<id>` works without user context. Resolve media paths through the API or a video-extension-specific glob: `*S01E02*` may select a thumbnail rather than the episode.

- For missing anime text, resolve the **current** file rather than trusting a prior release name. Extract each ASS track to scratch and count ordinary dialogue separately from sign/karaoke animation events; thousands of events can be effects, not thousands of spoken lines. Validate cue intervals and style opacity, then render a known dialogue timestamp to a scratch image. A successful local libass render rules out an empty/inherently invisible sampled cue, not a client renderer or subtitle-delivery failure. Match Jellyfin episodes by path when absolute filenames produce wrong season-relative indexes or generic titles. Never infer the user's selected track from container defaults when no live session exists.
- Subtitle extraction near playback start does not prove subtitles caused later buffering. Confirm the **current** `SubtitleStreamIndex`; the app may have requested a subtitle and then disabled it.
- ASP.NET/Jellyfin response logs may report the declared range `Content-Length`, not bytes actually transmitted when a request is cancelled. Impossible computed rates are a warning that the sample is invalid.
- Prefer plausible completed chunks that last long enough to measure and repeat at similar rates. Cross-check against another title or earlier request from the same device.
- Average file bitrate is a floor, not a safe bandwidth target. DirectPlay needs burst headroom.
- A clean server-wide upload test plus slow delivery to one device implicates that client path, not necessarily the viewer’s Wi-Fi specifically. Avoid overstating certainty.
- Do not restart Jellyfin as a reflex. Restarting destroys useful live-session evidence and rarely repairs a reproducible network bottleneck.
- When FFmpeg reports `CUDA_ERROR_NO_DEVICE`, run `nvidia-smi` and compare `/proc/driver/nvidia/version` with the userspace NVML version. A driver/library mismatch is host-wide and generally needs a reboot; restarting Jellyfin does not reload the kernel module. For an immediate title-specific browser workaround, inspect the selected streams: PGS subtitles require burn-in on clients that cannot render them, while disabling subtitles and selecting a browser-compatible or CPU-transcodable audio track may allow video stream-copy. Verify the workaround with a bounded HLS request for an actual media segment and decode it; fetching only the initialization MP4 or its first bytes does not prove playable video. Report server-side verification separately from the viewer's retry, and do not present a dub-without-subtitles workaround as equivalent to requested original audio with subtitles.

## Verification and reporting

For a post-reboot or post-fix subtitle check, reproduce the failed playback path before notifying the viewer:

1. Match the exact item and failed `FFmpeg.Transcode` log; inspect its error and command rather than treating a healthy `/health` response or `nvidia-smi` as a playback test.
2. Parse the logged command with `shlex.split`, inspect the arguments, and run the same Jellyfin FFmpeg binary, selected audio/subtitle streams, hardware acceleration, and filter graph. Redirect **all** output paths (playlist, initialization segment, and media segments) to a fresh directory under `$TMPDIR`; never overwrite live transcodes or the source file. Add a short output duration such as `-t 15` before the output path and a process timeout.
3. Require a successful exit and nonempty generated media segments. Preserve the test log. A startup sample proves pipeline initialization, not that subtitle text appears; test a passage with dialogue when verifying visible subtitles.
4. Report the scope precisely: a successful direct FFmpeg replay verifies the server-side encoding path under the test account, not the Jellyfin service permissions, HTTP delivery, or the viewer's device. Say the server-side failure appears resolved and ask the viewer to retry, rather than claiming end-to-end playback is fixed.
5. When asked to notify the viewer, send that bounded conclusion privately, naming the full subtitle track where a similarly named forced-only track could cause confusion.

For general health checks, distinguish running services and local/public Jellyfin health endpoints from an actual playback test. A fast HTTP 200 proves only that the endpoint answered at that moment; do not dismiss intermittent menu freezes or buffering on that evidence. Ask whether navigation or video playback freezes, then inspect the matching session and logs.

## Unresponsive server or requests to reduce processing cores

1. Capture a bounded live sample before changing resource limits: `uptime`, `nproc`, `vmstat 1 3`, `/proc/pressure/{cpu,io,memory}`, and `ps -eo pid,user,comm,pcpu,pmem --sort=-pcpu`. Use the later vmstat rows for current activity; the first is an average since boot. Compare timed, bounded requests to local and public Jellyfin `/health` endpoints.
2. Identify the workload rather than assuming every ffmpeg belongs to the background encoder. Inspect the high-CPU process's full command and `systemctl status media-encoder --no-pager`. A Jellyfin ffmpeg creating JPEG frames is trickplay generation, not necessarily playback transcoding or the encoder. Process CPU percentages can be lifetime averages and roughly 100% can mean one logical CPU, not the whole machine.
3. Read existing limits with `systemctl show media-encoder -p CPUQuotaPerSecUSec -p CPUAffinity -p ControlGroup`. Distinguish a CPU-time quota from affinity: a quota equivalent to several CPUs does not pin processing to that many physical cores. Correlate idle CPU, blocked tasks, I/O wait, and pressure before proposing a smaller quota; reducing CPU allowance is not a demonstrated fix for storage contention.
4. Change only the identified workload through an authorized control. If persistence requires declarative configuration outside your writable scope, hand the owner the measured state and proposed change; report explicitly that no limit changed. Do not stop unrelated processing or restart Jellyfin merely to satisfy a request to lower cores. Before restarting an inactive encoder, inspect `systemctl cat media-encoder` and `systemctl show media-encoder -p ActiveState -p ConditionResult` for intentional runtime drop-ins or failed conditions. If a guard records a storage-stall shutdown, seek Andre's confirmation before removing it, creating its sentinel, or rebooting to clear it; routine restart permission does not justify bypassing a deliberate safety stop. Explain that satisfying `ConditionPathExists` merely permits a future start, not that it starts the service. Distinguish an override's recorded rationale from evidence proving the root cause or who installed it.
5. After an authorized change, read the exact limit back and repeat the same load and response checks. Report observed improvement separately from the viewer's still-unverified playback experience. Treat an encoder-dashboard timeout as a separate symptom, not proof that the whole server or Jellyfin is down. When explaining encoder downtime, say that downloads retain their already-compressed source codecs and sizes; only the extra library re-encoding is paused. Do not promise shrinking or a completion time without checking that the encoder is running and the files are eligible.

A good report includes:

- playback method and whether subtitles/transcoding are active,
- source bitrate and codec,
- file decode result,
- storage/system pressure result,
- outbound server capacity,
- observed plausible client delivery rate,
- the mismatch ratio or qualitative gap,
- immediate quality setting and long-term network recommendation.

Keep the viewer-facing answer short and actionable; retain the detailed evidence for diagnosis.

## References

- `references/direct-play-buffering.md` — interpreting Jellyfin range-request logs and a worked direct-play/client-path diagnosis.
