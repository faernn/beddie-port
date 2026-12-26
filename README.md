<p align="center"><img src=".github/assets/beddie-banner.png" alt="Beddie: 6 ve 8 GB ekran kartları için özel olarak hazırlandı / Specially made for 6 and 8 GB graphics cards"></p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases/latest"><img src=".github/assets/badges/release.svg" height="60" alt="Sürüm / Release · v2.0.0"></a>
  <a href="https://github.com/faernn/beddie-port/releases"><img src=".github/assets/badges/downloads.svg" height="60" alt="İndirme / Downloads · 4.3K"></a>
  <a href="LICENSE"><img src=".github/assets/badges/license.svg" height="60" alt="Lisans / License · GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases"><b>⬇ Beddie 2.0 İndir / Download</b></a>
  &nbsp;·&nbsp; <a href="#türkçe">Türkçe</a> &nbsp;·&nbsp; <a href="#english">English</a>
</p>

<p align="center">
  <a href="https://fluxer.gg/yPhZRkvX"><img src=".github/assets/buttons/fluxer.svg" height="60" alt="Fluxer · Topluluğa katıl / Join"></a>
  <a href="https://x.com/beddieport"><img src=".github/assets/buttons/x.svg" height="60" alt="X · @beddieport · Resmi hesap / Official"></a>
</p>

---

## Türkçe

**Beddie**, [VODKA](https://github.com/skuza-oss/vodka) 0.9.2 tabanlı bir Windows D3D12 uyumluluk katmanı ve launcher'dır. Tek bir hedefi var: **6 ve 8 GB ekran kartlarında oyunu olabildiğince akıcı oynatmak.** Ekran kartını, işlemcini ve ekranını tanır, sana uygun ayarları kendisi seçer. Oyunu kendi kopyanla çalıştırır.

### Kurulum

1. **[Beddie 2.1'i indir](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip)** (`Beddie-win64.zip`). VODKA'nın kurulu olması gerekmez.
2. ZIP'i SSD'de yeni bir klasöre çıkar.
3. `beddie-launcher.exe` dosyasını aç, oyun klasörünü seç, görünümünü seç ve **Oyna**'ya bas. Eksik bileşenler (D3D12, DLSS) kendiliğinden iner.

### Beddie 2.1 çıktı

<p align="center"><img src=".github/assets/beddie-2-launcher.png" width="860" alt="Beddie 2.1 launcher"></p>

> **[2.1'i indir](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip).** 2.0'dan geçenler güncellemeyi launcher'ın içinden alır; ilk açılışta shader hazırlığı bir kez tekrar eder (motor tabanı değişti).

- **Motor VODKA 0.9.2:** düz kare aralığı yeniden yazıldı, DualSense desteği, DLSS 5 canlı ayarları, VRAM bütçe/deficit sistemi, driver cache WarmMode, script guard, yarı saydam overlay (opaklık %40-100), mod profilleri (motor tarafı).
- **vodka-continued'dan 23 yama** (ClemEsBot1, Ibn_batutta): bellek serisi (boş title sayfaları RAM'den çıkar, upload arena'ları geri verilir, 12 GB render hedefi paylaşımı), takılma serisi (bir karenin shader beklemeleri tek saniyede toplanır, vazgeçilmiş shader her kareyi bekletmez, hazır dokular önce), DLSS FG çökme düzeltmesi.
- **F9/F10 mor tema + gün batımı:** gece moru zemin, pembe-mor-turuncu degrade başlık bandı ve grafik; mor tema launcher'dan bağımsız (`LARP_OVERLAY_THEME` ile değiştirilebilir).
- **F10 yenilikleri:** Match screen refresh, Ray tracing detail, Keep overlays out of the game; Perf Alerts varsayılan kapalı.
- **Güncelleme launcher'ın içinden:** 2.0'dan doğrudan bu sürüme güncellenir; kayıtlar otomatik yedeklenir, ayarlar taşınır.

<details>
<summary><b>2.0'da neler vardı</b> (açmak için tıkla)</summary>

<br>

![Beddie 2.0 launcher](.github/assets/beddie-2-launcher.png)

- **Yeni görünüm:** timsah logo ve neon tasarım. F9, F10 ve shader hazırlama ekranları da aynı renklerde.
- **Güncelleme launcher'ın içinden:** yeni sürüm çıkınca ☰ menüsünde pembe bir nokta belirir, oradan indirip kurarsın.
- **Grafik modlar yeniden ayarlandı:** VODKA kullanıcılarının 6, 8, 12 ve 16 GB kartlardaki paylaşımlarına göre. Kartlarda artık sadece modun ne işe yaradığı yazar.
- **Düzenli kare aralığı:** oyun FPS sınırının altında kalınca bir kısa bir uzun kare gelmez; FPS sınırı daha hassas bir zamanlayıcıyla tutulur (VODKA 0.9.0). F10'dan açılıp kapanır.
- **İşlemci yükü için:** Intel işlemcilerde oyunun bir konsol komutu (`insertq`) artık her çalıştığında hata yakalanarak değil, doğrudan çalışır. Çizim listelerini oyunun kendi iş parçacıkları çevirir. P ve E çekirdekli işlemcilerde E çekirdekleri de kullanılır.
- **Bellek için:** 8 GB kartlarda VRAM bütçesi kendiliğinden 6400 MB'a tutulur. Kare oluşturma kapanınca DLSS-G'nin belleği geri verilir. RAM azken açılışta NVIDIA sürücü önbelleği zorla belleğe alınmaz.
- **Overlay'leri oyuna sokma (isteğe bağlı):** Steam, Discord, NVIDIA, AMD, Epic, EA ve Overwolf overlay'leri oyuna yüklenmez; programlar çalışmaya devam eder.
- **Windows Defender:** Sistem sekmesinden tek tıkla oyun klasörünü taramadan çıkarır, "Geri al" ile eski haline döner.
- **Fare:** bir overlay fareyi kısa süre alınca nişanın kesik kesik kalması düzeldi.
- **F9 göstergesi:** her şey yolundaysa beyaz, yüksekse sarı, doluysa pembe; sağ üstte kare süresi (ms).

Her değişiklik tek bir ayarla kapatılabilir: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

</details>

<p align="center"><img src=".github/assets/beddie-2-launcher.png" width="860" alt="Beddie 2.0 launcher"></p>

> **[2.0'ı indir](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip).** 1.0'dan geçiyorsan bir kez elle indirmen gerekiyor; sonraki güncellemeler launcher'ın içinden gelir.

- **Yeni görünüm:** timsah logo ve neon tasarım. F9, F10 ve shader hazırlama ekranları da aynı renklerde.
- **Güncelleme launcher'ın içinden:** yeni sürüm çıkınca ⋯ menüsünde pembe bir nokta belirir, oradan indirip kurarsın.
- **Grafik modları yeniden ayarlandı:** VODKA kullanıcılarının 6, 8, 12 ve 16 GB kartlardaki paylaşımlarına göre. Kartlarda artık sadece modun ne işe yaradığı yazar.
- **Düzenli kare aralığı:** oyun FPS sınırının altında kalınca bir kısa bir uzun kare gelmez; FPS sınırı daha hassas bir zamanlayıcıyla tutulur (VODKA 0.9.0). F10'dan açılıp kapanır.
- **İşlemci yükü için:** Intel işlemcilerde oyunun bir konsol komutu (`insertq`) artık her çalıştığında hata yakalanarak değil, doğrudan çalışır. Çizim listelerini oyunun kendi iş parçacıkları çevirir. P ve E çekirdekli işlemcilerde E çekirdekleri de kullanılır.
- **Bellek için:** 8 GB kartlarda VRAM bütçesi kendiliğinden 6400 MB'a tutulur. Kare oluşturma kapanınca DLSS-G'nin belleği geri verilir. RAM azken açılışta NVIDIA sürücü önbelleği zorla belleğe alınmaz.
- **Overlay'leri oyuna sokma (isteğe bağlı):** Steam, Discord, NVIDIA, AMD, Epic, EA ve Overwolf overlay'leri oyuna yüklenmez; programlar çalışmaya devam eder.
- **Windows Defender:** Sistem sekmesinden tek tıkla oyun klasörünü taramadan çıkarır, "Geri al" ile eski haline döner.
- **Fare:** bir overlay fareyi kısa süre alınca nişanın kesik kesik kalması düzeldi.
- **F9 göstergesi:** her şey yolundaysa beyaz, yüksekse sarı, doluysa pembe; sağ üstte kare süresi (ms).

Her değişiklik tek bir ayarla kapatılabilir: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

### Önceki sürüm: 1.0

<details>
<summary><b>1.0'da neler var</b> (açmak için tıkla)</summary>

<br>

![Beddie 1.0 launcher](.github/assets/beddie-launcher.png)

- **Bilgisayarına göre üç görünüm:** Akıcı, Dengeli ve Net. Ekran kartının modeline ve belleğine, işlemci çekirdeklerine ve ekran çözünürlüğüne göre ayarlanır. Önerilen işaretlidir ve yeni kurulumda kendiliğinden seçilir; senin ayarlarının üzerine yazmaz.
- **Dördüncü görünüm, Konsol:** 16 GB ve üstü kartlar için, PS5 Pro'ya yakın görüntü. Daha az VRAM'de "Bu PC için önerilmez" yazar. Ayarlar: @h4nkick ve [larp-more-better](https://github.com/larp-more-better/larp-more-better).
- **Her görünümde 2× kare oluşturma.** Küçük kartlar buna yer açmak için doku ayrıntısından verir.
- **Oynadıkça kendini ayarlar:** oyun sırasında FPS'i, ekran kartı süresini ve VRAM'i ölçer. Gerekirse oyun kapanınca tek bir ayarı hafifletir, ne yaptığını yazar, tek tıkla geri alınır. Ölçümler bilgisayarından çıkmaz.
- **VRAM'e özen:** uzun oyunda büyüyen pipeline listesi sınırlanır ([clancy-larp](https://github.com/ka1qux/clancy-larp) fikri), VRAM dolarken önce uzaktaki dokular çıkar ([larp-more-better](https://github.com/larp-more-better/larp-more-better)), 8 GB ve altında sınıra dayanmadan yer açılır (VODKA [PR #3040](https://github.com/skuza-oss/vodka/pull/3040), 6 GB için ayarlandı).
- **Daha düzenli kareler:** geç kalan kareden sonra "yakalama" karesi gelmez, kareyi hazırlayan iş parçacıkları önce çalışır, silah çekince gelen yük çekirdeklere bölünür ([vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp)).
- **Ekran yenilemesini FPS'e uydurma (isteğe bağlı):** G-SYNC veya FreeSync yoksa oyun açıkken 144 Hz ekranı 120 veya 60 Hz'e alır ([AMER](https://github.com/MorizBrasco/amer) fikri).
- **Türkçe oyun içi paneller:** F9 kartı gerçek ve ekrandaki FPS'i, ekran kartını, işlemciyi, VRAM'i ve RAM'i gösterir. F10 menüsünde her ayarın ne yaptığı yazar.
- **Kayıtların seninle gelir:** VODKA, Tequila ve diğer portlardaki kayıtlarını bulur, önce yedek alıp tek tıkla aktarır.

| 1080p, RTX 2060 / RTX 4060 | Akıcı | Dengeli | Net |
| --- | --- | --- | --- |
| **6 GB** doku ayrıntısı | −2 seviye (önerilen) | −2 seviye | −1 seviye |
| **6 GB** DLSS | Performance | Balanced | Quality |
| **6 GB** kalabalık ve trafik | %50 | %65 | %75 |
| **8 GB** doku ayrıntısı | −1 seviye | −1 seviye (önerilen) | −1 seviye |
| **8 GB** DLSS | Performance | Balanced | Quality |
| **8 GB** kalabalık ve trafik | %50 | %75 | %100 |

9 GB altındaki her görünümde Series S, 30 FPS sınırı ve 2× kare oluşturma kullanılır. Motordaki her değişiklik tek bir ayarla kapatılabilir: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

**Ölçüm:** RTX 4050 6 GB, i5-13420H, 16 GB RAM, şehirde 1080p: 15-18 gerçek FPS, 2× kare oluşturmayla ekranda 31-37 FPS. AMD kartlarda henüz ölçülmedi.

</details>

### Gereksinimler

| | |
| --- | --- |
| Sistem | Windows 10 veya 11 x64, AVX2 destekli işlemci |
| Ekran kartı | NVIDIA GeForce RTX (AMD RDNA 2 ve üstü deneysel) |
| Bellek | 16 GB RAM ve SSD önerilir |
| Oyun | Sana ait bir kopya |

**Bu depo oyun dosyası, oyun kodu, kayıt veya NVIDIA/Microsoft dosyası içermez.** Oyun dosyasının nereden bulunacağına dair sorular yanıtlanmaz.

### Teşekkürler

**Beddie:** [bedirhanglr](https://github.com/faernn).

Beddie, [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) üzerine kuruludur ve GPL-3.0 ile dağıtılır. Fikirleri ve kodları için: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq ve @h4nkick. Hangi değişikliğin nereden geldiği [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md) dosyasında yazar.

### Derleme

Hazır sürüm: [Beddie 2.1](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip). Kendin derlemek için Rust (MSVC), LLVM, Windows SDK, Node ve pnpm gerekir; adımlar [VODKA README](UPSTREAM-README.md#build-from-source) dosyasında.

---

## English

**Beddie** is a Windows D3D12 compatibility layer and launcher built on [VODKA](https://github.com/skuza-oss/vodka) 0.9.2. It has one goal: **to run the game as smoothly as possible on 6 and 8 GB graphics cards.** It reads your graphics card, processor and screen, and picks the settings that suit them. It runs the game from your own copy.

### Setup

1. **[Download Beddie 2.1](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip)** (`Beddie-win64.zip`). VODKA does not need to be installed.
2. Extract the ZIP to a new folder on an SSD.
3. Open `beddie-launcher.exe`, choose your game folder, pick a look and press **Play**. Missing components (D3D12, DLSS) are downloaded for you.

### Beddie 2.1 is out

<p align="center"><img src=".github/assets/beddie-2-launcher-en.png" width="860" alt="Beddie 2.1 launcher"></p>

> **[Download 2.1](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip).** Coming from 2.0, the update arrives inside the launcher; the first start prepares shaders once more (the engine base changed).

- **The engine is VODKA 0.9.2:** rebuilt frame pacing, DualSense support, DLSS 5 live controls, a VRAM budget/deficit system, driver cache WarmMode, script guard, a translucent overlay (40-100% opacity) and mod profiles (engine side).
- **23 patches from vodka-continued** (ClemEsBot1, Ibn_batutta): memory series (empty title pages leave RAM when it is short, upload arenas are given back, 12 GB render-target sharing), hitch series (a frame's shader waits share one second, a given-up shader no longer holds every frame, ready textures first), and the DLSS FG crash fix.
- **F9/F10 in purple with a sunset:** night-purple ground, a pink-purple-orange gradient header band and graph; the panel theme is independent of the launcher's (`LARP_OVERLAY_THEME`).
- **New in F10:** Match screen refresh, Ray tracing detail, Keep overlays out of the game; Perf Alerts default off.
- **Updates from inside the launcher:** 2.0 installs update straight to this one; saves are backed up first and settings carry over.

<details>
<summary><b>What was in 2.0</b> (click to open)</summary>

<br>

![Beddie 2.0 launcher](.github/assets/beddie-2-launcher-en.png)

- **A new look:** the crocodile logo and a neon design. The F9, F10 and shader preparation screens use the same colours.
- **Updates from inside the launcher:** when a new version is out, a pink dot appears on the ☰ menu, and you download and install it from there.
- **Graphics looks retuned:** after what VODKA players reported on 6, 8, 12 and 16 GB cards. The cards now only say what each look is for.
- **Smooth frame pacing:** when the game runs below the frame rate limit, a short frame no longer follows a long one, and the limit is held by a finer timer (VODKA 0.9.0). Toggle it in F10.
- **For processor load:** on Intel processors, one of the game's console instructions (`insertq`) now runs directly instead of being caught as a fault every time. Draw lists are translated by the game's own threads. On processors with P and E cores, the E cores are used too.
- **For memory:** on 8 GB cards the VRAM budget is held to 6400 MB by default. DLSS-G's memory is given back when frame generation is turned off. When RAM is short, the NVIDIA driver cache is not forced into memory at start.
- **Keep overlays out of the game (optional):** Steam, Discord, NVIDIA, AMD, Epic, EA and Overwolf overlays are not loaded into the game; the programs keep running.
- **Windows Defender:** one click in the System tab leaves the game folder out of scans; "Undo" puts it back.
- **Mouse:** aiming no longer stays choppy after an overlay briefly takes the mouse.
- **F9 meters:** white when all is well, yellow when high, pink when full; frame time (ms) in the top right.

</details>

<p align="center"><img src=".github/assets/beddie-2-launcher-en.png" width="860" alt="Beddie 2.0 launcher"></p>

> **[Download 2.0](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip).** Coming from 1.0, download it once by hand; later updates come from inside the launcher.

- **A new look:** the crocodile logo and a neon design. The F9, F10 and shader preparation screens use the same colours.
- **Updates from inside the launcher:** when a new version is out, a pink dot appears on the ⋯ menu, and you download and install it from there.
- **Graphics looks retuned:** after what VODKA players reported on 6, 8, 12 and 16 GB cards. The cards now only say what each look is for.
- **Smooth frame pacing:** when the game runs below the frame rate limit, a short frame no longer follows a long one, and the limit is held by a finer timer (VODKA 0.9.0). Toggle it in F10.
- **For processor load:** on Intel processors, one of the game's console instructions (`insertq`) now runs directly instead of being caught as a fault every time. Draw lists are translated by the game's own threads. On processors with P and E cores, the E cores are used too.
- **For memory:** on 8 GB cards the VRAM budget is held to 6400 MB by default. DLSS-G's memory is given back when frame generation is turned off. When RAM is short, the NVIDIA driver cache is not forced into memory at start.
- **Keep overlays out of the game (optional):** Steam, Discord, NVIDIA, AMD, Epic, EA and Overwolf overlays are not loaded into the game; the programs keep running.
- **Windows Defender:** one click in the System tab leaves the game folder out of scans; "Undo" puts it back.
- **Mouse:** aiming no longer stays choppy after an overlay briefly takes the mouse.
- **F9 meters:** white when all is well, yellow when high, pink when full; frame time (ms) in the top right.

Each change can be turned off with a single setting: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

### Previous version: 1.0

<details>
<summary><b>What 1.0 has</b> (click to open)</summary>

<br>

![Beddie 1.0 launcher](.github/assets/beddie-launcher.png)

- **Three looks for your PC:** Smooth, Balanced and Sharp, set from your graphics card's model and memory, your processor's cores and your screen resolution. The recommended one is marked and chosen on a new installation; your own settings are never overwritten.
- **A fourth look, Console:** for cards with 16 GB or more, a picture close to the PS5 Pro. On cards with less VRAM it shows "Not recommended for this PC". Settings: @h4nkick and [larp-more-better](https://github.com/larp-more-better/larp-more-better).
- **2× frame generation in every look.** Small cards make room for it by giving up texture detail.
- **Adjusts itself as you play:** it measures FPS, graphics card time and VRAM during play. If needed, it lightens one setting after the game closes, says what it did, and one click undoes it. Measurements never leave your PC.
- **Careful with VRAM:** the pipeline list that grows over long sessions is capped (idea from [clancy-larp](https://github.com/ka1qux/clancy-larp)), distant textures go first when VRAM fills ([larp-more-better](https://github.com/larp-more-better/larp-more-better)), and on 8 GB and smaller cards room is made before the limit (VODKA [PR #3040](https://github.com/skuza-oss/vodka/pull/3040), retuned for 6 GB).
- **More even frames:** no "catch-up" frame after a late one, the threads that prepare a frame run first, and the load of drawing a weapon is split across cores ([vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp)).
- **Match the screen refresh rate to FPS (optional):** without G-SYNC or FreeSync, a 144 Hz screen is switched to 120 or 60 Hz while the game is open (idea from [AMER](https://github.com/MorizBrasco/amer)).
- **In-game panels:** the F9 card shows real and on-screen FPS, graphics card, processor, VRAM and RAM. The F10 menu says what each setting does.
- **Your saves come with you:** it finds your saves in VODKA, Tequila and other ports, makes a backup and imports them in one click.

| 1080p, RTX 2060 / RTX 4060 | Smooth | Balanced | Sharp |
| --- | --- | --- | --- |
| **6 GB** texture detail | −2 levels (recommended) | −2 levels | −1 level |
| **6 GB** DLSS | Performance | Balanced | Quality |
| **6 GB** crowd and traffic | 50% | 65% | 75% |
| **8 GB** texture detail | −1 level | −1 level (recommended) | −1 level |
| **8 GB** DLSS | Performance | Balanced | Quality |
| **8 GB** crowd and traffic | 50% | 75% | 100% |

Every look on cards under 9 GB uses Series S, a 30 FPS cap and 2× frame generation. Each engine change can be turned off with a single setting: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

**Measured:** RTX 4050 6 GB, i5-13420H, 16 GB of RAM, in the city at 1080p: 15-18 real FPS, 31-37 on screen with 2× frame generation. Not yet measured on AMD cards.

</details>

### Requirements

| | |
| --- | --- |
| System | Windows 10 or 11 x64, AVX2-capable processor |
| Graphics card | NVIDIA GeForce RTX (AMD RDNA 2 and newer is experimental) |
| Memory | 16 GB of RAM and an SSD recommended |
| Game | Your own copy |

**This repository contains no game files, game code, saves or NVIDIA/Microsoft files.** Questions about where to find game files are not answered.

### Thanks

**Beddie:** [bedirhanglr](https://github.com/faernn).

Beddie is built on [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) and distributed under GPL-3.0. For their ideas and code: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq and @h4nkick. Which change came from where is in [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

### Building

The ready-made release: [Beddie 2.1](https://github.com/faernn/beddie-port/releases/download/v2.1.0/Beddie-win64.zip). To build it yourself you need Rust (MSVC), LLVM, the Windows SDK, Node and pnpm; the steps are in the [VODKA README](UPSTREAM-README.md#build-from-source).
