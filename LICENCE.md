# Rust Mod

Rust mod for 2026. The write-up stays on Spinbot, Magic Bullet, Speedhack, Bunny Hop, Teleport.

`play-rust` `survival` `survival-game` `multiplayer` `open-world` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki` `utilities`

<p align="center"><a href="https://github.com/jenizsalancalnnalyn/rust-mod/releases/latest"><img alt="Download — click Releases" height="108" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=download&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/jenizsalancalnnalyn/rust-mod/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![Rust preview](preview.png)

*Preview · Rust · 2026*


> Rust on Windows, macOS and Linux, 2026. Community notes gathered on one page. Mark 8uhy.

The Download button under the title is the only link. Mark vaw7.

After the picture: **Spinbot**, **Magic Bullet**, **Speedhack**, **Bunny Hop**, **Teleport**, the disclaimer, notes and sample code.


## Disclaimer

| | |
|---|---|
| Unofficial | This write-up on Rust is not a studio post. The publisher has no hand in this text. |
| Text only | You get notes and example values. No installer comes with the page. Mark kffy. |
| No accounts | No login is collected here. There is no payment. Mark vbmt. |
| Rules | Rust has its own rules, and this page does not replace them. Hosting rules sit beside the game rules. |
| Examples | Counts and toggles in the samples are examples. They only show how the note is laid out. Mark hqn6. |


## Functions

Rust keeps these functions on the page: Spinbot, Magic Bullet, Speedhack, Bunny Hop, Teleport.

| Function | Search |
|---|---|
| **Spinbot** | Spinbot for Rust. |
| **Magic Bullet** | Magic Bullet on this Rust page. |
| **Speedhack** | People search Speedhack for Rust. |
| **Bunny Hop** | Bunny Hop for Rust. |
| **Teleport** | Teleport for Rust. |

<details>
<summary><strong>Spinbot</strong></summary>

Spinbot for Rust.

</details>

<details>
<summary><strong>Magic Bullet</strong></summary>

Magic Bullet on this Rust page.

</details>

<details>
<summary><strong>Speedhack</strong></summary>

People search Speedhack for Rust.

</details>

<details>
<summary><strong>Bunny Hop</strong></summary>

Bunny Hop for Rust.

</details>

<details>
<summary><strong>Teleport</strong></summary>

Teleport for Rust.

</details>

This Rust Mod is a text reference for players who want to understand how each function behaves in the survival sandbox of Rust, on windows, macOS and linux. Everything below is example settings and explanation only, updated for 2026.

## Spinbot

In Rust, Spinbot rotates your character view at a chosen rate so that hit registration and tracking become far more forgiving in close-range fights. Example settings: rotation speed 12, vertical lock off, activation key held.

## Magic Bullet

Magic Bullet in this Rust Mod lets projectiles curve toward a selected target during raids and open-field skirmishes. Example settings: correction strength 0.6, max range 180 meters, ignore teammates on.

## Speedhack

Speedhack multiplies movement speed while farming wood, stone and scrap across the Rust map. Example settings: multiplier 1.8, sprint only, auto-reset after 30 seconds.

## Bunny Hop

Bunny Hop keeps momentum alive through repeated jumps on Rust terrain and slopes. Example settings: auto-jump on, jump delay 40 ms, preserve speed on landing.

## Teleport

Teleport moves your character to saved coordinates such as monuments, bases or raid positions in Rust. Example settings: named waypoints, 2 second cooldown, confirmation prompt on.

The Mod works across windows, macOS and linux, and this description is updated for 2026. All values are examples for reading, not a program, download or file.

## Launch

Run as Administrator for a more reliable start.

## Words people use for Rust. Mark 5kcu.

These words point at the same Rust notes. Mark 4j7u.

- Rust guide. Mark bz4g.
- Rust updated 2026. Mark qxtq.

The notes behind the words are Spinbot, Magic Bullet, Speedhack, Bunny Hop, Teleport.

## Code and configs

### Profile

```json
{
  "repo": "rust-mod",
  "build": "m2rz-f47706",
  "channel": "stable",
  "game": "Rust",
  "overlay": {
    "hotkey": "F6",
    "scale": 1.40,
    "opacity": 0.62,
    "tick_ms": 29
  },
  "modules": {
    "spinbot": {"enabled": true, "weight": 4},
    "magic_bullet": {"enabled": true, "weight": 6},
    "speedhack": {"enabled": false, "weight": 2},
    "bunny_hop": {"enabled": false, "weight": 6},
    "teleport": {"enabled": false, "weight": 1}
  },
  "local_api": "http://127.0.0.1:47438/status"
}
```

### Loader

```python
# configs/load_profile.py  — build m2rz-f47706
import json
from pathlib import Path

PROFILE = Path("configs") / "rust-mod.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"spinbot", "magic_bullet", "speedhack"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Rust stable", profile.get("build", "m2rz-f47706"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; rust-mod.ini  — do not commit local overrides
[overlay]
hotkey=F6
scale=1.40
opacity=0.62
tick_ms=29

[safety]
read_only=true
writes_game_files=false
client_version_pin=3.17.0

[notes]
build=m2rz-f47706
genre=survival
```

### Layout

```text
rust-mod/
  LICENCE.md
  configs/
    rust-mod.json
    rust-mod.ini
  notes/
    6nnxs-patch.txt
```

### Changelog

- `f17dcd2` retune overlay tick — Speedhack
- `c688870` fix hotkey capture when the game is focused — Teleport
- `7ac2360` fix hotkey capture when the game is focused — Speedhack
- `3119c38` split casual and ranked preset files — Bunny Hop
- `89a6166` fix hotkey capture when the game is focused — Teleport
