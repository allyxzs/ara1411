# ARA 1411 · Rocket Launch Diary

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo">

**Cada despegue, registrado y en cuenta atrás.**

## Qué hace

Rocket Launch Diary guarda un diario local de los lanzamientos que te importan y convierte cada registro en un plan de cuenta atrás: tiempo hasta el despegue desde tu momento de referencia, hitos genéricos de T-menos y una nota de observación según tu distancia a la plataforma, nubes y viento — con notas de qué mirar.

- Cuenta atrás T-menos/T-más y línea de hitos por lanzamiento
- Nota de observación por distancia, nubes y viento, con notas
- Resumen del diario por vehículo/sitio; interfaz trilingüe EN/PT/ES, CLI y API

## Demostración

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

## Cómo ejecutarlo

```sh
./bin/ara1411 demo
./bin/ara1411 plan ejemplo/lancamentos.json
./bin/ara1411 serve   # http://127.0.0.1:14110
make check
```

The web interface is complete in English (default), Portuguese and Spanish — use the EN/PT/ES selector; your preference is saved locally. CLI accepts `--lang en|pt|es`.

## API local

`GET /api/health` · `GET /api/demo` · `POST /api/plan` (JSON entra, JSON sale).

## Pruebas

`make check` ejecuta la suite completa (núcleo, diccionarios trilingües de la interfaz con claves idénticas, enlaces de los README), regenera `assets/grafico.svg` y lo compara byte a byte, y luego ejecuta la demo y el comando principal con el ejemplo incluido.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:14110`, sin red externa, sin CDN, sin telemetría, cero dependencias (solo biblioteca estándar). Tus datos nunca salen de tu máquina.

## Límites honestos

Los hitos son recordatorios genéricos de planificación, no el procedimiento real de cuenta atrás de ningún operador, y los horarios cambian a menudo — confirma siempre el calendario oficial y las normas de seguridad con el proveedor y las autoridades locales antes de viajar o acercarte a un sitio.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
