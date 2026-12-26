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

VC commit'leri (dal-a..HEAD eşlemesi yapılırken tek-sahip kuralına dikkat:
#48/#41 bizim pressure.rs ile aynı bölgede — ya VC mekanizması ya bizimki):

- [ ] dea345e0 — boş title belleği RAM kıtayken RAM'den çıkar (`LARP_TRIM_EMPTY_PAGES`)
- [ ] 0e10bed0 — boşta kalan upload arena'ları geri ver (#48 ailesi)
- [ ] 975d9130 — upload bekleyenleri alan dönünce uyan (#37)
- [ ] 7f51f334 — okuma sonrası boşta sayfa bloklarını geri ver (#41)
- [ ] 68445d83 — tembelleşen okuma bloklarını kuyruk kaydırmadan emekliye ayır (#39)
- [ ] 33f9bd49 — cap tahliyelerini trim başına bir kez say (#34/#38 ailesi)
- [ ] #38 tam commit — tutulan dokular gerçek limite kadar kırpılır
- [ ] 3e90a0b9 — heapfeed scratch sadece upload replay'e (#47 ailesi)
- [ ] 15f9ab83 — xmem sayfa sorgusu bölüm ödünçler
- [ ] #44 — RT iş belleği basınç altında eski tamponlarla doldurulmaz
- [ ] #165 — PC'ye kopya belleği kopya bitince serbest
- [ ] #63 — dinlenen komut listeleri upload tamponlarını bırakır
- [ ] 12 GB render-target paylaşımı + <14 GB küçük rezerv blokları + paylaşılan
      bellekte yaprak güvencesi (`LARP_ALIAS_SHARE=0` ile kapanır)
- [ ] 1.1.1 başlığı: 06f72da4 — ilk bind'ler sadece shader'ı ortak pipeline'ları
      bekler (25 PC'de FG çökmesi; kararlılık için dalga A'ya alındı)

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
