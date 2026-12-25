# Sunset on Horizon Android

`client/sunset-android/` is a separate Android build of Sunset for
[Rayan-XOO/horizon](https://github.com/Rayan-XOO/horizon), ABI 4,
`android-v0.4.9.6` (`82b5f29c715321600305db6f025c49e2a1e6fda5`). It uses that
fork's native `horizon-mod-sdk`; the resulting `.hmod` contains an
`aarch64-linux-android` library, not the WASM component used by
GoyDevv/Horizon-Android v1.0.1. The two `.hmod` formats are not interchangeable.

The Android port currently implements a mobile HUD for coordinates, facing,
dimension, time, health, food, held item and the targeted block; persistent
toggles; a touch-operated settings screen; `/sunset` and `/coords`; and a
flight-speed option that only changes speed while the game already reports
the player as flying. Defaults and settings are kept in the mod's private
storage.

## Build and install

Use the Android NDK and `cargo-ndk`, then run:

```sh
client/sunset-android/build-android.sh
```

The output is `client/sunset-android/target/horizon-mod/sunset.hmod`. It
includes the compiled library, source manifests, Sunset's license, and license
notices/files for the resolved Rust dependencies. Install the bundle with
Horizon Android's **Profile > Install a mod** or open/share the file with the
app, then enable Sunset under **Options > Mods**. The build is pinned to the
ABI-4 SDK at the release commit above and targets arm64 only.

In game, `/sunset menu` opens the touch menu; `/sunset help` lists commands.
The right-shift binding is also registered where the device exposes that key.

## Port coverage

The SDK is broader than the simple native ABI: it exposes player/clock/held-item
snapshots, block raycasts and column reads, custom UI and key events, HUD
panels, post-process shaders, atlas lookups, storage, commands, sounds, camera
shake, flight speed, player push/carry, and permission-gated block edits. The
Android build uses the SDK's stable game/HUD/storage/command/world calls and
opts into its experimental UI and input capabilities.

Sunset's desktop implementation uses source-level hooks and data unavailable
to this SDK. These feature groups are not ported:

| Sunset feature group | Android status | Missing game access |
|---|---|---|
| Combat automation (Aura, Trigger Bot, Criticals, Auto Mace, Backtrack) | Not available | Entity list/attributes, attack-action control, packet observation and cancellation |
| Anti-cheat and packet tools (Client Spoofer, Packet Mine, Server Scan, Debug Report) | Not available | Connection and packet hooks; the SDK only exposes a limited player snapshot and commands |
| Movement bypasses (Speed modes, No Fall, Spider, Step, Elytra Fly, knockback control) | Not available | Ground/collision state, velocity reads, input rewriting and movement/packet hooks; flight speed alone is supported |
| Automation and navigation (Baritone, Auto Walk, Scaffold, Vein Miner, Bed Breaker) | Not available | Block/entity world access and game-action hooks; block edits require operator level 4 in single player |
| Entity/world overlays (ESP, Radar, Tracers, X-ray, block highlight) | Not available | Entity snapshots and arbitrary world-render hooks; post-process shading cannot reconstruct those semantic inputs |
| Player/session features (Streamer Mode, tab modes, presence, staff checks) | Not available | Player lists, chat-text rendering and connection/session hooks |
| HUD and configuration | Partial | Coordinates, clock, facing, target block, a small touch menu and private settings are implemented; desktop ClickGUI, module binds and profiles are not |
| Atmosphere and shader visuals | Not yet ported | The SDK has a post-process shader interface, but the desktop sky/fog hooks are not exposed |

Android mods are native libraries, not sandboxed WASM. Install only bundles
from sources you trust. The package can be renamed to `.hnmod`; Horizon
Android accepts both `.hnmod` and `.hmod` for this bundle format.
