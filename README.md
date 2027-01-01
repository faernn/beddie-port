<p align="center"><img src=".github/assets/beddie-sunset-banner.png" alt="Beddie: made for 6 and 8 GB graphics cards"></p>

<p align="center"><b>English</b> &nbsp;·&nbsp; <a href="docs/README.tr.md">Türkçe</a> &nbsp;·&nbsp; <a href="docs/README.pt-BR.md">Português</a></p>

<p align="center">A Windows launcher and compatibility layer that runs the game from <b>your own copy</b>,<br>tuned for graphics cards with <b>6 and 8 GB</b> of memory.</p>

<p align="center"><a href="https://github.com/faernn/beddie-port/releases/latest"><img src=".github/assets/download-en.png" height="58" alt="Download Beddie for Windows"></a></p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases/latest"><img src="https://img.shields.io/github/v/release/faernn/beddie-port?color=9926fc&labelColor=150d1c&style=for-the-badge&label=release" alt="release"></a>
  <a href="https://github.com/faernn/beddie-port/releases"><img src="https://img.shields.io/github/downloads/faernn/beddie-port/total?color=fc3c99&labelColor=150d1c&style=for-the-badge&label=downloads" alt="downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-fd9e3d?labelColor=150d1c&style=for-the-badge" alt="license: GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://fluxer.gg/oQR8xL3N"><img src=".github/assets/buttons/fluxer.svg" height="52" alt="Join the community on Fluxer"></a>
  <a href="https://x.com/beddieport"><img src=".github/assets/buttons/x.svg" height="52" alt="@beddieport on X, the official account"></a>
</p>

## New in 2.5

**Smoother play on 6 and 8 GB cards with the native engine.** The same one-minute camera route, recorded with Beddie Portwatch on a 6 GB laptop card:

<p align="center"><img src=".github/assets/results-2.5-en.png" width="860" alt="Beddie 2.5 against 2.4.1. Average FPS 25.1 to 30.6, 1% low 16.4 to 21.9, frames longer than 50 ms in one minute 576 to 0"></p>

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB RAM, 1080p, DLSS Quality, native engine, frame generation off. One run of each version, and the night lights of the scene differed between the two, so part of the gain may come from that. Your results may vary.</sub>

- **Less waiting at speed.** Textures already on the card stay sharp while you drive fast, and new ones are read by more helpers.
- **Fewer hitches.** New objects hold a frame up for 8 ms at most while their shaders are prepared.
- **Memory that gives way.** When the card fills up, pictures the game has not used for long move to RAM and come back when they are needed.
- **Settings chosen for your PC.** The launcher reads your card, VRAM, RAM and processor, shows what suits them and applies it with one button.

<p align="center"><img src=".github/assets/launcher-2.5-settings.jpg" width="860" alt="The settings Beddie 2.5 chooses for an RTX 4050 Laptop with 6 GB"></p>

## Get started

1. **[Download the latest release](https://github.com/faernn/beddie-port/releases/latest)** and take `Beddie-win64.zip`.
2. Extract it to a new folder, on an SSD if you can.
3. Open `beddie-launcher.exe` and choose your game folder.
4. Open **Settings chosen for your PC**, press **Apply recommended** if it is there, then press **Play**.

Missing parts such as D3D12 and DLSS are downloaded for you.

> [!TIP]
> On first use, press **Get the game ready for fewer stutters** in the launcher and let it finish. It takes a while once, and then the work is saved.

## Two engines

|  | Classic | Native (experimental) |
| --- | --- | --- |
| **What it is** | The engine Beddie starts with. | A renderer written for the PC. The results above are from this one. |
| **How to start it** | Press **Play**. | Open the menu next to **Play** and choose **Native (experimental)**. |
| **First start** | Prepares shaders. | About 10 minutes for shaders and up to 30 more to prepare. |
| **Needs** | See the requirements below. | Resizable BAR turned on. Windows 10 and Windows 11 before 24H2 may also need Developer Mode. |

If Native cannot start, the classic engine takes over.

## Pick your mode

The launcher marks the mode that suits your card. You can change it at any time. Textures stay at full detail in all four.

| Mode | What it is for | Speed | Picture |
| --- | --- | :---: | :---: |
| **Smooth** | Lightest on your card. The best start for 6 GB. | ●●●●● | ●●○○○ |
| **Balanced** | A good mix of speed and picture. | ●●●●○ | ●●●○○ |
| **Sharp** | Clearest picture. Asks more of your card. | ●●●○○ | ●●●●○ |
| **Console** | Close to a PS5 Pro. Made for 16 GB cards. | ●○○○○ | ●●●●● |

**Experimental switches**, under **Settings > Quality & World**:

| Switch | What it does |
| --- | --- |
| **6/8 GB card mode** | The memory and texture work described above. On from the start in new installs on cards under 10 GB. |
| **12 GB and larger card mode** | A larger texture pool on 16 GB cards and up, and a Console mode closer to the PS5 Pro. Off by default. |
| **Clean picture** | Removes vignette, lens flare and depth of field. Off by default. |
| **Processor boost** | Spreads the native engine's work over more threads. It brought no gain in our first test. Off by default. |

## What you get

|  |  |
| --- | --- |
| **Upscaling** | DLSS, FSR and XeSS. |
| **Frame generation** | 2×, and up to 4× on supported cards. |
| **HDR10** | For HDR screens, with Windows HDR turned on. |
| **Ultrawide** | 21:9 and 32:9, with the HUD and menus fitted. |
| **DualSense** | Adaptive triggers and light bar. Haptics over USB. |
| **In-game panels** | **F10** changes settings while you play. **F9** shows FPS and memory. |
| **Mods and saves** | Turn mods on with a switch. Back up and restore your saves. |
| **Updates** | The launcher downloads and installs new versions itself. |
| **14 languages** | The launcher follows the language of your system. |

<p align="center"><img src=".github/assets/launcher-2.5-preview.jpg" width="860" alt="The Play page of the Beddie 2.5 launcher"></p>

## Support Beddie with a test

**Beddie Portwatch** in the launcher records the test that [PortWatch](https://portwatch-vi.xyz/lab/) asks for. The camera flies the route by itself. Beddie makes a ZIP and sends nothing: you choose the file on the page yourself, and files sent there are public. Tests from different cards show how Beddie runs on them.

## Requirements

|  |  |
| --- | --- |
| **System** | Windows 10 or 11, 64-bit, and a processor with AVX2 |
| **Graphics card** | NVIDIA GeForce RTX. AMD RDNA 2 and newer is experimental |
| **Memory** | 16 GB of RAM recommended |
| **Disk** | An SSD recommended |
| **Game** | Your own copy |

**This repository contains no game files, game code, saves, or NVIDIA or Microsoft files.** Questions about where to find game files are not answered.

## Questions

<details>
<summary><b>It stutters in the first minutes. Is that normal?</b></summary>

<br>

Yes. The game meets new shaders and your PC has to prepare them. **Get the game ready for fewer stutters** in the launcher does most of this before you play.

</details>

<details>
<summary><b>How do I update?</b></summary>

<br>

A pink dot appears on the menu in the launcher when a new version is out. Your saves are backed up first and your settings carry over. After updating to 2.5, open **Settings chosen for your PC** once and press **Apply recommended**: it also turns the 6/8 GB mode on if your card needs it. This replaces your graphics settings. To keep them, turn on only the mode under **Settings > Quality & World**.

</details>

<details>
<summary><b>Native says my card or Resizable BAR is not enough</b></summary>

<br>

Turn Resizable BAR on in the BIOS. On Windows 10, or Windows 11 before 24H2, also turn on Developer Mode in the Windows settings. If Native still cannot start, the classic engine opens instead.

</details>

<details>
<summary><b>It does not start, or it closes. What now?</b></summary>

<br>

Open the **System** page of the launcher and apply what it recommends. If that does not help, [open an issue](https://github.com/faernn/beddie-port/issues) and attach the files from **Open Logs Folder**. Look through them first: they can contain folder names from your PC.

</details>

<details>
<summary><b>Can I turn a change off?</b></summary>

<br>

Yes. Most of Beddie's own changes have a switch, listed in the change list below.

</details>

## More

- [All releases](https://github.com/faernn/beddie-port/releases) and the [changelog](CHANGELOG.md)
- [What Beddie changes, where it came from and how to turn it off](BEDDIE-CHANGES.md) (Turkish)
- [Build it yourself](UPSTREAM-README.md#build-from-source): Rust (MSVC), LLVM, Windows SDK, Node and pnpm
- [Contributing](CONTRIBUTING.md)

## Thanks

**Beddie** is made by [bedirhanglr](https://github.com/faernn). It is built on [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) and distributed under [GPL-3.0](LICENSE).

For their ideas and code: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila), [Darner](https://git.gtahub.st/TrustNo1/Darner), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq and @h4nkick. The [change list](BEDDIE-CHANGES.md) says which change came from where.
