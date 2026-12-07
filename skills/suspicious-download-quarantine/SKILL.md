---
name: suspicious-download-quarantine
description: Use when handling suspicious media download executables.
---
# Suspicious download quarantine

Andre requests retaining accidentally downloaded suspicious executables for later defensive analysis instead of simply deleting them. Apply before manual junk-release cleanup.

Preserve suspicious payloads in `/data/hermes/quarantine/suspicious-downloads/` (0700), outside media libraries. This is a manual policy, NOT an installed downloader interception hook; automatic client cleanup may delete files before intervention.

Stop the specific job if still writing. Copy only regular files, not symlinks. Store under a SHA-256-derived name ending `.sample`, mode 0600 without execute bits, in an owner-only per-sample directory. Verify destination SHA-256 against the stopped source before destructive cleanup. Record original filename, release title, indexer if known, download ID, capture time, size and hash in a manifest, excluding credentials and token-bearing URLs. Preserve relevant payloads rather than whole huge release directories. If preservation fails, retain source and report the blocker.

Then blocklist/remove the bad release and continue acquiring the wanted media. Inspect cleanup command behavior first. An .exe is suspicious in a media download but not proof of malware.

Never execute samples on the media server, including via Wine, or contact embedded endpoints. Permissions and a special folder are NOT an execution sandbox. Future analysis starts with hashes and static inspection using isolated tools; dynamic analysis requires a separate disposable isolated lab. Do not upload samples to third parties without Andre's explicit approval.
