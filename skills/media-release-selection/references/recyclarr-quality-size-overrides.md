# Recyclarr-managed Sonarr quality-size overrides

Use when a suitable release is rejected only because its size is slightly below Sonarr's configured minimum and the user wants the policy changed rather than repeated `--override` grabs.

## Understand the units

Sonarr quality definitions store `minSize` in **MB per minute**, not as one fixed file-size floor. A rejection such as `525 MB minimum (for 35min)` comes from:

```text
15 MB/min × 35 min = 525 MB
```

To target 400 MB for a 35-minute episode:

```text
400 / 35 = 11.4285714285714 MB/min
```

State this consequence clearly: the new setting scales with runtime (about 800 MB for 70 minutes), so it is not literally a universal 400 MB floor.

## Scope before changing

Inspect `/qualitydefinition` and identify the exact quality responsible for the rejection. Several qualities may share the same current minimum (for example HDTV-1080p, WEBRip-1080p, and WEBDL-1080p). Change only the quality the user intended; do not silently broaden a WEBDL request to every 1080p source or to a separate anime instance.

## Live change

1. `GET /qualitydefinition` and find the definition ID by quality name.
2. `GET /qualitydefinition/{id}` to preserve the complete object.
3. Change only `minSize` and `PUT /qualitydefinition/{id}` with the full object.
4. Read it back and verify the numeric value.
5. Re-run `arr <svc> releases ...` for the known candidate. The size rejection should disappear; another rejection such as `Existing file meets cutoff` may remain and is independent.

Never claim success based solely on the PUT response. A candidate-level before/after check proves that Sonarr interpreted the value as intended.

## Recyclarr persistence

If Recyclarr manages the instance, a live Sonarr API change is temporary and can be reset by the next scheduled sync. Find the owning declarative Recyclarr block and add a per-quality override while retaining the guide defaults for every omitted field:

```nix
quality_definition = {
  type = "series";
  qualities = [
    { name = "WEBDL-1080p"; min = 11.4285714285714; }
  ];
};
```

The exact module namespace may differ, but Recyclarr's data shape is `quality_definition.qualities = [{ name, min, ... }]`. If the agent cannot edit the declarative NixOS source of truth, apply the safe live change only when requested, then give the administrator the exact source edit and warn that the live value is temporary.

## Verification after deployment

- Run the Recyclarr/NixOS deployment through the environment's approved path.
- Read `/qualitydefinition/{id}` again.
- Re-run the representative release listing and confirm the minimum-size rejection remains absent.
- Confirm unrelated qualities and separate Sonarr instances retain their previous values.

## Pitfalls

- Do not hard-code a one-episode MB number into `minSize`; it is MB/minute.
- Do not edit only live Sonarr and imply the change is durable when Recyclarr runs daily.
- Do not replace the whole guide quality definition unnecessarily; use the per-quality `qualities` override.
- A release may still be rejected for cutoff, language, custom formats, or existing-file quality after the size rule is fixed. Report the remaining reason accurately.