**Beddie 2.4.0: a new launcher design, and a native engine made for 6 and 8 GB cards**

**Download `Beddie-win64.zip` below**, extract it into an empty folder and open `beddie-launcher.exe`. Already using Beddie? The launcher offers the update by itself.

![Beddie 2.4 launcher](https://raw.githubusercontent.com/faernn/beddie-port/@TAG@/.github/assets/launcher-2.4-preview.jpg)

## What is new

- **New launcher design** on all five pages: Play, Settings, Saves, Mods and System. While the game is made ready, the Play button fills up and shows the time left
- **Native engine (experimental):** it now uses the mods, fixes and other choices you made in the launcher, has Beddie's own F9 and F10 panels, and prepares more shaders before you play
- **6/8 GB graphics card mode (experimental, off by default):** steps the farthest textures down before the card is full, and asks again for a texture the card refused. Settings > Quality and game world

## Measured on a 6 GB card

|  | 2.3 | 2.4 | 2.4, no frame generation |
| --- | :---: | :---: | :---: |
| Real FPS | 21.3 | **26.1** (+23%) | **30.6** |
| Freezes per minute | 25 | **10** | **7** |
| Average frame time | 46.9 ms | **38.3 ms** | **32.7 ms** |

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB RAM, one session each. 2.3 ran on the classic engine and 2.4 on native. The first two columns used 2× frame generation; generated frames are not counted. The last column also used XeSS. Routes and the way freezes were counted may differ from 2.3, so treat this as a direction, not a promise.</sub>

## Good to know

- To use the native engine, open the menu next to **Play** and choose **Native (experimental)**. The first preparation can take 10 to 40 minutes and needs about 3 GB of disk
- After your first native session, close the game once and start it again. The second preparation covers what the first could not know
- Only tested on the PC above, with the native engine. The classic engine and other cards have not been tested with this version. Please [report problems](https://github.com/faernn/beddie-port/issues)
- The files are not signed, so Windows may show a warning

## 🇹🇷 Türkçe

- **Yeni launcher tasarımı:** Oyna, Ayarlar, Kayıtlar, Modlar ve Sistem sayfaları. Oyun hazırlanırken Oyna düğmesi dolar ve kalan süreyi gösterir
- **Native motor (deneysel):** launcher'daki modları, yamaları ve ayarları kullanır, Beddie'nin F9 ve F10 panelleriyle gelir, daha çok shader'ı oyundan önce hazırlar. **Oyna**'nın yanındaki menüden **Native (deneysel)** seç
- **6/8 GB ekran kartı modu (deneysel, kapalı gelir):** Ayarlar > Kalite ve oyun dünyası
- **İlk native oturumdan sonra** oyunu bir kez kapatıp yeniden aç, hazırlık bu kez tamamlanır. İlk hazırlık 10-40 dakika sürebilir ve yaklaşık 3 GB disk ister
- **Yalnız RTX 4050 Laptop 6 GB'ta, native motorla denendi.** Klasik motor ve başka kartlar bu sürümle denenmedi

## 🇧🇷 Português

- **Novo visual do launcher** nas cinco páginas. O botão Jogar mostra o progresso e o tempo restante
- **Motor nativo (experimental):** usa os mods, correções e opções do launcher, tem os painéis F9 e F10 do Beddie e prepara mais shaders antes de jogar
- **Modo para placas de 6/8 GB (experimental, desligado por padrão)**
- **Testado apenas numa RTX 4050 Laptop 6 GB, com o motor nativo**

---

Based on [VODKA](https://github.com/skuza-oss/vodka) by skuza, with picked community changes, GPL-3.0. The source of this release is the tag `@TAG@`. It contains no game files.
