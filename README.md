# ARCropolis

A modding framework for loading and managing community-made mods and plugins powered by [Skyline](https://github.com/skyline-dev/skyline) for Super Smash Bros. Ultimate. Made with love by [Raytwo](https://github.com/Raytwo) with help from [jam1garner](https://github.com/jam1garner), [blujay](https://github.com/blu-dev), [Coolsonickirby](https://github.com/Coolsonickirby), [Shadów](https://github.com/shadowninja108), and contributions by many more!

## Features

ARCropolis comes built-in with a few features such as:

- [Auto-updater](https://github.com/Raytwo/ARCropolis/wiki/Auto-updater)
- [File logger](https://github.com/Raytwo/ARCropolis/wiki/File-logging)
- [Mod manager](https://github.com/Raytwo/ARCropolis/wiki/Mod-manager), a native in-game menu, no browser
  - If you'd rather manage your mods on a PC, consider using [Quasar](https://github.com/Mowjoh/Quasar) by [Mowjoh](https://github.com/Mowjoh), letting you download mods with a one-button press on GameBanana!
- [Workspace manager](https://github.com/Raytwo/ARCropolis/wiki/Workspaces-and-Workspace-Selector)
- Configuration editor
- Mod conflict handling
- [An API for plugin developers](https://github.com/Raytwo/arcropolis_api)

### Migration from Ultimate Mod Manager

To migrate mods from an Ultimate Mod Manager setup, rename `sd:/UltimateModManager` to `sd:/ultimate`, delete `rom:/data.arc`, and you're good to go!
If you need a guide explaining things step-by-step, consult the [wiki](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

### Work-in-progress emulator support

While only Ryujinx has some compatibility with ARCropolis for the time being, support for Yuzu is being worked on.  
Please be aware that we are not affiliated in any way with either of these emulators, so we are not responsible for any progress on that front.
If you are interested in using ARCropolis on a emulator, please read [the following](https://github.com/Raytwo/ARCropolis/issues/195) beforehand.

## v4.1.4-patched.7 review build

This build rebases the fork onto upstream ARCropolis 4.1.4, including its fixes for fresh configuration setup. The title screen displays `ARCropolis Ver. 4.1.4-patched.7`.

- The Switch TLS client sends the server hostname before the handshake and reports connection and I/O errors to the updater. A failed update check is logged and boot continues.
- New configurations have update checks off. To opt in, turn on **Check for updates on boot** in Arcadia.
- The host offer test checks that patched.6 selects patched.7 and rejects upstream releases.

Build with `cargo skyline build --release`. Run `cargo skyline package --no-skyline` to package the NRO and the eight upstream Arcadia resources into `release.zip`.

Eden stubs the Switch TLS service. The SNI handshake and update failure path still need verification on a Switch.

## Current release

**ARCropolis v4.1.2-patched.6** (2026-11-30) for Smash players loading mods through Skyline. [Download](https://git.syntaxbyexample.com/intpa/ARCropolis/releases/tag/v4.1.2-patched.6).

This fork of [ARCropolis 4.1.2](https://github.com/Raytwo/ARCropolis) rebuilds invalid mod caches, never gives the game a cut mod file, does not stop the game over a mod texture that is too short, and looks for updates only among its own releases.

The version is upstream's 4.1.2 plus this fork's own release number, `patched.6`. The title screen shows `ARCropolis Ver. 4.1.2-patched.6`.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up a failed module load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the log queue when multiple threads write. |

### Install

1. Fully close Smash. Back up your existing loader outside the plugins folder.
2. Copy `libarcropolis.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro`, then launch Smash.
3. Keep `SHA256SUMS.txt`, `manifest.json` on your computer.

**Update** — Replace only the NRO. Keep your mods and configuration.

**Uninstall** — Close Smash, remove that NRO or restore your previous loader, then restart.

### What changed

With automatic updates on, `patched.5` and earlier asked upstream's release list. When upstream published 4.1.2 they offered it, and the offer page was put in front of the title screen, where it waited for a button press. Accepting it would have replaced this fork with upstream's build. In patched.6, automatic updates are on by default where ARCropolis has no saved configuration yet.

| Change | Guide |
| --- | --- |
| The updater asks only this fork's release list. An upstream build is never offered. | [Auto-updater](https://github.com/Raytwo/ARCropolis/wiki/Auto-updater) |
| Only a newer fork release that carries `release.zip` is offered; fork release numbers are compared as numbers (`patched.10` is newer than `patched.9`). | [Auto-updater](https://github.com/Raytwo/ARCropolis/wiki/Auto-updater) |
| An update on offer no longer appears before the title screen. It appears when you open the ARCropolis menus, and the menus follow. | [Mod manager](https://github.com/Raytwo/ARCropolis/wiki/Mod-manager) |
| Built on upstream 4.1.2: the configuration list wraps at both ends, deleting a workspace asks with its own text, a new workspace starts with no mods switched on, and a new mod folder is no longer switched on by itself at boot. | [Workspaces](https://github.com/Raytwo/ARCropolis/wiki/Workspaces-and-Workspace-Selector) |

Everything `patched.5` changed is still in.

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Boot to the title screen and to Training with the network on. No mod was switched on for the user in these boots, so no mod file was loaded. | No | Yes |
| Boot to Training with the card's mods switched on: all 585 mod files in 7 folders are found and the modded stage shows. Outbound HTTPS was blocked in this boot. | No | Yes |
| The updater asks this fork's release list during the boot and the boot goes on, both when the list answers with an error and when it answers with nothing newer. | No | Yes |
| An update on offer opens with the ARCropolis menus. | No | No |
| The update notes after an installed update. | No | No |

“No” means the release records no separate test for that feature. Which release is offered, and that an offer never takes the place of the title screen, have automated tests that run on a PC.

### Known limits

- A mod folder you add later stays off until you switch it on in the ARCropolis mod manager (upstream 4.1.2).
- A console user that has never run ARCropolis starts with every mod switched off, as in upstream 4.1.2. Switch mods on in the mod manager. Mods you had switched on stay on.
- The notes page after an update you accepted still comes before the title screen, once, and closes on OK.
- This release does not carry `release.zip`, so `patched.5` and earlier are not updated by the updater; replace the NRO by hand.
- A refused mod file does not show in the game. `replace-errors.log` names it by its path hash with both sizes.
- [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

## Older releases

**ARCropolis v4.1.1-patched.5** (2026-11-28) for Smash players loading mods through Skyline. [Download](https://git.syntaxbyexample.com/intpa/ARCropolis/releases/tag/v4.1.1-patched.5).

This fork of [ARCropolis 4.1.1](https://github.com/Raytwo/ARCropolis) rebuilds invalid mod caches, never gives the game a cut mod file, and no longer stops the game over a mod texture that is too short.

The version is upstream's 4.1.1 plus this fork's own release number, `patched.5`. The title screen shows `ARCropolis Ver. 4.1.1-patched.5`.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up a failed module load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the log queue when multiple threads write. |

### Install

1. Fully close Smash. Back up your existing loader outside the plugins folder.
2. Copy `libarcropolis.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro`, then launch Smash.
3. Keep `SHA256SUMS.txt`, `manifest.json` on your computer.

**Update** — Replace only the NRO. Keep your mods and configuration.

**Uninstall** — Close Smash, remove that NRO or restore your previous loader, then restart.

### What changed

Upstream ARCropolis 4.1.1 and this fork up to `patched.4` stop the game with "ARCropolis has panicked" (error 2-0069) when a mod's texture file (`.nutexb`) is shorter than the 176-byte footer every texture ends with, for example an empty file or one the loader could not read. It happens on the screen that loads the texture, such as the stage select.

| Change | Guide |
| --- | --- |
| A mod texture shorter than its footer is refused; the stock texture loads instead and the game goes on. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| A mod texture up to 175 bytes shorter than the game's buffer loads correctly; its footer is moved into place without overwriting itself. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| The refusal is recorded in `sd:/ultimate/arcropolis/replace-errors.log` as `kind=other needed=0xb0`. | [File logging](https://github.com/Raytwo/ARCropolis/wiki/File-logging) |
| The text of the panic dialog's Details page ends where it should. | — |
| The source builds and passes `cargo clippy --all-targets -- -D warnings` and `cargo build --no-default-features` on a PC. No behaviour change is intended by this cleanup; the plugin exports the same 59 symbols as `patched.4`. | — |

Everything `patched.4` changed is still in: a mod file larger than the game's buffer is refused, never cut.

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| A mod texture the loader could not read is refused, the stock texture shows, no panic dialog. | No | Yes |
| The refusal is recorded in `replace-errors.log`. | No | Yes |
| A mod texture a little shorter than its buffer loads. | No | No |
| Boot to Training through the stage select that showed the panic. | No | Yes |
| Another plugin reads `arcrop_refuses_cut_files`. | No | Yes |

“No” means the release records no separate test for that feature. The two footer cases also have automated tests that run on a PC.

### Known limits

- A refused mod file does not show in the game. `replace-errors.log` names it by its path hash with both sizes.
- A refused file that a mod adds to the game has no stock file to fall back to.
- A read error in the middle of a mod file can still leave a mixed file. It is recorded as `read_error`.
- [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

**ARCropolis v4.1.1-patched.4** (2026-11-28) for Smash players loading mods through Skyline. [Download](https://git.syntaxbyexample.com/intpa/ARCropolis/releases/tag/v4.1.1-patched.4).

This fork of [ARCropolis 4.1.1](https://github.com/Raytwo/ARCropolis) rebuilds invalid mod caches and never gives the game a cut mod file.

The version is upstream's 4.1.1 plus this fork's own release number, `patched.4`. The title screen shows `ARCropolis Ver. 4.1.1-patched.4`.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up a failed module load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the log queue when multiple threads write. |

### Install

1. Fully close Smash. Back up your existing loader outside the plugins folder.
2. Copy `libarcropolis.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro`, then launch Smash.
3. Keep `SHA256SUMS.txt`, `manifest.json` on your computer.

**Update** — Replace only the NRO. Keep your mods and configuration.

**Uninstall** — Close Smash, remove that NRO or restore your previous loader, then restart.

### What changed

Upstream ARCropolis 4.1.1 and earlier releases of this fork copy the first part of a mod file that is larger than the game's buffer for it, and the game then uses the cut file. For a picture that can crash the game.

| Change | Guide |
| --- | --- |
| A mod file larger than the game's buffer is refused; the stock file loads instead. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| A stream file or cached patch whose size changed since boot is refused, not cut. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| Records each refused replacement in `sd:/ultimate/arcropolis/replace-errors.log`, even with file logging off. | [File logging](https://github.com/Raytwo/ARCropolis/wiki/File-logging) |
| Exports `arcrop_refuses_cut_files` so other plugins can tell this guarantee is present. | [Plugin API](https://github.com/Raytwo/arcropolis_api) |
| Adds a developer build feature, `inflate-diag`, that logs the memory state of inflate buffers. | — |
| Tracks `Cargo.lock`, so a build of the tag uses the release's dependencies. | — |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| A too-large mod file is refused and the stock file shows. | No | Yes |
| The same for a file the game stores uncompressed. | No | Yes |
| A stream file that grew is refused. | No | No |
| The refusal is recorded in `replace-errors.log`. | No | Yes |
| Another plugin reads `arcrop_refuses_cut_files`. | No | Yes |
| Boot to Training with mods loaded | No | Yes |

“No” means the release records no separate test for that feature.

### Known limits

- A refused mod file does not show in the game. `replace-errors.log` names it by its path hash with both sizes.
- A refused file that a mod adds to the game has no stock file to fall back to.
- A read error in the middle of a mod file can still leave a mixed file. It is recorded as `read_error`.
- [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

**ARCropolis v4.1.1-patched.3** (2026-11-13) for Smash players loading mods through Skyline. [Download](https://git.syntaxbyexample.com/intpa/ARCropolis/releases/tag/v4.1.1-patched.3).

This fork of [ARCropolis 4.1.1](https://github.com/Raytwo/ARCropolis) rebuilds invalid mod caches.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up a failed module load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the log queue when multiple threads write. |

### Install

1. Fully close Smash. Back up your existing loader outside the plugins folder.
2. Copy `libarcropolis.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro`, then launch Smash.
3. Keep `Cargo.lock`, `SHA256SUMS.txt`, `manifest.json` on your computer.

**Update** — Replace only the NRO. Keep your mods and configuration.

**Uninstall** — Close Smash, remove that NRO or restore your previous loader, then restart.

### What changed

| Change | Guide |
| --- | --- |
| Caps reject.log at 64 KiB so repeated cache errors cannot fill the card. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Caps reject.log at 64 KiB so repeated cache errors cannot fill the card. | No | No |

“No” means the release records no separate test for that feature.

### Known limits

The release covers mod-cache handling. [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

**ARCropolis v4.1.1-patched.2** (2026-11-07) for Smash players loading mods through Skyline. [Download](https://git.syntaxbyexample.com/intpa/ARCropolis/releases/tag/v4.1.1-patched.2).

This fork of [ARCropolis 4.1.1](https://github.com/Raytwo/ARCropolis) rebuilds invalid mod caches.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up a failed module load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the log queue when multiple threads write. |

### Install

1. Fully close Smash. Back up your existing loader outside the plugins folder.
2. Copy `libarcropolis.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro`, then launch Smash.
3. Keep `SHA256SUMS.txt`, `manifest.json` on your computer.

**Update** — Replace only the NRO. Keep your mods and configuration.

**Uninstall** — Close Smash, remove that NRO or restore your previous loader, then restart.

### What changed

| Change | Guide |
| --- | --- |
| Rebuilds shared-file tables when the mod list changes. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| Reads complete cached files and checks directory entries before use. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Rebuilds shared-file tables when the mod list changes. | No | No |
| Reads complete cached files and checks directory entries before use. | No | No |
| Boot to title screen | No | Yes |

“No” means the release records no separate test for that feature.

### Known limits

The release covers mod-cache handling. [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

**ARCropolis v4.1.1-patched** (2026-11-07) for Smash players loading mods through Skyline. [Download](https://git.syntaxbyexample.com/intpa/ARCropolis/releases/tag/v4.1.1-patched).

This fork of [ARCropolis 4.1.1](https://github.com/Raytwo/ARCropolis) rebuilds invalid mod caches.

### What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [latest](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [latest](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) | Cleans up a failed module load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [latest](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline](https://git.syntaxbyexample.com/intpa/skyline) | Protects the log queue when multiple threads write. |

### Install

1. Fully close Smash. Back up your existing loader outside the plugins folder.
2. Copy `libarcropolis.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro`, then launch Smash.
3. Keep `SHA256SUMS.txt`, `manifest.json` on your computer.

**Update** — Replace only the NRO. Keep your mods and configuration.

**Uninstall** — Close Smash, remove that NRO or restore your previous loader, then restart.

### What changed

| Change | Guide |
| --- | --- |
| Rebuilds invalid cache files and keeps rejected copies for inspection. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| Lets you continue or close the game after a cache error. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |
| Adds a patched title-screen label and records cache inputs. | [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)) |

### Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Rebuilds invalid cache files and keeps rejected copies for inspection. | No | No |
| Lets you continue or close the game after a cache error. | No | No |
| Adds a patched title-screen label and records cache inputs. | No | No |

“No” means the release records no separate test for that feature.

### Known limits

The release covers mod-cache handling. [Mod setup](https://github.com/Raytwo/ARCropolis/wiki/Overview-(Getting-started)).

### If you run into issues

1. Consider reading the [Troubleshooting](https://github.com/Raytwo/ARCropolis/wiki/Common-Issues-and-How-To-Fix-Them) section of the [wiki](https://github.com/Raytwo/ARCropolis/wiki) to find some pointers on what could have gone wrong.  
2. If you still can't manage to solve the problem, consider opening a [Discussion](https://github.com/Raytwo/ARCropolis/discussions/categories/issues) to get some assistance when possible.  
2.1. In the case where you are certain the issue comes from ARCropolis itself, consider opening an issue using one of our various [templates](https://github.com/Raytwo/ARCropolis/issues/new/choose) available. Use this as a last resort only, as we are flooded with bug reports that are user errors.

### Have an idea for improvements or new features?

Head over to the [Discussions](https://github.com/Raytwo/ARCropolis/discussions/categories/ideas) tab and suggest your idea(s)! If it sounds doable and useful, it might eventually make it into a future version of ARCropolis!

## Noteworthy mods and plugins for use with ARCropolis

- [HewDraw Remix (HDR)](https://github.com/HDR-Development/HDR-Releases) - A massive gameplay overhaul with cherry-picked skins by various community members, custom menus, new music, and much more!
- [The WuBor Patch](https://github.com/WuBoytH/The-WuBor-Patch) - Collection of balance and gameplay changes.
- [Smash Minecraft Skins](https://github.com/jam1garner/smash-minecraft-skins) - A Skyline plugin for downloading Minecraft skins from its official servers directly from Smash!
- [One Slot Victory Theme](https://github.com/Coolsonickirby/One-Slot-Victory-Theme) - A Skyline plugin for configuring victory fanfares on a per-costume basis.
- [Arc Randomizer](https://github.com/Coolsonickirby/arc-randomizer) - A Skyline plugin for randomly picking one of multiple files when modding the game.

## Special Thanks

Here is a list of multiple people who have contributed to ARCropolis over time:

- Current maintainers: `Raytwo`, `blujay`
- Contributors: `Raytwo`, `Coolsonickirby`, `blujay`, `jam1garner`, `jozz`, `WuBoytH`
- Special thanks: `Shadów`, `Genwald`
- Logo: `Styley`
