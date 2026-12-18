//! Rocket Launch Diary core: countdowns, milestones, viewing score.

use crate::json::{escape, Value};

#[derive(Debug, Clone)]
pub struct Launch {
    pub name: String,
    pub vehicle: String,
    pub site: String,
    pub liftoff_iso: String,
    pub distance_km: f64,
    pub cloud_cover_pct: f64,
    pub wind_kmh: f64,
}

/// Days from civil date (Howard Hinnant's algorithm), proleptic Gregorian.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Parse "YYYY-MM-DDTHH:MM:SSZ" (seconds optional) to epoch minutes (f64).
pub fn parse_iso_minutes(text: &str) -> Result<f64, String> {
    let t = text.trim().trim_end_matches('Z');
    let (date, time) = t.split_once('T').ok_or("ISO time must contain 'T'")?;
    let mut dp = date.split('-');
    let y: i64 = dp.next().and_then(|s| s.parse().ok()).ok_or("bad year")?;
    let m: i64 = dp.next().and_then(|s| s.parse().ok()).ok_or("bad month")?;
    let d: i64 = dp.next().and_then(|s| s.parse().ok()).ok_or("bad day")?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err("date out of range".into());
    }
    let mut tp = time.split(':');
    let hh: f64 = tp.next().and_then(|s| s.parse().ok()).ok_or("bad hour")?;
    let mm: f64 = tp.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let ss: f64 = tp.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    if !(0.0..24.0).contains(&hh) || !(0.0..60.0).contains(&mm) {
        return Err("time out of range".into());
    }
    Ok(days_from_civil(y, m, d) as f64 * 1440.0 + hh * 60.0 + mm + ss / 60.0)
}

/// Format a signed minute delta as T-2d 04:30 / T+01:15.
pub fn format_countdown(delta_min: f64) -> String {
    let sign = if delta_min >= 0.0 { "T-" } else { "T+" };
    let total = delta_min.abs().round() as i64;
    let (days, rem) = (total / 1440, total % 1440);
    if days > 0 {
        format!("{sign}{days}d {:02}:{:02}", rem / 60, rem % 60)
    } else {
        format!("{sign}{:02}:{:02}", rem / 60, rem % 60)
    }
}

/// Generic planning milestones: (minutes before liftoff, label).
pub fn milestones() -> Vec<(f64, &'static str)> {
    vec![
        (4320.0, "T-3d: confirm official schedule and travel plan"),
        (1440.0, "T-24h: weather briefing, charge cameras, pick viewing spot"),
        (240.0, "T-4h: propellant loading typically begins (operator-dependent)"),
        (60.0, "T-1h: final checks; arrive and settle at the viewing spot"),
        (10.0, "T-10min: terminal count; eyes up, phone down"),
        (0.0, "T-0: liftoff"),
        (-8.0, "T+8min: typical stage separation / MECO window (vehicle-dependent)"),
    ]
}

/// Viewing score 0..100 from distance, cloud cover and wind.
pub fn viewing_score(distance_km: f64, cloud_cover_pct: f64, wind_kmh: f64) -> f64 {
    let mut score = 100.0;
    score -= cloud_cover_pct.clamp(0.0, 100.0) * 0.55;
    score -= (wind_kmh.max(0.0) - 15.0).max(0.0) * 0.8;
    // Distance: full marks inside 10 km, fading to a livestream by ~300 km.
    if distance_km > 10.0 {
        score -= ((distance_km - 10.0) / 290.0).min(1.0) * 45.0;
    }
    (score.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

pub fn viewing_notes(launch: &Launch, score: f64) -> Vec<String> {
    let mut notes = Vec::new();
    if launch.distance_km <= 25.0 {
        notes.push("Close enough to feel the rumble; bring ear protection for kids".into());
    } else if launch.distance_km <= 120.0 {
        notes.push("The plume and contrail will be the show; binoculars help".into());
    } else {
        notes.push("Too far for the pad: plan on the livestream plus a sky watch for the contrail".into());
    }
    if launch.cloud_cover_pct >= 60.0 {
        notes.push("Heavy cloud: expect to hear more than you see; check the forecast again at T-24h".into());
    } else if launch.cloud_cover_pct >= 30.0 {
        notes.push("Broken cloud can make a dramatic backdrop if the pad stays clear".into());
    } else {
        notes.push("Mostly clear: best chance for a full ascent view".into());
    }
    if launch.wind_kmh >= 35.0 {
        notes.push("Strong wind is a common scrub reason; have a backup day in mind".into());
    }
    if score >= 75.0 {
        notes.push("Verdict: worth the trip".into());
    } else if score >= 45.0 {
        notes.push("Verdict: go if it is easy; keep expectations flexible".into());
    } else {
        notes.push("Verdict: watch the stream, save the trip for a better window".into());
    }
    notes
}

fn launch_from_value(v: &Value) -> Result<Launch, String> {
    let text = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let num = |k: &str| v.get(k).and_then(|x| x.as_num()).unwrap_or(0.0);
    let launch = Launch {
        name: text("name"),
        vehicle: text("vehicle"),
        site: text("site"),
        liftoff_iso: text("liftoffIso"),
        distance_km: num("distanceKm"),
        cloud_cover_pct: num("cloudCoverPct"),
        wind_kmh: num("windKmh"),
    };
    if launch.name.is_empty() {
        return Err("launch name is required".into());
    }
    parse_iso_minutes(&launch.liftoff_iso)?;
    if launch.distance_km < 0.0 || !(0.0..=100.0).contains(&launch.cloud_cover_pct) {
        return Err("distanceKm/cloudCoverPct out of range".into());
    }
    Ok(launch)
}

fn launch_json(launch: &Launch, reference_min: f64) -> String {
    let liftoff_min = parse_iso_minutes(&launch.liftoff_iso).unwrap_or(0.0);
    let delta = liftoff_min - reference_min;
    let score = viewing_score(launch.distance_km, launch.cloud_cover_pct, launch.wind_kmh);
    let notes: Vec<String> = viewing_notes(launch, score)
        .iter()
        .map(|n| format!("\"{}\"", escape(n)))
        .collect();
    let miles: Vec<String> = milestones()
        .iter()
        .map(|(before, label)| {
            let state = if delta >= *before { "pending" } else { "passed" };
            format!(
                "{{\"at\":\"{}\",\"label\":\"{}\",\"state\":\"{}\"}}",
                format_countdown(*before),
                escape(label),
                state
            )
        })
        .collect();
    format!(
        "{{\"name\":\"{}\",\"vehicle\":\"{}\",\"site\":\"{}\",\"liftoffIso\":\"{}\",         \"countdown\":\"{}\",\"minutesToLiftoff\":{},\"status\":\"{}\",         \"distanceKm\":{},\"cloudCoverPct\":{},\"windKmh\":{},\"score\":{},         \"milestones\":[{}],\"notes\":[{}]}}",
        escape(&launch.name),
        escape(&launch.vehicle),
        escape(&launch.site),
        escape(&launch.liftoff_iso),
        format_countdown(delta),
        (delta * 10.0).round() / 10.0,
        if delta >= 0.0 { "upcoming" } else { "flown" },
        launch.distance_km,
        launch.cloud_cover_pct,
        launch.wind_kmh,
        score,
        miles.join(","),
        notes.join(",")
    )
}

/// Plan a whole log: {"referenceIso": ..., "launches": [...]} -> JSON string.
/// A single launch object (with referenceIso) is also accepted.
pub fn plan_json(input: &Value) -> Result<String, String> {
    let reference_iso = input
        .get("referenceIso")
        .and_then(|v| v.as_str())
        .ok_or("referenceIso is required")?;
    let reference_min = parse_iso_minutes(reference_iso)?;
    let launches: Vec<Launch> = match input.get("launches").and_then(|v| v.as_arr()) {
        Some(items) => items.iter().map(launch_from_value).collect::<Result<_, _>>()?,
        None => vec![launch_from_value(input)?],
    };
    if launches.is_empty() {
        return Err("launches must not be empty".into());
    }
    let mut sorted = launches.clone();
    sorted.sort_by(|a, b| {
        parse_iso_minutes(&a.liftoff_iso)
            .unwrap_or(0.0)
            .partial_cmp(&parse_iso_minutes(&b.liftoff_iso).unwrap_or(0.0))
            .unwrap()
    });
    let next = sorted
        .iter()
        .find(|l| parse_iso_minutes(&l.liftoff_iso).unwrap_or(0.0) >= reference_min);
    let (next_name, next_score) = match next {
        Some(l) => (
            format!("\"{}\"", escape(&l.name)),
            viewing_score(l.distance_km, l.cloud_cover_pct, l.wind_kmh),
        ),
        None => ("null".to_string(), 0.0),
    };
    let upcoming = sorted
        .iter()
        .filter(|l| parse_iso_minutes(&l.liftoff_iso).unwrap_or(0.0) >= reference_min)
        .count();
    let items: Vec<String> = sorted.iter().map(|l| launch_json(l, reference_min)).collect();
    Ok(format!(
        "{{\"referenceIso\":\"{}\",\"totalLaunches\":{},\"upcoming\":{},         \"nextLaunch\":{},\"nextScore\":{},\"launches\":[{}],         \"notes\":[\"Milestones are generic planning reminders; confirm the official schedule.\"]}}",
        escape(reference_iso),
        sorted.len(),
        upcoming,
        next_name,
        next_score,
        items.join(",")
    ))
}

pub fn demo_input_json() -> &'static str {
    r#"{"referenceIso":"2026-12-18T12:00:00Z","launches":[
      {"name":"Aurora-1 cubesat","vehicle":"Falcon-class","site":"Alcântara","liftoffIso":"2026-12-20T14:30:00Z","distanceKm":18,"cloudCoverPct":25,"windKmh":14},
      {"name":"Maré Alta cargo","vehicle":"Electron-class","site":"Alcântara","liftoffIso":"2026-12-19T03:05:00Z","distanceKm":42,"cloudCoverPct":60,"windKmh":22},
      {"name":"Cerrado weather sat","vehicle":"Vega-class","site":"Kourou","liftoffIso":"2026-12-27T01:20:00Z","distanceKm":900,"cloudCoverPct":10,"windKmh":8},
      {"name":"Pampa sounding rocket","vehicle":"Suborbital","site":"Barreira do Inferno","liftoffIso":"2026-12-17T15:00:00Z","distanceKm":6,"cloudCoverPct":5,"windKmh":10}]}"#
}
