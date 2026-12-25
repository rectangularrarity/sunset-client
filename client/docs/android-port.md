# Sunset on Horizon Android

`client/sunset-android/` is a separate Android build of Sunset for
[Rayan-XOO/horizon](https://github.com/Rayan-XOO/horizon), ABI 4,
`android-v0.4.9.6` (`82b5f29c715321600305db6f025c49e2a1e6fda5`). It uses that
fork's native `horizon-mod-sdk`; the resulting `.hnmod` contains an
`aarch64-linux-android` library, not the WASM component used by
GoyDevv/Horizon-Android v1.0.1. Horizon Android requires native mods to use
the `.hnmod` extension; `.hmod` is reserved for content mods.

The Android port currently implements a mobile HUD for coordinates, facing,
dimension, time, health, food, held item and the targeted block; persistent
toggles; a touch-operated settings screen with large buttons and flight-speed
controls; `/sunset` and `/coords`; and a flight-speed option that only changes
speed while the game already reports the player as flying. Defaults and
settings are kept in the mod's private storage.

## Build and install

Use the Android NDK and `cargo-ndk`, then run:

```sh
client/sunset-android/build-android.sh
```

The output is `client/sunset-android/target/horizon-mod/sunset.hnmod`. It
includes the compiled library, native ABI manifest, Sunset's license, and
license notices/files for the resolved Rust dependencies. Install the bundle with
Horizon Android's **Profile > Install a mod** or open/share the file with the
app, restart Horizon, then enable Sunset under **Options > Mods**. The build is
pinned to the ABI-4 SDK at the release commit above and targets arm64 only.

In game, `/sunset menu` opens the touch menu; `/sunset help` lists commands.
These are registered as client-side commands, so they do not depend on a
single-player or multiplayer server command. The right-shift binding is also
registered where the device exposes that key. The SDK has no title-screen
overlay hook, so check **Options > Mods** for Sunset's load/enable state; once
in a world, `/sunset status` confirms the command callback is running.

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
| HUD and configuration | Partial | Coordinates, clock, facing, target block, touch-sized settings controls and private settings are implemented; desktop ClickGUI, module binds and profiles are not |
| Atmosphere and shader visuals | Not yet ported | The SDK has a post-process shader interface, but the desktop sky/fog hooks are not exposed |

Android mods are native libraries, not sandboxed WASM. Install only bundles
from sources you trust. Use the `.hnmod` extension for this native bundle;
`.hmod` is for Horizon content mods.
