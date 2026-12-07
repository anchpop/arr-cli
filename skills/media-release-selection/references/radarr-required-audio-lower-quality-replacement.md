# Radarr required-audio repair when the only matching release is lower quality

Use this when a movie is already present at high video quality but fails a required audio-language check, and `arr radarr releases <id> --audio <lang> --timeout 600` finds only a lower-quality dual/original-audio release.

## Procedure

1. Confirm the current mismatch with `arr radarr tracks <id>`.
2. List candidates with `arr radarr releases <id> --audio <lang> --timeout 600` and select the best genuine match.
3. Preview, then push exactly that candidate:
   ```bash
   arr radarr grab <id> --override --match '<distinct release substring>' --dry-run
   arr radarr grab <id> --override --match '<distinct release substring>'
   ```
   Do **not** follow the exact push with a generic `arr radarr grab <id>` merely to promote it: that may launch an unrelated broad Movies Search. Inspect progress with `arr where '<title>'` instead.
4. When the download finishes, expect `completed/importPending` with `Not an upgrade for existing movie file`; the existing video quality ranks higher even though it fails the audio requirement.
5. Probe the downloaded file before replacing anything. Verify that the promised stream is real:
   ```bash
   ffprobe -v error \
     -show_entries stream=index,codec_type,codec_name:stream_tags=language,title \
     -of json '<downloaded-file>'
   ```
6. Review the explicit import:
   ```bash
   arr radarr import '<completed-folder>' --movie <id> --match '<distinct file token>' --mode move --dry-run
   ```
7. If mapping and streams are correct, intentionally replace the higher-ranked but requirement-failing file:
   ```bash
   arr radarr import '<completed-folder>' --movie <id> --match '<distinct file token>' --mode move --wait
   ```
8. Clear the stale completed queue record and verify end-to-end:
   ```bash
   arr radarr stuck --fix --yes
   arr radarr tracks <id>
   arr where '<title>'
   ```

## Judgment and reporting

This is an intentional quality tradeoff, not a normal upgrade. Proceed only when the missing audio requirement is explicit and no better matching release is available. Report the resulting quality downgrade clearly. Release names alone are never sufficient evidence for a language repair.
