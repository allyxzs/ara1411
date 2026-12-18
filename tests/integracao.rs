use ara1411::grafico::grafico_svg;
use ara1411::json;
use ara1411::nucleo::{
    demo_input_json, format_countdown, milestones, parse_iso_minutes, plan_json, viewing_score,
};
use ara1411::web::PAGINA;
use std::collections::BTreeSet;

#[test]
fn iso_parsing_and_countdown() {
    let a = parse_iso_minutes("2026-12-18T12:00:00Z").unwrap();
    let b = parse_iso_minutes("2026-12-20T14:30:00Z").unwrap();
    assert_eq!(b - a, 2.0 * 1440.0 + 150.0);
    assert_eq!(format_countdown(b - a), "T-2d 02:30");
    assert_eq!(format_countdown(-75.0), "T+01:15");
    assert!(parse_iso_minutes("18/12/2026").is_err());
}

#[test]
fn viewing_score_rewards_clear_and_close() {
    assert!(viewing_score(6.0, 5.0, 10.0) > 95.0);
    assert!(viewing_score(900.0, 90.0, 50.0) < 20.0);
    assert!(viewing_score(18.0, 25.0, 14.0) > viewing_score(42.0, 60.0, 22.0));
}

#[test]
fn milestones_cover_countdown() {
    let miles = milestones();
    assert_eq!(miles.len(), 7);
    assert!(miles.iter().any(|(_, label)| label.contains("liftoff")));
}

#[test]
fn demo_plan_shape() {
    let value = json::parse(demo_input_json()).unwrap();
    let out = plan_json(&value).unwrap();
    let parsed = json::parse(&out).unwrap();
    assert_eq!(parsed.get("totalLaunches").and_then(|v| v.as_num()), Some(4.0));
    assert_eq!(parsed.get("upcoming").and_then(|v| v.as_num()), Some(3.0));
    assert_eq!(
        parsed.get("nextLaunch").and_then(|v| v.as_str()),
        Some("Maré Alta cargo")
    );
    // Deterministic.
    assert_eq!(out, plan_json(&value).unwrap());
}

#[test]
fn single_launch_plan() {
    let value = json::parse(
        r#"{"name":"X","vehicle":"V","site":"S","liftoffIso":"2026-12-20T14:30:00Z",
            "distanceKm":18,"cloudCoverPct":25,"windKmh":14,
            "referenceIso":"2026-12-18T12:00:00Z"}"#,
    )
    .unwrap();
    let out = plan_json(&value).unwrap();
    assert!(out.contains("\"countdown\":\"T-2d 02:30\""));
    assert!(out.contains("\"nextScore\""));
}

#[test]
fn grafico_deterministic() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("Viewing score"));
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let marker = format!("\"{lang}\":");
    let start = PAGINA.find(&marker).expect("dictionary present") + marker.len();
    let rest = &PAGINA[start..];
    let open = rest.find('{').unwrap();
    let close = rest.find('}').unwrap();
    let body = &rest[open + 1..close];
    let mut keys = BTreeSet::new();
    for part in body.split(',') {
        if let Some((k, _)) = part.split_once(':') {
            keys.insert(k.trim().trim_matches('"').to_string());
        }
    }
    keys
}

#[test]
fn trilingual_dictionaries_share_keys() {
    let en = dict_keys("en");
    assert!(en.len() >= 15, "keys: {en:?}");
    assert_eq!(en, dict_keys("pt"));
    assert_eq!(en, dict_keys("es"));
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGINA.contains(want), "page missing {want}");
    }
}

#[test]
fn readmes_exist_and_link() {
    let en = std::fs::read_to_string("README.md").unwrap();
    for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
        assert!(en.contains(link), "README.md missing {link}");
    }
    assert!(std::path::Path::new("README.pt-BR.md").exists());
    assert!(std::path::Path::new("README.es.md").exists());
}
