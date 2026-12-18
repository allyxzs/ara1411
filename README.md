# ARA 1411 · Rocket Launch Diary

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo">

**Every liftoff, logged and counted down.**

## What it does

Rocket Launch Diary keeps a local log of launches you care about and turns each entry into a countdown plan: time to liftoff from your reference moment, generic T-minus milestones, and a viewing score from your distance to the pad, cloud cover and wind — with notes on what to watch for.

- Countdown T-minus/T-plus and milestone timeline per launch
- Viewing score from distance, cloud cover and wind, with notes
- Log summary by vehicle/site; trilingual EN/PT/ES UI, CLI and API

## Demo

`./bin/ara1411 demo` — deterministic, offline, fixed reference data:

```json
{
  "referenceIso": "2026-12-18T12:00:00Z",
  "totalLaunches": 4,
  "upcoming": 3,
  "nextLaunch": "Maré Alta cargo",
  "nextScore": 56.4,
  "launches": [
    {
      "name": "Pampa sounding rocket",
      "vehicle": "Suborbital",
      "site": "Barreira do Inferno",
      "liftoffIso": "2026-12-17T15:00:00Z",
      "countdown": "T+21:00",
      "minutesToLiftoff": -1260,
      "status": "flown",
      "distanceKm": 6,
      "cloudCoverPct": 5,
      "windKmh": 10,
      "score": 97.3,
      "milestones": [
        {
          "at": "T-3d 00:00",
          "label": "T-3d: confirm official schedule and travel plan",
          "state": "passed"
        },
        {
          "at": "T-1d 00:00",
          "label": "T-24h: weather briefing, charge cameras, pick viewing spot",
          "state": "passed"
        },
        {
          "at": "T-04:00",
          "label": "T-4h: propellant loading typically begins (operator-dependent)",
          "state": "passed"
        },
        {
          "at": "T-01:00",
          "label": "T-1h: final checks; arrive and settle at the viewing spot",
          "state": "passed"
        },
        {
          "at": "T-00:10",
          "label": "T-10min: terminal count; eyes up, phone down",
          "state": "passed"
        },
        {
          "at": "T-00:00",
          "label": "T-0: liftoff",
          "state": "passed"
        },
        {
          "at": "T+00:08",
          "label": "T+8min: typical stage separation / MECO window (vehicle-dependent)",
          "state": "passed"
        }
  … (full output: ./bin/ara1411 demo)
```

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Run it

```sh
./bin/ara1411 demo
./bin/ara1411 plan exemplo/lancamentos.json
./bin/ara1411 serve   # http://127.0.0.1:14110
make check
```

The web interface is complete in English (default), Portuguese and Spanish — use the EN/PT/ES selector; your preference is saved locally. CLI accepts `--lang en|pt|es`.

## Local API

`GET /api/health` · `GET /api/demo` · `POST /api/plan` (JSON in, JSON out).

## Tests

`make check` runs the full test suite (core logic, trilingual UI dictionaries with identical keys, README links), regenerates `assets/grafico.svg` and diffs it byte-for-byte, then runs the demo and the main command on the bundled example.

## Privacy

Local-first and private: the server binds only to `127.0.0.1:14110`, no external network, no CDN, no telemetry, zero dependencies (standard library only). Your inputs never leave your machine.

## Honest limits

Milestones are generic planning reminders, not any operator's real countdown procedure, and launch times change often — always confirm the official schedule and range safety rules with the launch provider and local authorities before travelling or approaching a site.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
