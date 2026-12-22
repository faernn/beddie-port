## Beddie 2.0'da yeni

- Timsah logo ve neon tasarım; F9, F10 ve shader ekranları aynı renklerde.
- Güncelleme artık launcher'ın içinden (⋯ menüsü). 1.0'dan 2.0'a bir kez elle geçilir.
- Grafik modları 6, 8, 12 ve 16 GB kartlar için yeniden ayarlandı.
- Düzenli kare aralığı ve daha hassas FPS sınırı (VODKA 0.9.0), F10'dan açılıp kapanır.
- Intel'de `insertq` doğrudan çalışır, çizim listeleri ertelenmez, P+E işlemcilerde E çekirdekleri de kullanılır.
- 8 GB'de 6400 MB VRAM bütçesi; DLSS-G belleği kapanınca geri verilir; RAM azken sürücü önbelleği zorlanmaz.
- İsteğe bağlı: overlay'leri oyuna sokma ve Windows Defender'dan oyun klasörünü çıkarma.
- Overlay sonrası kesik fare düzeldi. F9'da kare süresi (ms).

2.0 yeni bir klasöre çıkarılırsa ilk shader hazırlığı baştan yapılır. RAM doluysa hazırlık yavaşlar; açık programları kapatmak hızlandırır.

## İndir

**[Beddie-win64.zip](https://github.com/faernn/beddie-port/releases/download/@TAG@/Beddie-win64.zip)** dosyasını indir. VODKA'nın kurulu olması gerekmez.

1. ZIP'i SSD'de yeni bir klasöre çıkar.
2. `beddie-launcher.exe` dosyasını aç ve oyun klasörünü seç.
3. Görünümünü seç ve **Oyna**'ya bas. Eksik bileşenler (D3D12, DLSS) kendiliğinden iner.

İlk shader hazırlığı uzun sürebilir. Sonraki açılışlar çok daha kısadır.

**Gerekenler:** Windows 10/11 x64, NVIDIA RTX kart (AMD RX 6000 ve üstü deneysel), oyunun sana ait kopyası. 16 GB RAM ve SSD önerilir.

**Bilinen durumlar:** İşlemci kullanımı yüksek olabilir. 6 GB kartlarda hızlı sürerken uzaktaki dokular geç netleşebilir. AMD kartlarda henüz ölçülmedi.

## New in Beddie 2.0

- Crocodile logo and a neon design; the F9, F10 and shader screens match.
- Updates now come from inside the launcher (⋯ menu). Moving from 1.0 to 2.0 is a one-time manual download.
- Graphics looks retuned for 6, 8, 12 and 16 GB cards.
- Smooth frame pacing and a finer frame rate limit (VODKA 0.9.0), toggled in F10.
- `insertq` runs directly on Intel, draw lists are not deferred, and E cores are used on P+E processors.
- 6400 MB VRAM budget on 8 GB; DLSS-G memory given back when off; the driver cache is not forced in when RAM is short.
- Optional: keep overlays out of the game, and leave the game folder out of Windows Defender scans.
- Choppy aiming after an overlay is fixed. Frame time (ms) in F9.

Extracted to a new folder, 2.0 prepares shaders from the start once. Preparation slows down when RAM is full; closing other programs speeds it up.

## Download

Get **[Beddie-win64.zip](https://github.com/faernn/beddie-port/releases/download/@TAG@/Beddie-win64.zip)**. You don't need VODKA installed.

1. Extract the ZIP to a new folder on an SSD.
2. Open `beddie-launcher.exe` and choose your game folder.
3. Pick a look and press **Play**. Missing components (D3D12, DLSS) are downloaded for you.

The first shader preparation can take a long time. Later starts are much shorter.

**You need:** Windows 10/11 x64, an NVIDIA RTX card (AMD RX 6000 and newer is experimental) and your own copy of the game. 16 GB of RAM and an SSD are recommended.

**Known issues:** processor use can be high. On 6 GB cards, distant textures can sharpen late when you drive fast. Not yet measured on AMD cards.

---

Based on [VODKA](https://github.com/skuza-oss/vodka) 0.7.6 by skuza, with picked changes from 0.9.0, GPL-3.0. The source of this release is the tag above. It contains no game files.
