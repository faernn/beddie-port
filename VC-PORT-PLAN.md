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

---

# 2.3 planı — 28 Aralık 2026 araştırması (Tequila 0.8.1, Darner 27.01, LMB 0.9.1, VC 1.1.4, Clancy 3.1.1)

Öncelik sırası: etki × kesinlik ÷ emek. Kaynakların hepsi `_research/` altında güncel.

## Hat 1 — Native motoru v0.8.1'e yükselt (başlık işi)

Gömülü motor v0.7.1; 0.8.1'de native tarafta 125 commit + 80k satır, **crate yapısı
aynı** (temiz re-vendor). Topluluğun "stutter ciddi azaldı, 1% low daha iyi" dediği
küme burada:

- [ ] **N-1 re-vendor**: `native/`'i v0.8.1'den yeniden al; bizim 3 uyarlamayı redo
      (tequila-overlay vendor dosyaları + modman yolu + pack workspace). ORTA (mekanik)
- [ ] **N-2 stuck-pipeline**: 30 sn'den uzun derlenen pipeline kareyi bloklamaz,
      çizimleri atlanır (tequila-pc render/pipelines.rs:138). KÜÇÜK
- [ ] **N-3 pacing**: geç resim toleransı (≤2 ms), yeniden çapa (pace.rs/vblanks.rs). ORTA
- [ ] **N-4 ön-derleme**: +659 pipeline, cache yeniden kullanımı, sampler-probe
      zehirlenmesinin önü (pipelines.rs:194). KÜÇÜK
- [ ] **N-5 kilit trafiği serisi**: descriptor/lists/overlap/presents/texture-upload
      kilit dışı serisi + `LARP_PC_FUTEX_OPT`/`JOBS_OPT2`/`COMMANDS_OPT`. ORTA (seri halinde)
- [ ] **N-6 0.8.1 VRAM**: 4→1 MiB buffer heap'leri, toplu doku bırakma + PDH'li
      tahliye-geri-kazanımı, 50→8 ms bekleme, prepare RAM üst sınırı + sürücü-derleyici
      çökmesine dayanıklılık. KÜÇÜK-ORTA
- [ ] **N-7 GI/ghosting** (Steady Indirect Light + GI izleri + RR history): **varsayılan
      KAPALI** (upstream 0.8.1 de öyle) — shader override DXIL'leriyle. ORTA-YÜKSEK
- Klasik taraftan (farklı ağaç, yeniden yazım): başlangıç çökme korumaları (0.8.1),
      AMD foliage fix, sarı filtre, F9 overlay döngüsü — ayrı iş.

## Hat 2 — Klasik motor (0.9.2 tabanı) küçük-orta işler

- [ ] **K-1 Clancy second-empty-heap kuralı** → `heaps.rs`: upload yedek heap'i
      düşük RAM'de 1'e düşürmek dakikada 10-25 kez kur/yık döngüsü yapıyor; kural:
      2 yedek kalır, yalnız commit sıkı **ve** fiziksel baskı kritikse düşer
      (Clancy ea459c35 + 6425ba12). KÜÇÜK — ilk iş.
- [ ] **K-2 VC `14e5476b`**: bellek için atlanan pipeline'lar dünya çalışınca yapılır
      (prepare-stall bölgemiz). KÜÇÜK-ORTA
- [ ] **K-3 LMB calm.rs**: kept-mip TTL tahliyesi (45 sn, 8 MiB üst sınırı) —
      churn pop-in'i azaltır, ~130 satır kendine yeten. KÜÇÜK
- [ ] **K-4 LMB mips retry sıralaması** (mips.rs:2583-2760): reddedilen büyüme
      sonrası yeni istek korunur, retry seviyeleri yeniden ister. ORTA
- [ ] **K-5 LMB pager**: `limit_growth_to_free_memory` + title bellek yöneticisine
      karşı deadlock tespiti/kurtarma (pager.rs:522, 816-824). ORTA
- [ ] **K-6 VC `2bfc2617` + `a0fc495e`**: frame-pool bekleme + script-list guard;
      "Windows bellek limiti" overlay'i. KÜÇÜK
- [ ] **K-7 koordinat-anahtarlı doku önbelleği** (2.2 incelemesinden): anahtar
      akış koordinatlarından, hash yalnız yazımda. ORTA
- [ ] **K-8 VC perf serisi seçme**: `acb82330` (loaded-mip bekleme kuyrukları),
      `11017463`/`c8b1bb11` (kuyruk), `86057e9a` (blob arama shard), `212ca3c1`
      (bağlama kararları önceden). HER BİRİ KÜÇÜK
- [ ] **K-9 VC serbest-bellek tutma ailesi** (`d1168b59` + `a61461ef` + `3f0c1baf`):
      döngünün en büyük VRAM/use-after-free düzeltmesi — kendi dalgası, 2.4'e
      taşınabilir. BÜYÜK
- [ ] **K-10 RAM-VRAM baskı ayrıştırması** — ölçüm şartıyla (2.2 incelemesi).
- Kapsam dışı: segment heap (Clancy'nin kendi ölçümü kazanç göstermedi),
  path tracing, Anti-Lag 2 (AMD), native-engine commitleri (bizim native Tequila).

## Sıra

1. K-1 (küçük, hemen) → 2. N-1 re-vendor (başlık) → 3. K-3 + K-2 → 4. N-2/N-4/N-6
   → 5. K-4/K-5 → 6. N-3/N-5 → 7. K-7 → 8. K-6/K-8 → 9. K-9 (2.4 olabilir)
## 2.3 kesinleşen kapsam (29 Aralık — kullanıcının seçimi)

- ✅ **K-1** heap kuralı — 2.2.4'te gönderildi (e38bc622)
- ✅ **K-2** later pass — 2.2.4'te gönderildi (e38bc622)
- [ ] **K-10** RAM-VRAM baskı ayrıştırması — YAPILACAK
- [ ] **K-19** STREAMED_RETURNS + STREAMED_SHARE — YAPILACAK (öncelik)
- [ ] **K-25** streaming bütçesi boş VRAM'i izler + tam-tarama atlama — YAPILACAK
- [ ] **K-26** yükleme ekranı present üst sınırı + derleme iş parçacığı sabitleme — YAPILACAK
- Diğerleri (N-1, K-3…K-28) 2.4+'a: kullanıcı kararı "şimdilik kalsın".

Ölçüm: 2.2.2 vs 2.3 — hitch/oturum, 1% low, native açılış süresi, pop-in şikayetleri.

---

# 2.3/2.4 adayları — xiaohu-launcher 4.1.0'dan (30 Aralık, klon: `_research/xiaohu-launcher`)

Kaynak: larpxiaohu/xiaohu-launcher (aynı larp ailesi, tam fork — 5 fikir kullanıcının listesinden):

- [ ] **X-1 VRAM boşaltma (launcher)** — hangi program ne kadar VRAM kullanıyor listeler, seçilenleri kapatır: DXGI per-process sorgusu (IDXGIAdapter3::QueryVideoMemoryInfo + process handle) + liste arayüzü. ORTA. Tarayıcı/launcher'ların tuttuğu VRAM'i bırakır.
- [ ] **X-2 6 GB taklit test modu (motor)** — kartın bütçe/hedefini 6/8 GB'a kestiren anahtar; büyük kartlı tester'lar düşük VRAM davranışını dener (incelemenin istediği şey!). Xiaohu'da `--card-8gb` benzeri. KÜÇÜK — cardmem figures üstüne clamp.
- [x] **X-3 Yumuşak VRAM yöneticisi** — bizde zaten var: baskı makinesi (Tight/OnDemand tek-adım) + K-10 ayrıştırması + K-1 2-yedek kuralı aynı davranışı veriyor. Karşılaştırma: Xiaohu'nun "128 MB'da geri açma" ≈ bizim K-10 esnek taban. ✓
- [ ] **X-4 Zayıf işlemci profili (launcher)** — çizim mesafesi + su ayrıntısını azaltan yeni görünüm varyantı (mevcut Akıcı/Dengeli/Net/Konsol sırasına "Zayıf işlemci" eklenir). ORTA.
- [ ] **X-5 Gereksiz derinlik kopyaları** — xiaohu-gpu'nun depth/water hedef havuzlarında; bizim depth-twin/RTX-4050 uyarlamanın komşusu — önce bizim ağaçta karşılığı var mı diye study gerekli. ORTA, belirsiz.

Sıra önerisi: X-2 (küçük, incelemenin istediği test aracı) → X-1 (launcher, kullanıcıya görünür) → X-4 → X-5 (önce var mı çalışması).

---

# 2.3 ekleme 2 — vcrr 0.6.1 / PengVIn 0.3.3 / vodka-rdna 1.5.0-pre (29 Aralık)

## En yüksek değerli yeni madde

- [ ] **V-1 Prewarm tier varsayılanı "essential" + ölçülmüş seed listesi + arka plan
      boşaltması** (vcrr `290348c` + `278d6fe`, engine_defaults.rs:23, seed_pipelines.rs):
      **pipeline sayısı 99k → 10k** — sihir değil, varsayılan çevirişi + ölçülmüş
      liste. Bizim prewarm/manifest makinası (preload_no_depth_mode + drawn floor +
      K-2'nin later pass'i) bunun karşılığı; yapılacak: varsayılan katmanı küçült,
      RTX 4050'de ölçülmüş seed listesini büyüt, kalanı arka plana at. KÜÇÜK.
      **2.3'ün en yüksek değerli tek maddesi** (2.2.3'te 100.351 pipeline hazırlığı
      yaşandı).

## Hat 2'ye eklenenler

- [ ] **K-19 STREAMED_RETURNS + STREAMED_SHARE** (PengVIn 0.3.3, pager_vram.rs):
      RAM'e düşen doku blokları kartta yer açılınca **tekrar VRAM'e yükseltilir**
      (8/tick); akan geometriye VRAM'in ⅛'ü korunaklı taban, açlıkta önce başkaları
      boşaltılır. Bizim pressure makinesinin üstüne oturur — bizde tek yön aşağıydı.
      ORTA — 6 GB için en yüksek değerli bellek maddesi.
- [ ] **K-20 SMALL_BLOCK_RESERVE** (PengVIn pager_vram.rs:873-889): idle rezerv
      32→8 + hevesli doldurma. KÜÇÜK.
- [ ] **K-21 XeSS 6x FG kilidi açılır** (vodka-rdna xeunlock.rs:175): libxess_fg.dll
      1.3.1.78'i desen-doğrulamalı bayt yamayla 2..=5 kare; NVIDIA'da da çalışır
      (biz XeSS FG'yi NVIDIA'da 2x ile sınırlıyoruz). KÜÇÜK-ORTA.
- [ ] **K-22 Jaxe bellek tasarrufu** (vodka-rdna `bdfbcd7`, residency_priority.rs +
      memory_saver.rs + kademeli kept-mip): **K-1 residency rütbeleriyle ÇAKIŞIR —
      birleştir**, ayrı yapılan kısımlar: upload/streamed'in RT'den önce tahliyesi +
      kademeli kept-mip mağazası (`LARP_SMART_TRIM`). ORTA.
- [ ] **K-23 Streaming işçi havuzu** (vodka-rdna PR 8/9, mips.rs:1473): çok işçili
      mips-ahead, dalga-batch detile, bütçeli kare-başına drenaj. ORTA.
- [ ] **K-24 `LARP_PIPELINE_CLAIM_DIRECT`** (vodka-rdna make.rs:818): bekleyen iş
      parçacığı kuyruğa girmeden pipeline'ı kendisi yapar — bizim deferred-requeue
      fix'inin (2.2.3) tamamları: kuyruk beklemeden draw thread'i direkt yapar. KÜÇÜK.
- [ ] **K-25 Streaming bütçesi boş VRAM'i izler + tam-tarama atlama** (vcrr
      `59a3d05` + `97c7fcf`): 1,4-5,2 M ret/dk → sıfır; streaming thread zamanının
      %16,6'sı boşalanların taramasından kurtulur. ORTA.
- [ ] **K-26 Yükleme ekranında present üst sınırı + sürücü derleme iş parçacıklarını
      son çekirdeklere sabitleme** (vcrr `97a40c1` + `fc3e33c`). KÜÇÜK.
- [ ] **K-27 Ray-query guard denetimi** (vodka-rdna #349): shader pack'indeki
      replacement'lar hit verisini hit testinden önce okuyabilir (RDNA 4'te ölümcül,
      NVIDIA'da sessiz) — paketteki 13 shader'ı denetle. KÜÇÜK (doğruluk).
- [ ] **K-28 START_EARLY pacing + GLCache 4 GB üstü tamiri** (PengVIn). KÜÇÜK.

## Güncellenmiş 2.3 sırası (etki × kesinlik ÷ emek, RTX 4050 6 GB)

1. **V-1 pipeline sayısını düşür** (küçük, en büyük görünür kazanım)
2. K-1 heap kuralı ✓ (2.2.4'te) + **K-2 later pass** ✓ (2.2.4'te)
3. **K-19 STREAMED_RETURNS/SHARE** (6 GB belleğin en büyüğü)
4. K-11 shader kapısı program-bazlı + **K-24 claim-direct** (erteleyen akışın tamamları)
5. N-8 FG VRAM rezervi + K-15/K-16 baskıya göre süreler/kart-bilinçli VRAM %
6. K-3 sakin mip + K-4 retry + K-22 jaxe birleşimi
7. N-1 native re-vendor 0.8.1 (paralel dal, başlık)
8. K-12/K-13 (Coroq yükleme) + K-25 streaming bütçesi + K-20/K-21/K-26/K-27/K-28
9. K-9 serbest bellek tutma + K-10 baskı ayrıştırması (ölçüm şartı, 2.4'e kayabilir)

---

# 2.3 ekleme — Coroq 1.5.1 / Nerr 7.2 / victory-bogdy (28 Aralık)

## Hat 1'e (native) eklenecekler

- [ ] **N-8 FG VRAM rezervi + histerezi** (Nerr `86c66a5`, card.rs): FG açıkken kısa
      VRAM'de 1 GiB rezerv, 256 MiB anti-thrash, uyarlanabilir cache kırpma. KÜÇÜK —
      "en iyi küçük kazanım".
- [ ] **N-9 RR firefly clamp** (Nerr `2cb070b`, rr_guides.hlsl:108-176): derinlik-
      duyarlı 3×3 HDR clamp — koyu çatılardaki 1-2 px ateşböceklerini öldürür, teller/
      ışıklar korunur. Beer RR guide geçidi gerektirir (bizde raw reflections var).
      KÜÇÜK-ORTA.
- [ ] **N-10 Uyarlanabilir BLAS bayrakları** (Nerr `33220df`, rays.rs:97-125):
      ≤16 GiB kartta statik BLAS'lar FAST_TRACE yerine Default — VRAM kazancı.
      `LARP_RT_ADAPTIVE_MEM` geri çekme. KÜÇÜK.
- [ ] **N-11 Native 0.8.1'in pacing/VRAM işleri** yukarıda N-3/N-6 (zaten listede).

## Hat 2'ye (klasik) eklenecekler

- [ ] **K-11 Shader kapısı program-bazlı** (Coroq `87efdf47`, shader_gate.rs): 256
      kova kilidi yerine **program ailesi başına bekleme** — blob'dan milisaniyeler
      içinde yüklenen pipeline, alakasız ağır derleme yüzünden beklemiyordu (39 sn'lik
      birikmiş bekleme). Bizim 200 ms zaman sınırımızın YANINA aile-bazlı geçvar.
      KÜÇÜK-ORTA.
- [ ] **K-12 Yükleme okuma önceliği** (Coroq `28eb3158` + dstorage.rs:706): ≤6-8
      çekirdekte acil dosya okumaları FIFO'dan çıkıyor, dünya yükleyicisi ~33 ms'yi
      aşınca öncelikleniyor — senin 4P+4E tam bu profil. KÜÇÜK.
- [ ] **K-13 Twin-page bırakma turları** (Coroq `ca60a9cc`, twin_pages.rs:39): gölge
      haritası ikiz sayfaları 240'ar yerine 8'er döner — 48 ms'lik spike. KÜÇÜK.
- [ ] **K-14 DLSS baştan başlama** (Coroq `96e19fe2`): NGX kendi iş parçacığında
      kurulur — pencereye kadar −2,6 sn. KÜÇÜK-ORTA.
- [ ] **K-15 Baskıya göre boşta kalma süreleri** (victory-bogdy host.rs:136-174):
      VRAM ≥%75 → 5 sn yerine 2,5 sn; ≥%85 → 1 sn; RAM önbellekleri de küçülür.
      KÜÇÜK.
- [ ] **K-16 Kart-bilinçli VRAM yüzdesi** (victory-bogdy memory.rs:17-56): ≤6,5 GB
      kartta otomatik %78 hedef, asla 80 değil, %88 üstü uyarı (85'te TDR görülmüş).
      KÜÇÜK.
- [ ] **K-17 Bütçe-ertelenmiş yükleme + retry** (victory-bogdy descriptor/host.rs):
      bütçe sıkışıkken doku yüklemeleri ertelenir, baskı geçince otomatik retry.
      ORTA.
- [ ] **K-18 Launcher uzun oturum fikirleri** (victory-bogdy): failed_early çökme
      sınıflandırması + sürüm başına oturum/FPS geçmişi + tek tık motor rollback.
      ORTA (launcher tarafı).

## 2.3 önerilen sıra (etki × kesinlik ÷ emek, senin makineye göre)

1. K-1 heap kuralı (başladı) → 2. N-8 FG rezervi → 3. K-11 shader kapısı →
4. K-2 + K-6 → 5. K-3 → 6. K-12 + K-13 → 7. N-1 re-vendor 0.8.1 (başlık, paralel dal)
→ 8. K-15/K-16 → 9. K-4/K-5 → 10. N-9/N-10 → 11. K-7 (kapalı-deneysel) →
12. K-14/K-17/K-18 → 13. K-9/K-10 (ölçüm şartı, 2.4'e kayabilir)
