<p align="center"><img src=".github/assets/beddie-logo.png" width="520" alt="Beddie"></p>

<p align="center"><a href="https://github.com/faernn/beddie-port/releases/latest"><b>⬇ İndir / Download</b></a></p>

<p align="center"><a href="#türkçe">Türkçe</a> · <a href="#english">English</a></p>

![Beddie launcher](.github/assets/beddie-launcher.png)

## Türkçe

Beddie, [VODKA](https://github.com/skuza-oss/vodka) 0.7.6 üzerine kurulu bir Windows D3D12 uyumluluk katmanı ve launcher'dır. Amacı 6 ve 8 GB ekran kartlarında dengeli VRAM kullanımı ve düzenli kare akışıdır. Bilgisayarını tanır ve ona uygun seçenekler sunar.

### İndirme ve kurulum

**[Son sürümü indir](https://github.com/faernn/beddie-port/releases/latest)** (`Beddie-win64.zip`). VODKA'nın kurulu olması gerekmez.

1. ZIP'i SSD'de yeni bir klasöre çıkar.
2. `beddie-launcher.exe` dosyasını aç ve oyun klasörünü seç.
3. Görünümünü seç ve **Oyna**'ya bas. Eksik bileşenler (D3D12, DLSS) kendiliğinden iner.

> **Durum: erken sürüm.** RTX 4050 6 GB, i5-13420H ve 16 GB RAM'de şehir içinde 1080p çıkışta 15-18 gerçek FPS, 2× kare oluşturmayla ekranda 31-37 FPS ölçüldü. İşlemci kullanımı yüksek, üzerinde çalışılıyor. AMD kartlarda henüz ölçülmedi.

### VODKA'dan farkı

- **Bilgisayarına göre üç seçenek:** Akıcı, Dengeli ve Net. Ekran kartının modeline ve belleğine, işlemci çekirdeklerine ve ekran çözünürlüğüne göre ayarlanır. Önerilen seçenek işaretlidir ve yeni kurulumda kendiliğinden seçilir. Senin yaptığın ayarların üzerine yazmaz.
- **Dördüncü seçenek, Konsol:** 16 GB ve üstü kartlar için. Daha az VRAM'de üzerinde "Bu PC için önerilmez" yazar. PS5 Pro'ya yakın görüntü için gölge, ışık, su ve saç gibi 46 ayarı birlikte açar. Başka seçeneğe geçince hepsi eski hâline döner. Ayarlar: @h4nkick ve [larp-more-better](https://github.com/larp-more-better/larp-more-better).
- **Her seçenekte 2× kare oluşturma:** kartın üzerinde DLSS modu, doku ayrıntısı, trafik ve görüş mesafesi yazar. Küçük kartlar buna yer açmak için doku ayrıntısından verir.
- **Oynadıkça kendini ayarlar:** Beddie oyun sırasında gerçek FPS'i, ekran kartı süresini ve VRAM'i ölçer. Oyun kapanınca gerekiyorsa tek bir ayarı kendisi hafifletir (ışın izleme, texture, görüntü boyutu veya kalabalık), ne yaptığını yazar ve tek tıkla geri alınır. FPS sınırını düşürmeyi ya da bir üst seçeneğe çıkmayı yalnızca önerir. Ayarları kendin seçtiysen hiçbir şeye dokunmaz, yalnızca önerir. Ölçümler bilgisayarından çıkmaz.
- **Uzun oynayışta daha az VRAM:** VODKA'nın bellekte tuttuğu "daha önce çizilmiş" pipeline listesi her oturumda büyür. Beddie, 24 GB'tan az RAM'i veya 11 GB'tan az VRAM'i olan bilgisayarlarda **en son kullanılan** 6000 tanesini tutar. Görüntü değişmez. Uzun süredir kullanılmayan bir pipeline yeniden gerektiğinde kısa bir takılma olabilir. Fikir: [clancy-larp](https://github.com/ka1qux/clancy-larp).
- **VRAM dolunca daha az takılma:** Windows'a hangi belleğin kartta kalması gerektiği söylenir. Her karede yazılan hedefler ve kare oluşturma belleği en son, uzaktaki dokular ilk çıkarılır. Kaynak: [larp-more-better](https://github.com/larp-more-better/larp-more-better).
- **VRAM sınırı aşılmadan:** 8 GB ve altı kartlarda Beddie sınıra dayanmadan yer açar, kullanılmayan bellek bloklarını bırakır ve yakındaki dokuları çok bulanıklaştırmaz. Kaynak: VODKA [PR #3040](https://github.com/skuza-oss/vodka/pull/3040) (pitxyqq), 6 GB için yeniden ayarlandı.
- **Daha düzenli kareler:** geç kalan bir kareden sonra kısa bir "yakalama" karesi gelmez, kareyi hazırlayan iş parçacıkları arka plan işlerinden önce çalışır, silah çekince gelen yük çekirdeklere bölünür ve sürücünün shader önbelleği oyun sırasında RAM'den atılmaz. Kaynaklar: [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot).
- **İşler çizimden önce hazır:** modellerin verisi ve bellek blokları, kartta yer varken, çizim onları beklemeden arka planda hazırlanır. Oyunun VRAM payı Windows'ta ayırtılır, böylece tarayıcı veya kayıt programı açıkken daha az daralır. Kaynaklar: [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp).
- **Duruma göre açılan motor özellikleri:** kart FPS sınırına yetişemediğinde çabuk biten kareler biraz bekletilip aralıklar eşitlenir, yetişince bu kapanır. 10 GB altı kartta ve 1080p'ye kadar çıkışta menü ve HUD 4K yerine 1080p çizilir. Arka plandaki texture okumaları diskte öncelik almaz. FSR kare oluşturmada görüntüler kendi kuyruğundan gösterilir, bu deneme çökerse bir sonraki açılışta kapalı kalır. Kaynaklar: [AMER](https://github.com/MorizBrasco/amer), [larp-more-better](https://github.com/larp-more-better/larp-more-better).
- **Ekran yenilemesini FPS'e uydurma (isteğe bağlı):** G-SYNC veya FreeSync yoksa 144 Hz ekranda 60 FPS titrek görünür, çünkü 144 sayısı 60'a bölünmez. Bu ayar oyun açıkken ekranı 120 veya 60 Hz'e alır, oyun kapanınca geri döner. Fikir: [AMER](https://github.com/MorizBrasco/amer).
- **Oyun içi paneller yeni ve Türkçe:** F9 kartı gerçek ve ekrandaki FPS'i, ekran kartı, işlemci, VRAM ve RAM'i gösterir, yalnızca sorunlu olan renklenir. F10 menüsünde her ayarın ne yaptığı ve seçenekleri yan yana durur.
- **Kayıtların seninle gelir:** VODKA, Tequila ve diğer portlardaki kayıtlarını bulur, tek tıkla aktarır ve önce yedek alır. ZIP de açar.
- **Sade launcher:** beş sekme ve tek Oyna düğmesi. Krom ve elektrik mavisi Beddie teması oyun içi panelde de var. Uzman ayarları "Gelişmiş ayarlar" düğmesinin arkasında.
- **VODKA güncelleyicisi kapalı:** Beddie kurulumunun üzerine VODKA yazmasını önler.

| 1080p, RTX 2060 / RTX 4060 | Akıcı | Dengeli | Net |
| --- | --- | --- | --- |
| **6 GB** texture detayı | −2 seviye (önerilen) | −2 seviye | −1 seviye |
| **6 GB** DLSS | Performance | Balanced | Quality |
| **6 GB** kalabalık ve trafik | %50 | %65 | %75 |
| **6 GB** çizim mesafesi | %70 | %80 | %100 |
| **8 GB** texture detayı | −1 seviye | −1 seviye (önerilen) | −1 seviye |
| **8 GB** DLSS | Performance | Balanced | Quality |
| **8 GB** kalabalık ve trafik | %50 | %75 | %100 |

9 GB altındaki her seçenekte Series S, 30 FPS sınırı, 2× kare oluşturma ve kapalı ışın yeniden oluşturma (Ray Reconstruction) vardır. Seçenek kuralları `launcher/src/pc-looks.ts`, öneri kuralları `launcher/src/play-advice.ts` dosyasındadır.

Motorda bu değişiklikler dışında kalan her şey VODKA ile aynıdır. Her biri tek bir ayarla kapatılabilir, liste `BEDDIE-CHANGES.md` dosyasındadır. `vodka.exe` adı ve `LARP_*` ayarları değişmedi.

### Gereksinimler

- Windows 10 veya 11 x64, AVX2 destekli işlemci
- NVIDIA GeForce RTX (AMD RDNA 2 ve üstü deneysel)
- 16 GB RAM ve SSD önerilir
- Oyunun sana ait kopyası

**Bu depo oyun dosyası, oyun kodu, kayıt veya NVIDIA/Microsoft dosyası içermez.** Oyun dosyasının nereden bulunacağına dair sorular yanıtlanmaz.

### Derleme

Hazır sürüm [Releases](https://github.com/faernn/beddie-port/releases/latest) sayfasında. Kendi bilgisayarında: Rust (MSVC), LLVM, Windows SDK, Node ve pnpm gerekir. Adımlar için [VODKA README](UPSTREAM-README.md#build-from-source).

## English

Beddie is a Windows D3D12 compatibility layer and launcher built on [VODKA](https://github.com/skuza-oss/vodka) 0.7.6. It aims for balanced VRAM use and even frame delivery on 6 and 8 GB graphics cards, and offers three looks worked out for your PC.

### Download

**[Get the latest release](https://github.com/faernn/beddie-port/releases/latest)** (`Beddie-win64.zip`). You don't need VODKA installed.

1. Extract the ZIP to a new folder on an SSD.
2. Open `beddie-launcher.exe` and choose your game folder.
3. Pick a look and press **Play**. Missing components (D3D12, DLSS) are downloaded for you.

> **Status: early release.** On an RTX 4050 6 GB, i5-13420H and 16 GB of RAM, driving in the city at 1080p output held 15-18 real FPS, 31-37 on screen with 2× frame generation. Processor use is high and being worked on. Not yet measured on AMD cards.

**What differs from VODKA:** three looks (Smooth, Balanced, Sharp) tuned for the model and memory of your card, your processor and your screen, with the recommended one picked on a new installation and 2× frame generation in all of them; a fourth look, Console, made for cards with 16 GB or more, close to the PS5 Pro's picture with community settings by @h4nkick; a tighter hold on the VRAM budget that keeps nearby textures sharper on small cards, from VODKA's [PR #3040](https://github.com/skuza-oss/vodka/pull/3040) by pitxyqq, retuned for 6 GB; after play, at most one lighter setting put in by itself from the real FPS, card time and VRAM measured on your own PC, with one click to undo it (a lower cap, a heavier look and any change to settings of your own are only suggested); engine features that come on when they help: frames spread evenly while the cap is out of reach, the interface drawn at 1080p on small cards, streamed disk reads behind the game's own, FSR's pictures shown from a queue of their own; a cap of 6,000 on the previously drawn pipelines kept in memory on PCs with under 24 GB of RAM or an 11 GB card, the last used first, after an idea in [clancy-larp](https://github.com/ka1qux/clancy-larp); card memory priorities that keep what each frame writes on the card and let distant textures go first, adapted from [larp-more-better](https://github.com/larp-more-better/larp-more-better); even frame starts after a late frame, the frame's recording threads ahead of background jobs, bursts of buffer views spread over cores, and no trimming of the driver's shader cache during play, from [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) and [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot); buffer copies and memory blocks made before the draw that needs them while the card has room, after larp-dilih, and the game's share of VRAM reserved with Windows, after [funk-larp](https://github.com/funkyraptorzz/funk-larp); an optional screen refresh rate that the FPS divides evenly, for screens without G-SYNC or FreeSync, after an idea in [AMER](https://github.com/MorizBrasco/amer); a simpler launcher (five tabs, one Play button, expert settings behind a toggle) with matching in-game panel colours, and VODKA's updater switched off so it cannot overwrite Beddie. The rest of the engine is VODKA's.

**Requirements:** Windows 10/11 x64, an AVX2 CPU, an NVIDIA GeForce RTX card (AMD RDNA 2 and newer is experimental), and your own copy of the game. 16 GB of RAM and an SSD are recommended.

**This repository contains no game files, game code, saves, or NVIDIA/Microsoft binaries.** To build it, follow the [VODKA README](UPSTREAM-README.md#build-from-source).

## License and credits

GPL-3.0, see [LICENSE](LICENSE). Beddie is a modified version of **VODKA** by skuza, itself a fork of **larp**, which builds on **VIctory** by Marvisak and contributors. The pipeline cap and the grading of graphics cards are adapted from **[clancy-larp](https://github.com/ka1qux/clancy-larp)** 1.9.2 by ka1qux and contributors (GPL-3.0). The card memory priorities are adapted from **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** v0.5.1 (GPL-3.0). Frame pacing and the buffer view helpers come from **[vodka-rdna](https://github.com/VGLALALA/vodka-rdna)** by VGLALALA and contributors (pacing first by Zelbrad, VIda-LARP), the choices on thread priority and the driver cache from measurements by **[larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot)**, and the half-size interface, the lighter ray tracing values and the present queue from **[AMER](https://github.com/MorizBrasco/amer)** by Moriz Brasco, adaptive pacing and the disk priority from **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** v0.5.3. Buffer copies and card heaps made ahead follow **larp-dilih**, the VRAM reservation **[funk-larp](https://github.com/funkyraptorzz/funk-larp)** (first in LarpCity Neo), the ray tracing counts on the card **[larp-x3d](https://github.com/90zimara/larp-x3d)**, and the refresh rate setting an idea in AMER (all GPL-3.0). The VRAM budget rules come from VODKA's pull request #3040 by **pitxyqq**, and the Console look from settings published by **@h4nkick**, close to larp-more-better's PS5 Pro preset. The simplified launcher also took cues from **[Tequila](https://github.com/recompdev/tequila)** (GPL-3.0). Typeface: Exo 2 (SIL OFL 1.1). Full upstream credits are in [UPSTREAM-README.md](UPSTREAM-README.md#license-and-credits).

Beddie is an independent community project. It is not affiliated with or endorsed by the game's developer or publisher, Microsoft, or NVIDIA.
