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
