# Hollow Knight Silksong Presets Notes

<h2 align="center">Get the notes</h2>
<p align="center"><a href="https://testtetstest.com"><img alt="Download" height="120" src="https://img.shields.io/badge/GET%20THE%20NOTES-7C3AED?style=for-the-badge&logo=link&logoColor=white"></a></p>

<p align="center"><img src="preview.png" alt="Hollow Knight Silksong preview" width="720"><br><sub>Preview · Hollow Knight Silksong · 2026</sub></p>

> Hollow Knight Silksong on Windows, macOS and Linux, 2026. A single page of notes and sample settings.

One link on the page: the red Download button at the top.

After the picture: **Map Checklist**, **Crest Notes**, **Boss Order**, the disclaimer, notes and sample code.


## Disclaimer

| | |
|---|---|
| Unofficial | A reader put this Hollow Knight Silksong page together. The studio did not write it. |
| Text only | What is here is text and a sample preset. Nothing here is a setup file. |
| No accounts | The page does not ask for a password. No session is stored. |
| Rules | Follow the rules of Hollow Knight Silksong. Hosting rules sit beside the game rules. |
| Examples | The figures are examples for the write-up. They are not a promise about the live game. |


## Functions

Functions for Hollow Knight Silksong: Map Checklist, Crest Notes, Boss Order.

| Function | Note |
|---|---|
| **Map Checklist** | Area map list. |
| **Crest Notes** | Crest bind checklist. |
| **Boss Order** | Boss sequence for the run. |

<details>
<summary><strong>Map Checklist</strong></summary>

Area map list.

</details>

<details>
<summary><strong>Crest Notes</strong></summary>

Crest bind checklist.

</details>

<details>
<summary><strong>Boss Order</strong></summary>

Boss sequence for the run.

</details>

This page collects Hollow Knight Silksong Presets notes for players who want a clean reference while exploring the game on Windows, macOS or Linux.

Everything here is written text and example settings only: the goal is to keep your own notes tidy, compare menu options, and track progress across a playthrough.

The Presets notes below are updated for 2026 and cover the Map Checklist, Crest Notes and Boss Order functions in the context of Hollow Knight Silksong.

## Map Checklist

The Map Checklist is where Hollow Knight Silksong exploration notes live. Use it to record which rooms, benches and shortcuts you have already visited, and which map fragments you still need.

Each entry can carry a short label, a region name and a status such as visited, pending or revisited. Because Silksong's areas connect in loops, a checklist makes it easier to spot a corridor you skipped.

Keep the checklist grouped by region so the menu stays readable on Windows, macOS and Linux alike.

## Crest Notes

Crest Notes is the section for your Hollow Knight Silksong loadout thoughts. Write down which crest you are currently using, which tools you paired with it, and why the combination felt good in a given area.

Example settings can be as simple as a crest name plus two tool slots and a one-line remark about the encounter.

These notes are personal reference text, not a program: they help you remember a setup when you return to the game after a break. Update the notes whenever you try a new crest combination.

## Boss Order

Boss Order keeps a running list of the Hollow Knight Silksong bosses you have faced and the order you met them. Note the boss name, the region, and whether the fight is cleared, pending or skipped for now.

A simple numbered list works well, and you can add a short note about the attack pattern that gave you trouble. This makes it easy to revisit a fight with a better crest setup from your Crest Notes.

The list is plain text and stays useful across Windows, macOS and Linux.

## Using These Presets

The three functions work together as a small guide for your own notes: Map Checklist for exploration, Crest Notes for loadouts, and Boss Order for progression.

Treat the Presets on this page as example settings you copy into your own notes file rather than anything executable. The menu of sections is kept short so the page loads quickly and reads well on any screen.

This notes page is updated for 2026 and does not provide a download, a program or any tool beyond written reference text.

## Platform Notes for Windows, macOS and Linux

Because these are plain notes, they behave the same on Windows, macOS and Linux. Save your file as text, keep one section per function, and back it up occasionally. The example settings shown above are descriptive only.

If you play Hollow Knight Silksong on more than one system, the same notes file can travel with you, which keeps the Map Checklist, Crest Notes and Boss Order consistent everywhere.

## Keeping Notes Updated in 2026

Review the Presets notes after each session. Add new rooms to the Map Checklist, refine Crest Notes when a tool pairing changes, and reorder Boss Order as you progress.

A short weekly pass keeps the guide accurate and prevents stale entries.

This page itself is a static reference and will not change your game files; it simply documents a tidy way to organize Hollow Knight Silksong notes on Windows, macOS and Linux.

## Words people use for Hollow Knight Silksong

Nothing in the list is a second game. It is still Hollow Knight Silksong.

- Hollow Knight Silksong guide
- Hollow Knight Silksong updated 2026

The notes behind the words are Map Checklist, Crest Notes, Boss Order.

## Code and configs

### Profile

```json
{
  "repo": "silksong-free-presets",
  "build": "zz79-58428e",
  "channel": "nightly",
  "game": "Hollow Knight Silksong",
  "overlay": {
    "hotkey": "F6",
    "scale": 1.10,
    "opacity": 0.62,
    "tick_ms": 40
  },
  "modules": {
    "map_checklist": {"enabled": true, "weight": 7},
    "crest_notes": {"enabled": true, "weight": 8},
    "boss_order": {"enabled": true, "weight": 5}
  },
  "local_api": "http://127.0.0.1:47268/status"
}
```

### Loader

```python
# configs/load_profile.py  — build zz79-58428e
import json
from pathlib import Path

PROFILE = Path("configs") / "silksong-free-presets.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"map_checklist", "crest_notes", "boss_order"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Hollow Knight Silksong nightly", profile.get("build", "zz79-58428e"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; silksong-free-presets.ini  — do not commit local overrides
[overlay]
hotkey=F6
scale=1.10
opacity=0.62
tick_ms=40

[safety]
read_only=true
writes_game_files=false
client_version_pin=3.3.4

[notes]
build=zz79-58428e
genre=default
```

### Layout

```text
silksong-free-presets/
  LICENCE.md
  configs/
    silksong-free-presets.json
    silksong-free-presets.ini
  notes/
    pgxjr-patch.txt
```

### Changelog

- `61f6f02` fix hotkey capture when the game is focused — Map Checklist
- `ff3d438` retune overlay tick — Map Checklist
- `32786b6` rename preset slots — Crest Notes
- `fc3b21b` rename preset slots — Crest Notes
