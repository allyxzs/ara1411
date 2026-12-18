# ARA 1411 · Rocket Launch Diary

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo">

**Cada decolagem, registrada e em contagem regressiva.**

## O que faz

O Rocket Launch Diary mantém um diário local dos lançamentos que importam para você e transforma cada registro num plano de contagem regressiva: tempo até a decolagem a partir do seu momento de referência, marcos genéricos de T-menos e uma nota de observação pela sua distância da plataforma, nuvens e vento — com notas do que observar.

- Contagem T-menos/T-mais e linha de marcos por lançamento
- Nota de observação por distância, nuvens e vento, com notas
- Resumo do diário por veículo/local; interface trilíngue EN/PT/ES, CLI e API

## Demonstração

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

## Como rodar

```sh
./bin/ara1411 demo
./bin/ara1411 plan exemplo/lancamentos.json
./bin/ara1411 serve   # http://127.0.0.1:14110
make check
```

The web interface is complete in English (default), Portuguese and Spanish — use the EN/PT/ES selector; your preference is saved locally. CLI accepts `--lang en|pt|es`.

## API local

`GET /api/health` · `GET /api/demo` · `POST /api/plan` (JSON entra, JSON sai).

## Testes

`make check` roda a suíte completa (núcleo, dicionários trilíngues da interface com chaves idênticas, links dos READMEs), regenera `assets/grafico.svg` e compara byte a byte, depois roda a demo e o comando principal no exemplo incluído.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:14110`, sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão). Suas entradas nunca saem da sua máquina.

## Limites honestos

Os marcos são lembretes genéricos de planejamento, não o procedimento real de contagem de nenhum operador, e horários de lançamento mudam com frequência — confirme sempre a agenda oficial e as regras de segurança com o provedor do lançamento e autoridades locais antes de viajar ou se aproximar de um local.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
