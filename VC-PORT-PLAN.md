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

**Sırada:**
- [ ] #38 — tutulan dokular gerçek limite kadar kırpılır (VC mips/texture serisi: bdef76f8 civarı)
- [ ] 3e90a0b9 — heapfeed scratch sadece upload replay'e
- [ ] 15f9ab83 — xmem sayfa sorgusu bölüm ödünçler
- [ ] #44 — RT iş belleği basınç altında doldurulmaz
- [ ] #165 — PC'ye kopya belleği kopya bitince serbest (943bd8ff civarı)
- [ ] #63 — dinlenen komut listeleri upload tamponlarını bırakır
- [ ] 06f72da4 — ilk bind'ler sadece shader'ı ortak pipeline'ları bekler (1.1.1 FG çökmesi)
- [ ] ek perf serisi (5e00ed2a, d2321fe6, ba21acf9, 2687506f, c8d81894, 153f2880, 690d558c, 4978ac0e) — tek tek değerlendir

### Dalga B — takılma/yükleme (LARP_HITCH_MS ile ölçülür)

- [ ] 82bd68cd — bir karenin shader beklemeleri tek saniyede toplanır (BAYRAK yama)
- [ ] 6bc3164d — vazgeçilmiş shader artık her kareyi tutmaz (1 sn kuralı)
- [ ] fc639879 — hazırlık daha erken başlar, güncelleme sıcak başlangıcı bozmaz
- [ ] 45b9ea74 — launcher hazırlığı hatırlar (launcher tarafı)
- [ ] 1f1b23ae — NVIDIA'da her pipeline'ın ilk bind'i sıraya girer
- [ ] 4e882ee0 — beklerken hazır dokular önce işlenir (#220)
- [ ] 9685184d + b4ecce5c — bekleyen kuyruk parçaları/inline kuyruklar
- [ ] 7c11cd93 — sabitlenmiş doku kuyruğu yeniden kullanılır (#72)
- [ ] 733b59a7 — uzak pencere seçme shader'ı geçken atlanmaz (#189)
- [ ] #245 #55 #204 — küçükler (biten okuma sayılmaz / küçük okuma büyükü itmez /
      ses-titreyim değişimi hızlı listeyi bozmaz)

### Kapsam dışı (şimdilik)

- VC: relay (çökme raporu sunucusu), tek-uzun-sayfa launcher, VRAM tahmini
  (biz bilinçli kaldırdık), 41 yol shader'ı far tamiri (3.0 ölçümünden sonra),
  kod-temizliği serisi
- Tequila: native PC renderer (3.x vizyonu), launcher yeniden tasarım
- Tequila'dan alınacaklar (ayrı küçük iş): FPS >60 limitleri (80/100/120/144/240),
  FG kamera Gerçek/İzgeçrim, cardawake thread (Dal C borcu), hibrit yükleme
  iş parçacıkları

## Sıra

1. İŞ 1 (F9/F10) → 3.0test2 build
2. Dalga A → 3.0test2 (ya da test3) + BEDDIE-CHANGES
3. Dalga B → aynı test turu
4. Oyunda ölçüm: 2.1test / 3.0test / 3.0test2 karşılaştırması → 3.0 damgası
