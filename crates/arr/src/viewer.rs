//! Read-only, viewer-safe JSON for the Discord commands. No release names, paths, or requester identities.
use crate::{browse, integrations, locate, policy};
use arr_api::{die, is_series, jf_api, jf_item_url, pop_flags, sab_api, JsonExt};
use serde_json::{json, Value};
use std::{
    collections::{hash_map::RandomState, BTreeSet, HashSet},
    hash::BuildHasher,
    path::Path,
};

fn jf(path: &str, params: &[(&str, &str)]) -> Value {
    jf_api(path, params, 12, "GET", false).unwrap_or_else(|| die("empty Jellyfin response"))
}

fn file_exists(item: &Value) -> bool {
    !item.b("IsPlaceHolder")
        && item.s("LocationType") != "Virtual"
        && item.s("MediaType") == "Video"
        && Path::new(item.s("Path"))
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() > 0)
}

fn name_year(name: &str, year: i64) -> String {
    if year > 0 {
        format!("{name} ({year})")
    } else {
        name.into()
    }
}

fn card(title: &str, description: &str, url: Option<String>) -> Value {
    json!({"title":title,"description":description,"url":url})
}

fn item_url(it: &Value) -> Option<String> {
    let id = it.s("Id");
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
        .then(|| jf_item_url(id))
}

fn runtime(it: &Value, limit: Option<i64>) -> Option<i64> {
    const MINUTE: i64 = 600_000_000;
    let ticks = it.i("RunTimeTicks");
    if ticks <= 0 {
        return None;
    }
    let minutes = 1 + (ticks - 1) / MINUTE;
    limit.is_none_or(|m| minutes <= m).then_some(minutes)
}

fn pitch(overview: &str) -> String {
    let line = overview.split_whitespace().collect::<Vec<_>>().join(" ");
    let first = line.split_inclusive(['.', '!', '?']).next().unwrap_or("");
    let words = if first.chars().count() >= 35 {
        first
    } else {
        &line
    };
    if words.chars().count() <= 220 {
        return words.to_string();
    }
    let prefix = words.chars().take(218).collect::<String>();
    format!(
        "{}…",
        prefix
            .rsplit_once(' ')
            .map_or(prefix.as_str(), |p| p.0)
            .trim_end_matches([',', ';'])
    )
}

pub fn movie_night(args: &[String]) {
    let (flags, rest) = pop_flags(args, &[("--genre", 1), ("--minutes", 1)]);
    if !rest.is_empty() {
        die("movie-night [--genre Comedy] [--minutes N]");
    }
    let limit = flags.has("--minutes").then(|| {
        flags
            .val_or("--minutes", "")
            .parse::<i64>()
            .ok()
            .filter(|n| *n > 0)
            .unwrap_or_else(|| die("minutes must be positive"))
    });
    let genre = flags.val_or("--genre", "");
    let mut pool = vec![];
    let mut start = 0;
    loop {
        let offset = start.to_string();
        let mut params = vec![
            ("Recursive", "true"),
            ("IncludeItemTypes", "Movie"),
            ("Fields", "Path,Genres,Overview"),
            ("IsMissing", "false"),
            ("SortBy", "SortName"),
            ("StartIndex", &offset),
            ("Limit", "500"),
        ];
        if !genre.is_empty() {
            params.push(("Genres", genre));
        }
        let page = jf("/Items", &params);
        for it in page.a("Items") {
            if runtime(it, limit).is_some()
                && !it.s("Name").is_empty()
                && !it.s("Overview").trim().is_empty()
                && (genre.is_empty()
                    || it
                        .a("Genres")
                        .iter()
                        .any(|g| g.as_str().is_some_and(|g| g.eq_ignore_ascii_case(genre))))
            {
                pool.push(it.clone());
            }
        }
        start += page.a("Items").len() as i64;
        if page.a("Items").is_empty() || start >= page.i("TotalRecordCount") {
            break;
        }
    }
    // Random per invocation. Only stat as many files as needed for three distinct picks.
    let random = RandomState::new();
    pool.sort_by_cached_key(|it| random.hash_one(it.s("Id")));
    let mut seen = HashSet::new();
    let mut cards = vec![];
    for it in &pool {
        let title = name_year(it.s("Name"), it.i("ProductionYear"));
        let Some(url) = item_url(it) else { continue };
        if !file_exists(it) || !seen.insert(title.to_lowercase()) {
            continue;
        }
        let mins = runtime(it, limit).unwrap();
        let desc = format!(
            "{mins} min · {}\n{}",
            it.a("Genres")
                .iter()
                .filter_map(Value::as_str)
                .take(3)
                .collect::<Vec<_>>()
                .join(" / "),
            pitch(it.s("Overview"))
        );
        cards.push(card(&title, &desc, Some(url)));
        if cards.len() == 3 {
            break;
        }
    }
    if cards.is_empty() {
        cards.push(card(
            "Movie night",
            "No playable films matched. Try a longer time limit or a different vibe.",
            None,
        ));
    }
    println!("{}", json!({"cards":cards}));
}

fn queue_state(row: &Value) -> String {
    let status = row.s("status");
    match (row.s("trackedDownloadState"), status) {
        ("importBlocked" | "importFailed", _) => "Import blocked",
        (_, "failed") => "Download failed",
        ("importPending", _) => "Downloaded · waiting to import",
        ("importing", _) => "Importing",
        (_, "completed") => "Downloaded · waiting for import",
        (_, "paused") => "Download paused",
        (_, "queued" | "delay" | "delayBeforeDownload") => "Queued",
        (_, "downloading") => {
            // Unknown size or missing counters aren't 100% (common for torrent packs).
            if let (Some(size), Some(left)) = (row["size"].as_f64(), row["sizeleft"].as_f64()) {
                if size > 0. && left >= 0. && left <= size {
                    let pct =
                        (100. * (1. - left / size))
                            .floor()
                            .min(if left > 0. { 99. } else { 100. });
                    let eta = row.s("timeleft");
                    return format!(
                        "Downloading · {pct:.0}%{}",
                        if eta.is_empty() {
                            String::new()
                        } else {
                            format!(" · ETA {eta}")
                        }
                    );
                }
            }
            "Downloading · progress not reported"
        }
        _ => "In download queue",
    }
    .into()
}

fn split_year(q: &str) -> (&str, Option<i64>) {
    if let Some((name, year)) = q.strip_suffix(')').and_then(|s| s.rsplit_once(" (")) {
        if year.len() == 4 && !name.is_empty() {
            if let Ok(y) = year.parse() {
                return (name, Some(y));
            }
        }
    }
    (q, None)
}

// Only the read-only title card uses this tolerance; never broaden a grab or delete.
fn without_article(lower: &str) -> &str {
    ["the ", "a ", "an "]
        .iter()
        .find_map(|p| lower.strip_prefix(p))
        .map(str::trim_start)
        .filter(|s| !s.is_empty())
        .unwrap_or(lower)
}

fn title_rank(candidate: &str, query_lower: &str) -> u8 {
    let name = candidate.to_lowercase();
    if name == query_lower {
        3
    } else if without_article(&name) == without_article(query_lower) {
        2
    } else if name.contains(query_lower) {
        1
    } else {
        0
    }
}

fn best_library_hits(
    hits: Vec<locate::Hit>,
    query_lower: &str,
    year: Option<i64>,
) -> Vec<locate::Hit> {
    let scored: Vec<_> = hits
        .into_iter()
        .filter(|h| year.is_none_or(|y| y == h.item.i("year")))
        .filter_map(|h| {
            let title = title_rank(h.item.s("title"), query_lower);
            let alias = h
                .item
                .a("alternateTitles")
                .iter()
                .map(|a| title_rank(a.s("title"), query_lower))
                .max()
                .unwrap_or(0);
            let score = if title == 3 {
                4
            } else {
                title.max(alias).max(u8::from(
                    h.item.s("titleSlug").to_lowercase().contains(query_lower),
                ))
            };
            (score > 0).then_some((score, h))
        })
        .collect();
    let best = scored.iter().map(|(score, _)| *score).max().unwrap_or(0);
    scored
        .into_iter()
        .filter(|(score, _)| *score == best)
        .map(|(_, h)| h)
        .collect()
}

fn jf_match(it: &Value, title: &str, year: Option<i64>, hit: Option<&locate::Hit>) -> bool {
    if let Some(h) = hit {
        let series = is_series(h.svc);
        if it.s("Type") != if series { "Series" } else { "Movie" } {
            return false;
        }
        let provider = if series { "Tvdb" } else { "Tmdb" };
        let id = h.item.i(if series { "tvdbId" } else { "tmdbId" });
        if id > 0 {
            if let Ok(other) = it["ProviderIds"].s(provider).parse::<i64>() {
                return id == other;
            }
        }
    }
    title_rank(it.s("Name"), &title.to_lowercase()) >= 2
        && year.is_none_or(|y| it.i("ProductionYear") == y)
}

fn lookup(q: &str) -> Value {
    let (q, year) = split_year(q.trim());
    if q.is_empty() {
        return card("Where?", "Enter a movie or series title.", None);
    }
    let lower = q.to_lowercase();
    let hits = best_library_hits(locate::locate_hits(without_article(&lower)), &lower, year);
    if hits.len() > 1 {
        let names = hits
            .iter()
            .take(8)
            .map(|h| name_year(h.item.s("title"), h.item.i("year")))
            .collect::<Vec<_>>();
        return card(
            "Which title?",
            &format!(
                "Try the full title and year, for example **{}**.\n{}",
                names[0],
                names.join(" · ")
            ),
            None,
        );
    }
    let hit = hits.first();
    let title = hit.map_or(q, |h| h.item.s("title"));
    let year = hit.map(|h| h.item.i("year")).filter(|y| *y > 0).or(year);
    let search = |term: &str| {
        jf(
            "/Items",
            &[
                ("SearchTerm", term),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Series"),
                ("Fields", "Path,ProviderIds"),
                ("Limit", "50"),
            ],
        )
    };
    let mut jf_items = search(title);
    if hit.is_none()
        && without_article(&lower) != lower
        && !jf_items
            .a("Items")
            .iter()
            .any(|it| jf_match(it, title, year, None))
    {
        jf_items = search(without_article(&lower));
    }
    // Metadata providers sometimes use a localized title (especially anime). Resolve by
    // provider id when a title search misses; never offer a similarly named remake.
    if !jf_items
        .a("Items")
        .iter()
        .any(|it| jf_match(it, title, year, hit))
    {
        if let Some(h) = hit {
            let series = is_series(h.svc);
            let key = if series { "tvdbId" } else { "tmdbId" };
            let provider = if series { "Tvdb" } else { "Tmdb" };
            if h.item.i(key) > 0 {
                jf_items = jf(
                    "/Items",
                    &[
                        (
                            "AnyProviderIdEquals",
                            &format!("{provider}.{}", h.item.i(key)),
                        ),
                        ("Recursive", "true"),
                        ("IncludeItemTypes", if series { "Series" } else { "Movie" }),
                        ("Fields", "Path,ProviderIds"),
                        ("Limit", "10"),
                    ],
                );
            }
        }
    }
    let mut lines = vec![];
    let mut url = None;
    let mut disk = false;
    let mut watch_title = name_year(title, year.unwrap_or(0));
    let mut matches: Vec<_> = jf_items
        .a("Items")
        .iter()
        .filter(|it| jf_match(it, title, year, hit))
        .collect();
    if hit.is_none() {
        let best = matches
            .iter()
            .map(|it| title_rank(it.s("Name"), &lower))
            .max()
            .unwrap_or(0);
        matches.retain(|it| title_rank(it.s("Name"), &lower) == best);
    }
    for it in matches {
        let ready = if it.s("Type") == "Series" {
            let eps = jf(
                &format!("/Shows/{}/Episodes", it.s("Id")),
                &[("Fields", "Path"), ("IsMissing", "false")],
            );
            let n = eps.a("Items").iter().filter(|e| file_exists(e)).count();
            (n > 0).then(|| {
                format!(
                    "Ready to watch · {n} episode{} in Jellyfin",
                    if n == 1 { "" } else { "s" }
                )
            })
        } else {
            file_exists(it).then(|| "Ready to watch in Jellyfin".into())
        };
        if let (Some(ready), Some(link)) = (ready, item_url(it)) {
            lines.push(ready);
            url = Some(link);
            watch_title = name_year(it.s("Name"), it.i("ProductionYear"));
            break;
        }
    }
    let mut coverage = vec![];
    let mut states = BTreeSet::new();
    if let Some(h) = hit {
        let id = h.item.i("id");
        let series = is_series(h.svc);
        if series {
            for s in policy::series_coverage(h.svc, id, Some(&h.item)).1 {
                disk |= s.files > 0;
                if s.season > 0 {
                    coverage.push(format!(
                        "S{} {}/{}",
                        s.season,
                        s.aired - s.missing.len() as i64 - s.unmon_missing,
                        s.aired
                    ));
                }
            }
        } else {
            disk = h.item.b("hasFile");
        }
        let queue = browse::queue_records(h.svc, 1000);
        for r in queue.a("records") {
            let owner = locate::rec_item_id(r, series);
            if owner == id || (owner == 0 && locate::name_matches(r.s("title"), title)) {
                states.insert(queue_state(r));
            }
        }
        if states.is_empty()
            && url.is_none()
            && browse::search_commands(h.svc, Some(id))
                .iter()
                .any(|c| matches!(c.s("status"), "started" | "queued"))
        {
            states.insert("Searching for a release".into());
        }
    }
    if states.is_empty() && url.is_none() {
        let sab = sab_api("queue", &[("limit", "500")], 12);
        for r in sab["queue"]
            .a("slots")
            .iter()
            .filter(|r| locate::name_matches(r.s("filename"), title))
        {
            states.insert(format!("Download queue · {}", r.s("status")));
        }
    }
    if disk && url.is_none() {
        lines.push("Imported to disk · not yet visible for playback".into());
    }
    lines.extend(states.into_iter().take(6));
    if lines.is_empty() {
        let mut msg = if hit.is_some() {
            "Tracked · nothing downloading or ready to watch"
        } else {
            "No matching download or playable title found"
        };
        if let Some(r) = hit.and_then(|h| {
            integrations::seerr_requests_for_ids(h.item.i("tmdbId"), h.item.i("tvdbId"))
                .into_iter()
                .next()
        }) {
            msg = match r.i("status") {
                1 => "Request pending approval",
                2 => "Request approved · waiting for a download",
                4 => "Request failed · nothing downloading",
                _ => msg,
            };
        }
        lines.push(msg.into());
    }
    if !coverage.is_empty() {
        lines.push(format!(
            "\nAired episodes on disk\n{}",
            coverage.join(" · ")
        ));
    }
    card(&watch_title, &lines.join("\n"), url)
}

pub fn where_card(args: &[String]) {
    println!("{}", json!({"cards":[lookup(&args.join(" "))]}));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_articles_with_exact_priority() {
        let hit = |title, year| locate::Hit {
            svc: "radarr",
            item: json!({"title":title,"year":year}),
        };
        let titles = || {
            vec![
                hit("Great Pretender", 2020),
                hit("The Great Pretender", 2018),
                hit("Pretender", 2010),
            ]
        };
        let preferred = best_library_hits(titles(), "the great pretender", None);
        assert_eq!(preferred.len(), 1);
        assert_eq!(preferred[0].item.i("year"), 2018);
        assert_eq!(
            best_library_hits(titles(), "the great pretender", Some(2020))[0]
                .item
                .s("title"),
            "Great Pretender"
        );
        assert_eq!(
            best_library_hits(titles(), "great pretender", None)[0]
                .item
                .i("year"),
            2020
        );
        assert_eq!(title_rank("The Thing", "thing"), 2);
        assert_eq!(title_rank("American Werewolf", "an american werewolf"), 2);
        assert_eq!(title_rank("A Simple Plan", "simple plan"), 2);
        assert_eq!(title_rank("Theater", "the ater"), 0);
        assert_eq!(
            title_rank("Great Pretender Returns", "the great pretender"),
            0
        );
    }
    #[test]
    fn exact_limit() {
        assert_eq!(
            runtime(&json!({"RunTimeTicks":60_000_000_000_i64}), Some(100)),
            Some(100)
        );
        assert_eq!(
            runtime(&json!({"RunTimeTicks":60_000_000_001_i64}), Some(100)),
            None
        );
        assert_eq!(runtime(&Value::Null, None), None);
    }
    #[test]
    fn no_false_ready_or_100() {
        assert_eq!(
            queue_state(&json!({"status":"downloading","size":0,"sizeleft":0})),
            "Downloading · progress not reported"
        );
        assert!(
            queue_state(&json!({"status":"downloading","size":10000,"sizeleft":1})).contains("99%")
        );
        assert_eq!(
            queue_state(&json!({"trackedDownloadState":"importBlocked","status":"completed"})),
            "Import blocked"
        );
    }
    #[test]
    fn match_identity() {
        let h = locate::Hit {
            svc: "radarr",
            item: json!({"tmdbId":12}),
        };
        assert!(!jf_match(
            &json!({"Type":"Movie","Name":"Hope","ProviderIds":{"Tmdb":"3"}}),
            "Hope",
            None,
            Some(&h)
        ));
        assert_eq!(split_year("Hope (2013)"), ("Hope", Some(2013)));
        assert!(!file_exists(
            &json!({"Type":"Movie","Path":"/no/such/file","MediaType":"Video"})
        ));
    }
}
