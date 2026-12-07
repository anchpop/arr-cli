# Direct-play buffering: evidence and log interpretation

## Useful session fields

From `/Sessions`, capture the viewer, client/device, item path, and:

```text
PlayState.PlayMethod
PlayState.SubtitleStreamIndex
PlayState.AudioStreamIndex
TranscodingInfo
NowPlayingItem.MediaStreams
```

`DirectPlay` plus `TranscodingInfo: null` means the server is serving the original file. GPU utilization is then usually irrelevant to that playback.

## Media verification

Probe the exact path, not a similarly named library entry:

```bash
ffprobe -v error \
  -show_entries format=duration,size,bit_rate:stream=index,codec_type,codec_name,profile,width,height,pix_fmt,avg_frame_rate,bit_rate:stream_tags=language,title \
  -of json "$FILE"

timeout 45 ffmpeg -v error -ss 00:10:00 -i "$FILE" -t 30 \
  -map 0:v:0 -map 0:a:0 -f null -
```

A zero-exit decode test from a representative timestamp rules out many corrupt-packet and unsupported-bitstream failures, though intermittent corruption may require testing around the reported pause position.

## Calculating a plausible delivery rate

For a normally completed, plausible-size range request:

```text
rate_mbps = response_bytes × 8 ÷ elapsed_seconds ÷ 1,000,000
```

Be skeptical of logs showing a multi-gigabyte response “completed” in fractions of a second. Jellyfin’s ASP.NET request logger can emit the declared response range length even when the player cancelled before receiving it. Those values produce impossible rates and are not throughput measurements.

Prefer evidence with all of these properties:

- a realistic chunk size,
- a request lasting seconds rather than milliseconds,
- normal completion rather than cancellation,
- similar rates in repeated requests or an earlier title on the same device.

## Worked pattern

A remote WebOS client repeatedly paused on a 4K HEVC SDR movie while subtitles were disabled. Evidence showed:

- DirectPlay, no transcode;
- source average bitrate about 13.8 Mbps;
- successful ffmpeg decode test;
- negligible I/O and memory pressure;
- healthy server outbound upload around 240 Mbps;
- one plausible 5.2 MB range completed in 22.6 seconds, about 1.83 Mbps;
- an earlier long-lived stream to the same device was around 2.3 Mbps.

That gap is too large for DirectPlay and persisted across titles, while file, storage, transcode, and server-uplink explanations were ruled out. The defensible diagnosis is **the network path to that client**. It may be the TV’s Wi-Fi, the viewer’s home ISP, peering, or client behavior; the server evidence alone cannot identify which one.

A subtitle extraction appeared near startup and took roughly 20 seconds, but the live session later reported `SubtitleStreamIndex: -1`. Therefore subtitles were not the cause of ongoing pauses.

## Mitigation

Choose a quality profile below observed sustainable throughput so Jellyfin transcodes. At roughly 2 Mbps observed delivery, 1.5 Mbps is safer than 2 Mbps. If that works, improve the TV connection with Ethernet or stronger 5 GHz Wi-Fi before returning to Original/Auto quality.