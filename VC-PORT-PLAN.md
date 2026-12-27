# 3.1 planı — iki paralel iş

Durum: 3.0test (`5417e5d9` öncesi `29e20769...` sha'lı zip + `runtime_status` düzeltmesi) testçilerde.
Bu dosya 3.0 ölçümü bitene dek yapılacakların haritası. Kaynak: `_research/vodka-continued`
(VC, GPL-3.0 — bizimle AYNI tabandan fork: 0.9.2 = 330ec304; yamalar durağan uygulanır)
ve `_research/tequila` (0.7.0, ayrı hat — fikir portlanır).

Yöntem: her yama tek commit, testleriyle; risklilere env anahtarı (VC'nin kendi
anahtarları korunur: `LARP_ALIAS_SHARE`, `LARP_TRIM_EMPTY_PAGES` ...); her yama
BEDDIE-CHANGES'e "nereden" satırıyla işlenir.

## İŞ 1 — F9/F10'u Beddie 2.0 görünümüne döndür (kullanıcı istedi, ÖNCE)

3.0'ın F9/F10'u 0.9.2'nin yeni panel tasarımı (larp-overlay). 2.0'ınki: eski düzen
+ yuvarlak köşeler + ember/gün batımı renkleri + Türkçe.

- [ ] dal-a `crates/larp-gpu/src/overlay.rs` (1549 satır) + `overlay/perf.rs` +
      `overlay/sheet.rs` çizim stilini çıkar: köşe yarıçapı, satır düzeni, başlık,
      opaklık, renkler
- [ ] yeni `larp-overlay` draw/layout'a 2.0 görünümünü uygula (Veri = yeni PerfView,
      Görünüm = 2.0) — mimari 0.9.2'de kalır
- [ ] F10: 3.0 katalog sistemi kalır; panel çerçevesi/tema 2.0 hissi verir
- [ ] Türkçe F9 hâlihazırda var (words + tr.txt) — 2.0 görünümüyle birleşsin
- [ ] yeni build: 3.0test2

## İŞ 2 — vodka-continued A + B portları (3.0test2'ye ya da 3.1'e)

### Dalga A — bellek (6 GB kart; VRAM overlay + basınç loglarıyla ölçülür)

**Uygulananlar (cherry-pick, yazarlık korunur):**
- [x] 78296cc7 ← dea345e0 — boş title sayfaları RAM'den çıkar (`LARP_TRIM_EMPTY_PAGES`)
- [x] fee02bb6 ← 0e10bed0 — boşta upload arena'ları geri verilir (#48)
- [x] 6a640d34 ← 975d9130 — upload bekleyenleri uyanır (#37)
- [x] c6630a51 ← 7f51f334 — okuma sonrası blok geri kazanımı (#41)
- [x] f93de2d3 ← 68445d83 — mips tembel okuma blokları (#39)
- [x] 25cbc34a ← 33f9bd49 — cap tahliyeleri bir kez sayılır
- [x] 1beea8f2 ← 42c142bf — 12 GB render-target paylaşımı + küçük rezervler
- [x] 8460f4cd ← 3e90a0b9 — heapfeed scratch sadece upload replay'e
- [x] 9b08105f ← 15f9ab83 — xmem sayfa sorgusu bölüm ödünçler
- [x] 9f5d04a4 ← bdef76f8 — şişkin tembel doku deposu bırakılır (#38)
- [x] e133006e ← 943bd8ff — read-back tutukları gönderim bitince serbest (#165)
- [x] 26c146fe ← 4978ac0e — tamamlanan listeler terfi önce kırpılır (#63)
- [x] 6d6453e9 ← 06f72da4 — ilk bind'ler shader'ı ortak pipeline'ları bekler
      (`LARP_PSO_FIRST_BIND_LOCK=all` eski hâli; 25 PC'de FG çökmesi)

Atlandı: 14b3dd9c (mips eviction modeli LarpCity #5691 compaction + hole-credit
ile çelişiyor — elle birleştirme gerekli). Ek perf serisi (5e00ed2a, d2321fe6,
ba21acf9, 2687506f, c8d81894, 153f2880, 690d558c) — tek tek değerlendirilecek.

### Dalga B — takılma/yükleme (LARP_HITCH_MS ile ölçülür)

**Uygulananlar:**
- [x] d87de736 ← 82bd68cd — bir karenin shader beklemeleri tek saniyede toplanır (BAYRAK)
- [x] df09c719 ← 4e882ee0 — beklerken hazır dokular önce (#220)
- [x] f1dfe877 ← 9685184d — bekleyen kuyruk parçaları doğrudan eklenir
- [x] a97c75ae ← b4ecce5c — beş bekleyen kuyruk inline
- [x] 35c677f5 ← 7c11cd93 — sabitlenmiş doku kuyruğu yeniden kullanılır (#72)
- [x] cd69b30e ← 733b59a7 — uzak pencere seçme shader'ı geçken atlanmaz (#189)
- [x] badbefbb ← 6bc3164d — vazgeçilmiş shader her kareyi tutmaz (1 sn kuralı;
      500 ms bütçe tekrar harcanmaz; 17 sn'lik derleme 2 FPS'e düşürüyordu)
- [x] 58318c29 ← fc639879 — hazırlık daha erken + güncelleme sıcak başlangıcı bozmaz
- [x] 6f6a3972 ← 128c42db — biten/iptal doku okumaları yük sayılmaz (#245)
- [x] bf538d53 ← a24a67da — ses/kumanda değişimi sıcak manifesti korur (#204)
- [x] 04c2d125 ← bde30106 — Xbox titreme kazancı DualSense'siz korunur

**Atlandı:**
- 14b3dd9c (Dalga A) — LarpCity #5691 compaction ile çelişir, elle birleştirme gerekli
- 1f1b23ae — 06f72da4 tarafından aşıldı
- #55 (küçük okuma büyükü itmez) — VC'de ayrı commit bulunamadı, 3.2'ye

#### Kapsam dışı (şimdilik)

### Nerr 7.1 adayları (klon: `_research/nerr`; 7.x = kendi native motoru, 5.x = klasik)

Denetim durumu (build 1d776cb8 sonrası):

- [ ] **sRGB default-view** — Nerr'in klasik ağacı 0.9.2'den evrilmiş (`pc_format`,
      stand-in sistemi); bizim `resource.rs::view_format` ile farkı çözülüp
      çift-gamma düzeltmesi uyarlanacak (telefon selfie'lerinde açık siyahlar)
- [ ] **AVX2 buffer shadow diff** (`LARP_PC_BUFFER_DIFF`, PCIe yazısı −%83) —
      0.9.2'nin write-watch'ı ile örtüşme kontrolü şart, çift-diff olmasın
- [ ] **Pagefile commit tabanının RAM tabanından ayrılması** — 16 GB RAM'de
      sahte çok-dakikalık shader-bar durmasını önler (bizim prepare-stall ile
      aynı bölge; tek-sahip kuralı)
- [ ] **Önbellek rötarları**: placed-view 512→16.384, kopya memo 64→1024,
      texture_at 16k→64k (çerçeve başına ~30k malloc/free)
- [ ] **RR feature-slot anti-flap** — NGX yaratımı 0,1 sn blokluyordu
- [ ] **7+4 async bölünmesi + LARP_LATE_MOST RAM ölçeklemesi** — konfigürasyon
- [ ] render/likely.bin hazır pipeline paketi + hot-library.bin — orta iş

Not: Nerr 7.x Hustler native motoru (C# launcher); 5.x çizgisi klasik larp.
Kaynak: PATCH-NOTES.md. Yöntem yine "fikir Nerr'den, kod baştan".

## Kapsam dışı (şimdilik)

- **4.0 vizyonu — Tequila'nın native renderer'ı (larp-recomp):** kapalı-açık denge
  incelendi; Tequila'nın public ağacında crate hazır ama **çağrılmıyor** (tam
  native yol yayınlanmamış). Yol: crate'i portla + `LARP_RECOMP=alloc,sync,lookup`
  ile kendi motorumuzdan wire et (alloc/sync/lookup larp-gpu'suz saf; render/
  tables Tequila GPU köprüsü ister) + loader'a title-TLS keşfi. PoC 3.1'de,
  genişletme 3.2'de; 42 FPS'in tamamı için hazır-pipeline altyapısı da gerek.
- VC: relay (çökme raporu sunucusu), tek-uzun-sayfa launcher, VRAM tahmini
  (biz bilinçli kaldırdık), 41 yol shader'ı far tamiri (3.0 ölçümünden sonra),
  kod-temizliği serisi
- Tequila: launcher yeniden tasarım
- Tequila'dan alınacaklar (ayrı küçük iş): FPS >60 limitleri (80/100/120/144/240),
  FG kamera Gerçek/İzgeçrim, cardawake thread (Dal C borcu), hibrit yükleme
  iş parçacıkları

## Sıra

1. İŞ 1 (F9/F10) → 3.0test2 build
2. Dalga A → 3.0test2 (ya da test3) + BEDDIE-CHANGES
3. Dalga B → aynı test turu
4. Oyunda ölçüm: 2.1test / 3.0test / 3.0test2 karşılaştırması → 3.0 damgası

---

# 2.2 planı — iki özellik + native yargısı (26-27 Ara 2026 araştırması)

Kaynaklar (hepsi `_research/` altında klonlu, GPL-3.0 — yöntem: "fikir onlardan, kod baştan"):

- **Darner** (`base-next` @ 49ed215, TrustNo1) — kendi PC-native motoru + taşınabilir alt sistemler
- **LMB** (larp-more-better 0.8.1, engine ec5b73a, taban 0.6 → biz 0.9.2'deyiz, ağır çakışma beklenir)
- **Tequila** (v0.7.1 tag'i — native ağacı orada; çalışma ağacı v0.6.0'da, larp-recomp orada ÇAĞRILMIYOR)

## Özellik 1 — Dokuları önceden çevirme (çevrimdışı detile önbelleği)

Durum: 0.9.2'de Xbox dokuları okuma anında CPU'da çözülüyor (`mips.rs` — dosyanın
kendi notu: "detiling on the card would save..."). Üç porttan gerçek çevrimdışı
karşılık yalnız Darner'da: `crates/darner-pipeline` — blake3 içerik-adresli önbellek,
anahtar = dönüştürücü kimliği + sürümü + girdi baytları; geçersizleme anahtardan
doğar (TTL yok); depo `%LOCALAPPDATA%\...` altında sürümlü klasör.

- [ ] detile işini bağımsız CLI'a çıkar: dönüştürücü kimliği + sürüm alanı olan tek birim
- [ ] blake3 içerik-adresli depo: `%LOCALAPPDATA%\beddie\prepared` (sürümlü klasör,
      eski build önbelleğine dokunma); kaynak ağacın içine yazmayı reddeden kök koruması
- [ ] okuma hattına: önbellek isabeti → diskten doğrudan; ıskalama → mevcut CPU detile
- [ ] kapasite kelepçesi 12-18 GB (env) + LRU tahliye; "en çok kullanılan" seçimi
      cardmem'in Streamed havuz sayaçlarından
- [ ] `LARP_PREPARED_TEXTURES` (varsayılan kapalı ilk tur) + BEDDIE-CHANGES + testler
- [ ] beklenti: bölge geçişi/hızlı araç takılmaları azalır; ortalama FPS değişmez;
      ilk hazırlık uzar, disk gider

İş: ORTA. Referans: darner-pipeline (cache.rs:25-33 anahtar kurgusu), LMB'nin
untile ring'i (GPU-compute, yükleme anı — fikir olarak bizim hit/miss hattına).

## Özellik 2 — PC'ye göre bellek yönetimi (Dalga C)

Durum: 2.1'in en güçlü tarafı (VC Dalga A 13 yama + PengVIn basınç makinesi +
residency alias pool). Eksik kalan kalıntılar:

- [x] **C1 residency öncelik katmanları** — streamed doku havuzları LOW, hedef havuzu HIGH
      (`LARP_RESIDENCY_STREAMED_LOW`); D3DMA fork'unun hazır `POOL_DESC::ResidencyPriority`
      yoluyla. Darner fikri, kod shim'de yeniden yazıldı. ✓ 2.2
- [ ] **C2 card_budget kelepçesi + raw-RR sırasında paylaşılan GPU belleğini kapama**
      (LMB) — 16 GB kartların olayı; 6 GB kartta etkisiz, ertelendi.
- [x] **C3 RAM koruma katmanı** — Darner'ın `memguard.rs` + `compilemem.rs` dosyaları
      olduğu gibi alındı (GPL-3.0, uyarllandı); `pipeline::blobs::pipeline`'a bağlandı
      (`LARP_COMPILE_MEMORY`, `LARP_MEMORY_FLOOR_MB`, `LARP_COMMIT_FLOOR_MB`,
      `LARP_COMMIT_GROWTH`). Nerr'in pagefile adayının büyük kısmı bununla geldi. ✓ 2.2
- [x] **N1 pipeline ön-derleme + derlenmiş-blob önbelleği** — 0.9.2'de ZATEN VAR
      (`pipeline/blobs.rs` GetCachedBlob disk önbelleği); araştırma bunu doğruladı. ✓
- [ ] **C4 otomatik doku LOD histerezi** (Darner; KÜÇÜK) — bütçe üstünde/altında
      ~2 sn / ~30 sn ile bir mip düşür/geri al; mevcut mip-drop üstüne politika.
- [ ] **C5 otomatik akış bütçesi** (Darner pager.rs:190-331; ORTA) — oyunun
      ana havuz + 10 kategori bütçesini mapped image'ta 6 GB'a göre yeniden yazar.
      6 GB kartta kalan en büyük kazanım; `DARNER_STREAM_HARD_CAP` karşılığı env.
- [ ] **C6 basınç histerezi + hızlı trim toparlanması** (LMB cardmem; ORTA) —
      bizim kuyruk yamalarıyla aynı dosyaya dokunur; çakışma çözümü gerekir.
      Değerlendirme ölçüme bağlanır.
- [ ] **C7 granül let-go + dökme modeli** (Tequila native space.rs/limit.rs fikri;
      ORTA-BÜYÜK) — 64 KiB granül BAR modeli REBAR ister; bizim REBAR'sız hatta
      uyarlanışı: render hedefleri kartta kalır, dosya dokuları basınçta RAM'e
      döner. REBAR durumu launcher log'undan doğrulanmadan başlamaz.

## Native yargısı (Tequila v0.7.1 derin inceleme)

- Tam motor: 16 crate, ~245k satır; launcher yalnız izleyici (tether), girdi/ses/
  kayıt/F10 dahil her şeyi kendisi taşır; `game_scarlett_master.exe` BLAKE3 + ~100
  sabit offset'e kilitli → **60-120 kişi-gün, tek oyun sürümü. 2.2'ye gelmez.**
- 6 GB kartta çalışma yolu kuramsal olarak var (`card_budget=6144` + RAM dökme +
  NVAPI cvv REBAR-yedeği) ama hiçbir 6 GB testi kayıtlı değil.
- Yine de iki alt sistem klasik hattımıza uyarlanabilir (native gerektirmeden):
  - [ ] **N1 pipeline ön-derleme + derlenmiş-blob önbelleği** (Tequila
        compiled.rs/finished.rs/prepare.rs kurgusu; ~5-10 kişi-gün) — sürüm +
        kart + sürücü + D3D12Core anahtarlı; ilk açılış takılmalarını öldürür.
        Bizim warm manifest'in büyük kardeşi; 2.1'deki 100k pipeline hazırlık
        acısına doğrudan cevap. **Öncelik: C dalından önce.**
  - [ ] **N2** = C7 (üstte).
- LMB SGA step3/step4 (14k satır, RVA'lar 1.0.2.1'e kilitli): 3.2/4.0 PoC —
  tek fonksiyon (descriptor doldurucu) kanıt hedefi.

## 2.2 sırası

1. N1 pipeline blob önbelleği (ilk açılış takılmaları — ölçülebilir en hızlı kazanım)
2. C1+C2+C3+C4 küçük dörtlü
3. C5 akış bütçesi
4. Özellik 1 doku ön-çevirme (ayrı dal, LARP_PREPARED_TEXTURES) → ✓ 2.2'de:
   `crates/larp-gpu/src/prepared.rs` + `mips.rs` `detile`. **Kod incelemesi
   varsayılanı KAPATTI** (içerik hash'i her okumada detileden pahalı);
   2.3'te anahtar akış koordinatlarından gelecek → ✓ 2.2'de:
   yazma-bitti kurgusu (Darner'ın çevrimdışı aracı yerine, okuma anında ilk
   seferde üretip saklar) — `crates/larp-gpu/src/prepared.rs` + `mips.rs` `detile`
5. C6/C7 ölçümle değerlendirme
6. Ölçüm: 2.1 vs 2.2 — hitch/oturum, VRAM medyan, İLK AÇILIŞ hazırlık süresi
   (2.1: 100.351 pipeline), 1% low; hazırlık %100 bitmiş uzun oturum

Kural aynen: tek commit + test + LARP anahtarı + BEDDIE-CHANGES'te kaynak satırı.

# 2.3 aday listesi (28 Aralık 2026 kod incelemesinden)

İnceleme bulguları (üçü de doğru; 1. tanesi 2.2'nin doku önbelleğini kapattı):

- [ ] **Doku önbelleğinin anahtarı koordinat-tabanlı** — içerik BLAKE3'ü her okumada
      detileden pahalı (2048 BC7: ~0,4 ms detile / ~1,5 ms hash). Anahtar = akışın
      kimliği + offset + uzunluk + düzen parmak izi; hash yalnız yazım sırasında
      ya da hiç. Mevcut kod `prepared.rs`'te duruyor, kapalı.
- [ ] **RAM-VRAM baskısının ayrıştırılması** — `heaps.rs::ram_pressure` (2 GB gir /
      3 GB çık) RAM kısayken VRAM büyümeyi keser; bilinçli upstream tasarımı
      (JamesCicada #1675, VODKA cd44b4d4). Ayrıştırma sallantıyı geri getirebilir —
      ölçümle.
- [ ] **Derleme beklemesinin kısılması** — `compilemem.rs` `WAIT_OTHER` 1000 ms →
      ~200 ms adayı; oyunun beklediği iş parçacığı daha az durur, erteleme artar.
      ✓ **2.2'de yapıldı** (200 ms; 2881 test yeşil)
- [ ] **Kademeli doku kalitesi** (= Dalga C'nin C4'ü, Darner histerezisi)
- [ ] **Canlı doku bütçesi** — açılışta bütçe/2 yerine boş VRAM'e göre yumuşak hedef
- [ ] **Yönlü ön yükleme** — hızlı araçta gidilen yönün dokuları önce
- [ ] **Kare süresi koruması** — kare gecikince doku yükleme + arka plan derlemesi o
      kare için kısılır
- [ ] **Ortak disk sınırı** — bütün önbellekler tek 12-18 GB tavan, LRU tahliye
      (prepared.rs'in tavanı bugün açılış başına ve tahliyesiz)
- [ ] **Takılma özeti** — oyun kapanınca tek satır: takılmaların çoğu nereden

Denenecek mevcut anahtarlar (kodda hazır, varsayılan kapalı): `LARP_TTAS_SPINFIX=1`
(işlemci beklemesi), `LARP_CARD_REPROMOTE=1` (VRAM toparlanması) — teker teker.
