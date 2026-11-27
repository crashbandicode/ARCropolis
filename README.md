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

## Current release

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

## Older releases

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
