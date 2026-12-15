<p align="center"><img src=".github/assets/beddie-logo.png" width="520" alt="Beddie"></p>

<p align="center"><a href="#türkçe">Türkçe</a> · <a href="#english">English</a></p>

![Beddie launcher](.github/assets/beddie-launcher.png)

## Türkçe

Beddie, [VODKA](https://github.com/skuza-oss/vodka) 0.7.5 üzerine kurulu bir Windows D3D12 uyumluluk katmanı ve launcher'dır. Amacı 6 GB ekran kartlarında dengeli VRAM kullanımı ve düzenli kare akışıdır.

> **Durum: geliştirme aşamasında.** Henüz derlenmiş sürüm yok. 6 GB profili gerçek kartlarda ölçülmedi.

### VODKA'dan farkı

- **6 GB ön ayarı:** Series S, DLSS veya FSR Performance, 30 FPS sınırı, kare oluşturma kapalı, texture detayı 1 seviye düşük, çizim mesafesi %80, kalabalık ve trafik %50.
- **Sade launcher:** üç sekme, dört hazır görünüm ve tek Oyna düğmesi. Krom ve elektrik mavisi Beddie teması oyun içi panelde de var. Uzman ayarları "Gelişmiş ayarlar" düğmesinin arkasında.
- **VODKA güncelleyicisi kapalı:** Beddie kurulumunun üzerine VODKA yazmasını önler.

Motorun geri kalanı VODKA ile aynıdır. `vodka.exe` adı ve `LARP_*` ayarları değişmedi.

### Gereksinimler

- Windows 10 veya 11 x64, AVX2 destekli işlemci
- NVIDIA GeForce RTX (AMD RDNA 2 ve üstü deneysel)
- 16 GB RAM ve SSD önerilir
- Oyunun sana ait kopyası

**Bu depo oyun dosyası, oyun kodu, kayıt veya NVIDIA/Microsoft dosyası içermez.** Oyun dosyasının nereden bulunacağına dair sorular yanıtlanmaz.

### Derleme

Rust (MSVC), LLVM, Windows SDK, Node ve pnpm gerekir. Adımlar için [VODKA README](UPSTREAM-README.md#build-from-source).

## English

Beddie is a Windows D3D12 compatibility layer and launcher built on [VODKA](https://github.com/skuza-oss/vodka) 0.7.5. It aims for balanced VRAM use and even frame delivery on 6 GB graphics cards.

> **Status: in development.** There is no compiled release yet, and the 6 GB profile has not been measured on real cards.

**What differs from VODKA:** a 6 GB preset (Series S, DLSS or FSR Performance, 30 FPS cap, no frame generation, textures one level down, 80% draw distance, 50% crowds and traffic), a simpler launcher (three tabs, one Play button, four ready-made looks, expert settings behind a toggle) with matching in-game panel colours, and VODKA's updater switched off so it cannot overwrite Beddie. The rest of the engine is VODKA's.

**Requirements:** Windows 10/11 x64, an AVX2 CPU, an NVIDIA GeForce RTX card (AMD RDNA 2 and newer is experimental), and your own copy of the game. 16 GB of RAM and an SSD are recommended.

**This repository contains no game files, game code, saves, or NVIDIA/Microsoft binaries.** To build it, follow the [VODKA README](UPSTREAM-README.md#build-from-source).

## License and credits

GPL-3.0, see [LICENSE](LICENSE). Beddie is a modified version of **VODKA** by skuza, itself a fork of **larp**, which builds on **VIctory** by Marvisak and contributors. The simplified launcher also took cues from **[Tequila](https://github.com/recompdev/tequila)** (GPL-3.0). Typeface: Exo 2 (SIL OFL 1.1). Full upstream credits are in [UPSTREAM-README.md](UPSTREAM-README.md#license-and-credits).

Beddie is an independent community project. It is not affiliated with or endorsed by the game's developer or publisher, Microsoft, or NVIDIA.
