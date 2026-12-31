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
  <a href="https://fluxer.gg/yPhZRkvX"><img src=".github/assets/buttons/fluxer.svg" height="52" alt="Join the community on Fluxer"></a>
  <a href="https://x.com/beddieport"><img src=".github/assets/buttons/x.svg" height="52" alt="@beddieport on X, the official account"></a>
</p>

## Get started

1. **[Download the latest release](https://github.com/faernn/beddie-port/releases/latest)** and take `Beddie-win64.zip`.
2. Extract it to a new folder, on an SSD if you can.
3. Open `beddie-launcher.exe`, choose your game folder, pick a mode and press **Play**.

Missing parts such as D3D12 and DLSS are downloaded for you.

> [!TIP]
> On first use, press **Get the game ready for fewer stutters** in the launcher and let it finish. It takes a while once, and then the work is saved.

## Pick your mode

The launcher reads your graphics card and marks the mode that suits it. You can change it at any time.

| Mode | What it is for | Speed | Picture |
| --- | --- | :---: | :---: |
| **Smooth** | Lightest on your card. The best start for 6 GB. | ●●●●● | ●●○○○ |
| **Balanced** | A good mix of speed and picture. | ●●●●○ | ●●●○○ |
| **Sharp** | Clearest picture. Asks more of your card. | ●●●○○ | ●●●●○ |
| **Console** | Close to a PS5 Pro. Made for 16 GB cards. | ●○○○○ | ●●●●● |

## What you get

|  |  |
| --- | --- |
| **Memory care** | Keeps an eye on video memory and RAM, and holds back work that would not fit. |
| **Upscaling** | DLSS, FSR and XeSS. |
| **Frame generation** | 2×, and up to 4× on supported cards. |
| **HDR10** | For HDR screens, with Windows HDR turned on. |
| **Ultrawide** | 21:9 and 32:9, with the HUD and menus fitted. |
| **DualSense** | Adaptive triggers and light bar. Haptics over USB. |
| **In-game panels** | **F10** changes settings while you play. **F9** shows FPS and memory. |
| **Mods and saves** | Turn mods on with a switch. Back up and restore your saves. |
| **Updates** | The launcher downloads and installs new versions itself. |
| **14 languages** | The launcher follows the language of your system. |

**Experimental native engine.** Open the menu next to **Play** and choose **Native (experimental)** to use a renderer written for the PC. Its first start needs about 10 minutes for shaders and up to 30 more to prepare. If it cannot start, the classic engine takes over.

## New in 2.4

<p align="center"><img src=".github/assets/launcher-2.4-preview.jpg" width="860" alt="The launcher design of Beddie 2.4"></p>

**A new launcher design, and a native engine that does more of its work before you play.** First results with the native engine on a 6 GB laptop card:

|  | 2.3 | 2.4 | 2.4, no frame generation |
| --- | :---: | :---: | :---: |
| Real FPS | 21.3 | **26.1** (+23%) | **30.6** |
| Freezes per minute | 25 | **10** | **7** |
| Average frame time | 46.9 ms | **38.3 ms** | **32.7 ms** |

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB RAM, one session each. 2.3 ran on the classic engine and 2.4 on native. The first two columns used 2× frame generation; generated frames are not counted. The last column also used XeSS. Routes and the way freezes were counted may differ from 2.3, so treat this as a direction, not a promise.</sub>

**2.4.1** adds Beddie Portwatch (experimental), which records a [PortWatch](https://portwatch-vi.xyz/lab/) test from the launcher, stops the native engine from turning away capable cards such as an RTX 3080, and has a fix for a crash with FSR frame generation.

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

A pink dot appears on the menu in the launcher when a new version is out. Your saves are backed up first and your settings carry over.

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
