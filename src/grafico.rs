//! Deterministic SVG: viewing-score bars for the demo log.

use crate::json;
use crate::nucleo::{parse_iso_minutes, viewing_score};

pub fn grafico_svg() -> String {
    let input = json::parse(crate::nucleo::demo_input_json()).expect("demo json");
    let reference = parse_iso_minutes("2026-12-18T12:00:00Z").unwrap();
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 460\" font-family=\"sans-serif\">\n");
    out.push_str("<rect width=\"900\" height=\"460\" fill=\"#0b1020\"/>\n");
    out.push_str("<text x=\"40\" y=\"46\" fill=\"#e8ecf8\" font-size=\"24\" font-weight=\"bold\">Viewing score by launch (demo log)</text>\n");
    out.push_str("<text x=\"40\" y=\"76\" fill=\"#9aa7c7\" font-size=\"16\">distance + cloud + wind, 0-100 · reference 2026-12-18 12:00 UTC</text>\n");
    if let Some(items) = input.get("launches").and_then(|v| v.as_arr()) {
        for (i, item) in items.iter().enumerate() {
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("?");
            let score = viewing_score(
                item.get("distanceKm").and_then(|v| v.as_num()).unwrap_or(0.0),
                item.get("cloudCoverPct").and_then(|v| v.as_num()).unwrap_or(0.0),
                item.get("windKmh").and_then(|v| v.as_num()).unwrap_or(0.0),
            );
            let liftoff = item.get("liftoffIso").and_then(|v| v.as_str()).unwrap_or("");
            let flown = parse_iso_minutes(liftoff).unwrap_or(0.0) < reference;
            let x = 70 + i * 205;
            let h = score / 100.0 * 250.0;
            let y = 370.0 - h;
            let color = if flown { "#64748b" } else { "#f97316" };
            out.push_str(&format!(
                "<rect x=\"{x}\" y=\"{y:.1}\" width=\"140\" height=\"{h:.1}\" rx=\"10\" fill=\"{color}\"/>\n"
            ));
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{:.1}\" fill=\"#ffedd5\" font-size=\"19\" font-weight=\"bold\" text-anchor=\"middle\">{score:.0}</text>\n",
                x + 70,
                y - 10.0
            ));
            let short: String = name.chars().take(20).collect();
            out.push_str(&format!(
                "<text x=\"{}\" y=\"396\" fill=\"#9aa7c7\" font-size=\"14\" text-anchor=\"middle\">{short}{}</text>\n",
                x + 70,
                if flown { " (flown)" } else { "" }
            ));
        }
    }
    out.push_str("<line x1=\"40\" y1=\"370\" x2=\"870\" y2=\"370\" stroke=\"#f97316\" stroke-width=\"3\"/>\n</svg>\n");
    out
}
