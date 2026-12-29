**Beddie 2.3.0 — bellek dengesi, inceleme düzeltmeleri ve siyah yüzeyler**

2.2'nin koruma hattı sürüyor: donma ve çıkma yerine erteleme ve rütbe. Bu sürümün kazançları topluluk incelemesinin bulgularından ve Clancy/vcrr'nin fikirlerinden geldi; 40 FPS'in ve 2.1'in kazanılları aynen korunur.

## 🛡️ Bellek dengesi

- **Yedek heap kuralı:** 1 GB'tan büyük ayırtmalarda artık iki yedek tutulur — tek yedeğin kur/yık döngüsünün harcadığı bant genişliği biter (kaynak: Clancy 3.1.1)
- **Kategori hedefi (deneysel):** akışın bellek hedefi kartın gerçek boş belleğini izler; 384 MB rezervle kademeli iner, boşalınca geri açar. Kapalı gelir: `LARP_STREAM_STANDING=1` (kaynak: vcrr)
- **Yükleme ekranı sunumu:** present çağrıları ~125 ile sınırlı — yükleme ekranları işlemciyi boşa yormaz
- **Derleyici çekirdekleri (deneysel):** sürücünün shader derleyici iş parçacıkları E-çekirdeklere sabitlenebilir: `LARP_PIN_NV_COMPILER=1`
- **Test modu:** büyük kartlı sınayıcılar 6/8 GB davranışını dener: `LARP_CARD_TEST_MB=6144` (kaynak: xiaohu-launcher'ın kart katmanları, kod baştan)

## 🔧 İnceleme düzeltmeleri

- Bellek korumasının ertelediği shader derlemesi artık kuyruğa geri girer — bir daha hiç derlenmeyerek eksik program bırakılmaz
- Kapalıyken doku önbelleği tamamen uyur (hat ayarı yapmaz)

## 🖤 Yüzeyler

- **F9/F10 siyah tasarım:** saf siyah saydam olmayan paneller, beyaz "Beddie" yazısı ve 2 piksel gradyan çizgi; değerler beyaz. Eski görünüm: `LARP_OVERLAY_THEME=mor`
- Başlıktaki gradyan çizginin genişlik hatası düzeltildi (2.1'deki şerit tesadüfen çalışıyordu)
- **Yeni kare ikon:** gradyan zemin üzerinde timsah, 16-256 px
- **Fluxer düğmesi:** launcher'ın Play sekmesinde topluluk düğmesi
- Oturum log'unda 10 saniyelik işlemci/bellek satırı her hazırlıkta

## 📊 Gerçek oyuncu ölçümü (2.2.4 → 2.3.0, RTX 4050 6 GB, sıcak oturum)

| | 2.2.4 | 2.3.0 |
|---|---|---|
| Takılma (hitch)/dk | 65 | **25 (−%62)** |
| FPS | 19,5 | **21,3 (+%9)** |
| 1% low kare süresi | 42,6 ms | **36,3 ms (−%15)** |

## 🎮 Native motor (deneysel)

- Tequila hattı çalışır durumda; eksik D3D12 bileşeni (Agility 1.620) launcher tarafından kendiliğinden iner
- İlk açılışta bir kez shader dönüştürme + pipeline hazırlığı (~30 dk'ya dek, devam edilebilir); sonra çok kısa
- Native başlamazsa klasik motor otomatik devralır — bir şey bozulmaz

## 🇬🇧 English

**Beddie 2.3.0 — memory balance, review fixes and black surfaces**

- **Memory balance:** two spare heaps above 1 GB allocations (Clancy's rule), the stream category target follows the card's real free memory (opt-in `LARP_STREAM_STANDING=1`, from vcrr), loading screens present at ~125, driver compiler threads can pin to E cores (`LARP_PIN_NV_COMPILER=1`), and a card test mode: `LARP_CARD_TEST_MB=6144`
- **Review fixes:** a compile the memory guard defers goes back in the queue; the texture cache sleeps fully when off
- **Surfaces:** pure-black F9/F10 panels with the white "Beddie" mark and a true-width gradient line (`LARP_OVERLAY_THEME=mor` keeps the old look), a new square icon, the Fluxer button
- **Measured on an RTX 4050 6 GB hot session:** hitches per minute 65 → **25**, FPS 19.5 → **21.3**, 1% low frame time 42.6 → **36.3 ms**
- Native (experimental): the Tequila chain works; the missing D3D12 component downloads by itself. If native won't start, the classic engine takes over

## 🇧🇷 Português

**Beddie 2.3.0 — equilíbrio de memória, correções da revisão e telas pretas**

- **Equilíbrio de memória:** dois heaps de reserva acima de 1 GB, alvo de categoria seguindo a memória livre real (opcional `LARP_STREAM_STANDING=1`), telas de carregamento com present ~125, threads do compilador fixáveis nos núcleos E (`LARP_PIN_NV_COMPILER=1`), modo de teste `LARP_CARD_TEST_MB=6144`
- **Correções:** compilação adiada volta à fila; cache de textura dorme quando desligado
- **Telas:** F9/F10 pretas opacas com marca branca e linha gradiente (`LARP_OVERLAY_THEME=mor` mantém o antigo), novo ícone quadrado
- **Medido em RTX 4050 6 GB:** travamentos/min 65 → **25**, FPS 19,5 → **21,3**, 1% low 42,6 → **36,3 ms**

---

## ⬇️ İndir / Download

**[Beddie-win64.zip](https://github.com/faernn/beddie-port/releases/download/@TAG@/Beddie-win64.zip)** dosyasını indir. VODKA'nın kurulu olmasına gerek yok.

1. ZIP'i SSD'de yeni bir klasöre çıkar.
2. `beddie-launcher.exe`'yi aç, oyun klasörünü seç.
3. Görünümünü seç ve **Oyna**'ya bas. Eksik bileşenler (D3D12, DLSS) kendiliğinden iner.

2.2'den launcher içinden güncelleme (pembe nokta → Update and restart) aynen çalışır.

**Gerekenler:** Windows 10/11 x64, NVIDIA RTX kart (AMD RX 6000+ deneysel), oyunun sana ait kopyası. 16 GB RAM ve SSD önerilir.

**Bilinen durumlar:** 6 GB kartlarda hızlı sürerken uzaktaki dokular geç netleşebilir. Yüksek işlemci kullanımı hazırlık sırasında normaldir.

---

Based on [VODKA](https://github.com/skuza-oss/vodka) 0.9.2 by skuza, with picked community changes, GPL-3.0. The source of this release is the tag above. It contains no game files.
