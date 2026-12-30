# Beddie değişiklikleri

Taban: VODKA 0.7.6 (`0f331e0`). Değişiklik tarihi: 16 Aralık 2026.

## 2.2: bellek dalga C + native motor (dal `3.0-rebase`)

2.2 araştırması (26-27 Aralık 2026): Darner (`base-next` + `main`), larp-more-better 0.8.1 ve
Tequila v0.7.1 native'i incelendi; plan `VC-PORT-PLAN.md`'de. Değişiklik tarihi: 27 Aralık 2026.
Darner'dan kod alındı: memguard/compilemem dosyaları ve residency fikri; vcrr 0.6.1'den standing-budget fikri alındı; jaxe'den kod alınmadı, fikir seviyesinde.
**Oyunda ölçülmedi.**

**Native motor girdi** (`native/` + `native/pack/`, GPL-3.0 — Tequila v0.7.1'den, onlar da
Darner/Hustler'dan): Tequila'nın native PC motoru kendi Cargo workspace'i olarak `native/`
altında (16 crate, girdi/ses/kayıt/panel dahil her şey; klasik motorla ortak hiçbir build'i
yok), render.pack üretici zinciri `native/pack/` altında (larp-pack + larp-archive +
larp-shader + consumables `native/shaders/`). Launcher'a "Native (deneysel)" başlatma yolu:
Play menüsündeki düğme `native_play` komutunu çağırır; launcher tarafı akış Tequila'nın
`apps/larp/src/native` modülleridir (uyarllandı: bizim veri/önbellek klasörlerimiz, kayıt
kilidi `save_import::TITLE` üzerinden, karta göre tür cetveli `card.rs`'e taşındı,
`LARP_ENGINE=native` / menü `engine = native` seçer, native başlamazsa klasik motor devralır).
EXE kilidi: motor Tequila'nın sabitlediği oyun derlemesine göre (BLAKE3 `b99f876b…`); başka
derlemde "its BLAKE3 is …" der. **Hiçbir kartta Beddie ile ölçülmedi; 6 GB yol Tequila'nın
`card_budget=6144` hazır ayarıdır.** İkililer (tequila-native.exe + tequila_native.dll)
`native/` workspace'inden release'te derlenip paketlenecek.

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| Oyunun yerleştirilmiş salt-okunur dokularının havuzları WDDM residency LOW ister; render hedefi/derinlik havuzu HIGH kalır. Sistem bellek isterken önce akış dokularını karttan çıkarır, hedefler ve alias pool yerinde kalır (`d3d12ma/shim.cpp` `create`, `texheap.rs` `streamed_low`) | açık | `LARP_RESIDENCY_STREAMED_LOW=0` kapatır | Darner `DARNER_RESIDENCY_PRIORITY` fikri (tiers: hedef HIGH, akış LOW); kod D3DMA fork'unun hazır `POOL_DESC::ResidencyPriority` yoluyla yeniden yazıldı |
| Sürücünün shader derlemesi başlamadan PC'nin kalan commit'i bakılır: commit tabanının altına düşecek derleme E_OUTOFMEMORY ile reddedilir ve yapan onu sonra yeniden yapar; boş fiziksel bellek yumuşak eşiğin altındaysa derlemeler tek tek başlar. Sayfa dosyası büyümesi de hesaba katılır (`memguard.rs`, `compilemem.rs`, `pipeline/blobs.rs` `pipeline`) | açık | `LARP_COMPILE_MEMORY=0` bileşeyi kaldırır; `LARP_MEMORY_FLOOR_MB` (1024) ve `LARP_COMMIT_FLOOR_MB` (4096) eşikleri; `LARP_COMMIT_GROWTH=0` sayfa dosyası büyümesini saymaz | Darner `memguard.rs` + `compilemem.rs` (GPL-3.0) — dosyalar olduğu gibi alındı, `crate::` yolları ve anahtar adları uyarllandı; bağlanma noktası bizim `pipeline::blobs::pipeline` |
| **F9/F10 siyah opak tema + gradyan vurgular**: panellerin varsayılan teması siyah olur (gece moru gider) — değiştirilebilir temalar aynen durur. Başlıktaki degrade band kalkar, yerini panelin kendi siyahı + beyaz Beddie + logo gradyanında 2 px alt çizgi alır; F10'da seçili sekme mor dolgu yerine gradyan çerçeve; yükleme ekranı present'ı ~125 ile sınırlı (tema: `siyah`, `LARP_OVERLAY_THEME=mor` eski görünüm) | açık | Beddie 2.3 önizleme onayı (kullanıcı), 2.1'in tasarım hattı üzerine |

| **Kategori hedefi kartın boş belleğini izler**: açılıştaki tahmin (kart boyutundan ~2300 MB) şehir bloğu için biraz küçük kalınca başlık dokuları kırpıp yeniden yapıyordu — hedef, kart bütçesinin altında 128 MB yer kaldıkça 64 MB adımlarla yükselir, kart 48 MB altına düşince geri iner; tahminin altına ve native havuzun üstüne asla (`pager.rs` `standing_next`, `restand_categories`) | açık | `LARP_STREAM_STANDING=0` kapatır | vcrr 59a3d05 "let the streaming pool's budget follow the card's free memory" (GPL-3.0), bizim kategori hedefimize yazıldı |

| **RAM ve kart baskısı ayrı yargılanır**: RAM kısayken (2 GB altı) kartın büyümesi artık tamamen donmaz — kart hedefinin altındaysa bir ademim still gider; hedef üstünde + RAM kısa ise Drain aynen. Baskı makinesinin anti-sallantı tasarımı hedef üstünde korunur (pressure.rs decide_with) | açık | \LARP_PRESSURE_SPLIT=0\ eskisi gibi birleştirir | Beddie 2.3 incelemesinin 2. maddesi (K-10); upstream \cd44b4d4\ birleştirmesinin ölçülmüş gevşetilmesi — Recovery tek-adım kapısı sınırları |

| **Akış dokularının çevrilmiş hâli diskte tutulur**: bir dokunun detile ürünü (linear baytlar) BLAKE3 içerik anahtarıyla saklanır; sonraki açılışlarda aynı baytlar geldiğinde detile yerine tek kopya ile yüklenir. İlk açılış işi öder, sonrakiler hazır alır (`prepared.rs`; bağlanma noktası `mips.rs` `detile` — yalnız bütün-doku okumasının düz yükleme yolu) | **kapalı** | `LARP_PREPARED_TEXTURES=1` dener; `LARP_PREPARED_TEXTURES_GB` (12) bir açılışın yazacağı tavan, `0` yazsın sınırı olmadan | Darner'ın çevrimdışı dönüştürme önbelleği fikri (`darner-pipeline`, blake3 içerik-adresli; GPL-3.0), bizim detile hattımıza yazıldı. **Kod incelemesi kapattı**: anahtar her okumada içeriğin BLAKE3'ünü hesaplıyor ve bu, detilenin kendisinden pahalı (2048 BC7: detile ~0,4 ms, hash ~1,5 ms); GPU çevirmeye uygun büyük dokular zaten önbelleğe gelmiyor; tavan açılış başına, eskiler silinmiyor. 2.3'te anahtar içeriği değil akışın koordinatlarını kullanacak şekilde yeniden yazılacak |

2.1'e alınmış sayılanlar (yeniden iş yok): pipeline blob disk önbelleği (Tequila v0.7.1 `compiled.rs` kurgusunun karşılığı — `pipeline/blobs.rs` zaten `GetCachedBlob`'u diske yazar), akış bütçesinin kategori koruması (`pager.rs` `scale_categories` — LMB v0.6.3'ten 18 Aralık'ta portlanmıştı), residency öncelik çekirdeği (`residency.rs` `LARP_RESIDENCY_ALIAS_POOL`).

## 2.1: VODKA 0.9.2 tabanı (dal `3.0-rebase`)

Motor VODKA 0.9.2 (`695a384`) ile birleştirildi — VODKA'nın son sürümü; proje kapandı. Beddie 2.1'in tüm özellikleri yeni ağaca yeniden bağlandı. Değişiklik tarihi: 25-26 Aralık 2026. **Oyunda ölçülmedi.**

Motor tarafında kaybolup geri gelenler: basınç makinesi kancaları, deferred lists varsayılan kapalı, hibrit işlemcide 4 çeviri iş parçacığı, `slow::prefer_slow`, `LARP_LEAVE_OUT`, `demote_cold`, `trim_idle`, hitch 1%/99.9%, 5-red share. 0.9.2'nin kendiliğinden getirdikleri: cadence + beklenebilir zamanlayıcı, kept_budget/deficit, WarmMode, script_guard, pressure-idle, `take_stopped_lists`, yeni F10 altyapısı, overlay crate'i (`larp-overlay`).

Overlay: Beddie'nin Türkçe kelimeleri yeni `larp-overlay` crate'ine taşındı (`words.rs` + `tr.txt`, 71 yeni satır); danışman çubuğu, uyarı pankartları, bellek havuzları ve Frame Warp notları Türkçe konuşur (`LARP_OVERLAY_LANG=tr`). F9'un markası "Beddie". Ember teması launcher'ın gün batımı moruyla eşleşti (`#120a18`, vurgu `#ff2d95`). F10 bu sürümde İngilizce.

Launcher: Rust arka uç 0.9.2 ile birleşti (üç yönlü birleştirme, ata v0.7.6): ayar profilleri, `game_display`, onarım-yükleme, dxr/pagefile denetimleri, `LAUNCH_RT`, `compare_versions`. Beddie farkları korundu: safe_start, adopt_core, weather-fix varsayılanı, build.rs shader paketi özeti, beddie-port güncelleyicisi, kaya-tarama kayıt aktarımı, RTSS çökme kartının önceliği, oynanmış kayıtların üstüne içe aktarma (her şey yedeğe gider). Ön yüz 2.1'in bilinen-iyi hâli; 0.9.2'nin yeni sayfaları (benchmark, remap, PC Setup incelemesi, mod profilleri arayüzü, Vietnamca) 3.1'de bağlanacak — motor tarafı karşılıkları eksiksiz. Rain fix artık 0.9.2'nin kuralını izler: varsayılan açık, bir kez, dosyanın değeri neyse o.

F9/F10 2.0 tasarımına döndü: başlık bandı (dolgulu şerit + alt çizgi), keskin güçlü çerçeve, 14/16 px yuvarlak köşeler (alpha blend ile oyun köşelerden görünüyor), tema listesi launcher'ınkine eşit. `runtime_status` düzeltmesi: arayüz yine dizi okuyor.

**vodka-continued'dan bellek serisi** (dal `3.0-rebase`, cherry-pick, yazarlık korunur; GPL-3.0): boş title sayfaları RAM kıtayken çalışma setinden çıkarılır (`LARP_TRIM_EMPTY_PAGES=0` kapatır; PC belleği satırı `let_go_empty_mb` yazar — ClemEsBot1); okuma/geri-yazma tampon yığınları 32 MiB başlar; boşta upload arena'ları geri verilir (Ibn_batutta, #48 ailesi); upload bekleyenleri alan dönünce uyanır (#37); okuma sonrası tembelleşen sayfa blokları geri kazanılır (#41); mips tembel okuma blokları kaydırmadan emekliye ayrılır (#39), cap tahliyeleri trim başına bir kez sayılır; 12 GB kartlarda render hedefleri paylaşır, rezerv blokları küçülür (`SHARE_POOL_UNDER`). Oyunda ölçülmedi.

**vodka-continued'dan takılma serisi** (aynı dal): bir karenin shader beklemeleri tek saniyede toplanır — dünyayı yüklerken sıralı 3,5-4,4 sn'lik beklemeler tek saniyeye düşer (ClemEsBot1); vazgeçilmiş shader her kareyi tekrar bekletmez, bütçe 1 sn'ye iner; hazırlık daha erken başlar ve güncelleme sıcak başlangıcı bozmaz; beklerken hazır dokular önce işlenir (#220); doku okuma kuyrukları yeniden kullanılır ve bitenler sayılmaz (#72, #245); uzak pencere seçme shader'ı geç kaldığında atlanan adım geri geldi (#189); ilk bind'ler yalnızca shader'ı ortak pipeline'ları bekler, 25 PC'de görülen DLSS FG çökmesi için (`LARP_PSO_FIRST_BIND_LOCK=all` eski hâli); ses/kumanda değişimi sıcak manifesti korur; Xbox titreme kazancı DualSense'siz korunur. Oyunda ölçülmedi.

## 2.0: Beddie 1.0 ve VODKA 0.7.6 üstüne

Taban Beddie 1.0.0 (`17954c3`), motor VODKA 0.7.6. 1.1'in VODKA 0.7.7 dalı (`beddie-077`) taban alınmadı. Değişiklik tarihi: 22 Aralık 2026. **Hiçbiri oyunda ölçülmedi.**

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| Çizim listelerini oyunun kendi iş parçacıkları çevirir, ertelenmez (`list/thin.rs` `asked_on`) | kapalı erteleme | `LARP_DEFER_LISTS=1` ya da `auto` eskisi gibi | Tequila 0.5.1 bulgusu: `thin_wait` takılmaları bitti, dakikada 29,8'den 11,9 takılma, ortalama FPS aynı. Bizim loglarda en büyük bekleme `thin_wait`. |
| 8 GB kart, başlatıcı bütçe vermediyse 6400 MB'a tutulur (`cardmem.rs` `budget_for`) | açık | `LARP_EIGHT_GB_BUDGET=0` kapatır; `--card-budget` her zaman önce gelir | AMER v5.2.8 8 GB VRAM Optimizer fikri, kod yeniden yazıldı |
| Bütçe aşıldıktan sonra kullanım 128 MB altına inince kartın blokları yeniden "High" önceliğe alınır, en çok 5 saniyede bir, ayrı iş parçacığında (`cardmem.rs` `repromote`, `heaps.rs` `card_heaps`) | kapalı | `LARP_CARD_REPROMOTE=1` | AMER v5.2.8 fikri, kod yeniden yazıldı |
| Oyunun kendi kilidi ve iş kuyruğu beklerken duraklar (`apps/larp/src/spinfix.rs`) | kapalı | `LARP_TTAS_SPINFIX=1` | larp-more-better af6892c, GPL-3.0; kare yığını ayırıcısı alınmadı |
| Kimsenin beklemediği çeviri iş parçacıkları yavaş çekirdekleri tercih eder (`list/thin/slow.rs`) | kapalı | `LARP_XLATE_PLACE=slow-first` | bandaid a0dd1ec, GPL-3.0. Yalnızca liste ertelemesi açıkken bir şey yapar. |
| Intel işlemcide oyunun `insertq` komutu (SSE4a, Intel'de yok) bir yerde ilk hata verdiğinde o yer kalıcı olarak SSE2 koduna atlar; her çalışmada hata yakalanıp yazılımla yapılmaz (`larp-loader/src/console_insn/insertq_native.rs`) | açık | `LARP_PATCH_INSERTQ=0` kapatır | Fikir larp-more-better ve Tequila'dan; kodları LarpCity kaynaklı göründüğü için alınmadı, Beddie için baştan yazıldı. Wine'da gerçek kodla sınandı (8 ve 16 baytlık iki yazma yolu) |
| Heap pass yardımcı iş parçacıkları normalin üstü öncelikte (`heappass.rs` `above_normal`) | açık | `LARP_HEAP_PASS_HELPER_PRIORITY=normal` | Tequila 0.5.1 29c6767, GPL-3.0. EcoQoS kapatma 0.7.6'da zaten vardı |
| Hibrit işlemcide (P+E) gölge işçileri E çekirdeklerini de sayar; asıl işçiler P çekirdeklerinde kalır, ek olanlar serbest (`shadow.rs` `wide_worker_counts`, `host.rs` `WorkerCpus`) | açık | | VODKA 0.9 6c649490 (#4905), GPL-3.0. Çeviri havuzu kısmı alınmadı: 2.0'da ertelenmiş listeler kapalı |

VODKA 0.9.0'dan alınanlar (22 Aralık 2026, oyunda ölçülmedi):

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| **Düzenli kare aralığı (Smooth frame pacing)**: oyun FPS sınırının altında kalınca bir kısa bir uzun kare gelmesin diye flip beklemesini uyarlamalı tutar; 250 ms'den uzun boşluktan sonra ve kare oluşturma açıkken çekilir (`frame.rs`, `frame/framepace.rs`). F10 → Görüntü ve Ayarlar → Ekran'da anlık açılıp kapanır | açık | `LARP_FRAME_PACING=0` | VODKA 0.9.0, @MiB119 #2566 ve 58237bee, GPL-3.0. Beddie 1.0'ın kendi `LARP_EVEN_PACING`/`LARP_SMOOTH_PACING` karesi bunun yerine çıkarıldı (ikisi aynı işi yapıyor, birlikte çalışmamalı) |
| FPS sınırında iş parçacığı başına yüksek çözünürlüklü Windows zamanlayıcısı; son bekleme 1,5 ms yerine 0,6 ms dönerek | açık | `LARP_FRAME_WAITABLE_TIMER=0` | VODKA 0.9.0 `frame.rs`. 0.7.6'da olmayan kısımlar çıkarıldı: oluşturulan kare sayımı, Reflex'in pacing sınırı, residency tikleri |
| DLSS-G'den çıkınca ya da FSR'ye geçince Streamline kaynaklarını bırakır; kısa duraklamalarda tutar (`dlssfg.rs` `streamline_off`, `streamline.rs` `dlssg`) | açık | | VODKA fabbe24d (#4814) |
| Bir overlay fareyi bırakınca ham fare girişi geri alınır; kesik kesik nişan bitti (`mouselook.rs` `ReclaimState`) | açık | | VODKA ff08ad60 (#4069, @Gaetarra) |
| Boş RAM, NVIDIA sürücü önbelleği + 512 MB'tan azsa açılışta önbelleği zorla belleğe almaz, derlemeler işçilerde kalır (`drivercache.rs` `WarmMode`) | auto | `LARP_DRIVER_CACHE_WARM=0` hiç, `=1` her zaman | VODKA 0.9.0 (#4708, #4984, @fromthemoonx), yalnızca karar kısmı |

Alınmayanlar: Reflex otomatik uyku ayarları (0.7.6'dan sonra yeniden yazılan Reflex koduna bağlı), Ray Reconstruction menü geçişi ve boşta SR bırakma (0.7.8 sonrası RR tutma koduna bağlı; 6 GB'de RR zaten önerilmiyor), doku keskinliği/16x AF ve kıyafet titremesi (shader'ları yeniden hazırlatır, sonraya). Kaynağı yasaklı ya da belirsiz olduğu için: ultrawide ışık (Kelvaroq), köşe yuvarlama (JAXE), gece cam titremesi (larp-ultimate), kare grubu havuzu (Vilocity).

Görünüm ve güncelleme:

- Launcher yeni logo ve neon tasarıma geçti (`launcher/src/beddie.css`, `palette.ts`, `theme.css`): koyu mor zemin, altta hafif gün batımı geçişi, neon yalnız seçilende, simgeli yuvarlak sekmeler, başlık görünümlerin solunda, kartlarda ayar etiketi yok yalnız kısa tanım, alt çubuk tek kutu, Oyna düğmesi neon çerçeveli. Sayfa 1280×760 için çizilir, pencere ilk açılışta bu boyda.
- F9, F10 ve shader hazırlama ekranları aynı renklerde (`overlay.rs` `EMBER`, `overlay/sheet.rs` `Ink::Neon`); şeritler ve shader çubuğu mordan sarıya neon. Bu ekranlarda logo yok.
- F10 menüsü %90 boyutta çizilir (`overlay.rs` `MENU_SIZE`), F9 ile çakışmasın diye. F9'un sağ üst köşesinde oyunun kare süresi (ms) yazar.
- Launcher içinden güncelleme 1.1'den alındı (`47c734cf`): `faernn/beddie-port` sürümlerine bakar, SHA256 denetler, ⋯ menüsünden indirip kurar ya da başka sürüme döner. Yeni sürüm varken ⋯ üstünde ve menüdeki satırda pembe nokta çıkar; Oyna sayfasında afiş yok (`brand.ts` `updateBanner`). 1.0.0'da güncelleyici olmadığı için 1.0 kullananlar 2.0'ı elle indirmeli; 2.0'dan sonrası launcher'dan gelir.

Grafik modları (`launcher/src/pc-looks.ts` `PLAN`), VODKA kullanıcılarının X'teki Aralık 2026 paylaşımlarına göre (H4NK, Goosly, MatrixPov ve diğerleri; kullanıcının derlemesi, Beddie ölçmedi):

| | Akıcı | Dengeli | Net |
|---|---|---|---|
| 6 GB | S, Performance, doku −2, kalabalık %40 | S, Balanced, doku −2, %50 | S, Balanced, doku −2, %50, görüş %100 |
| 8 GB | S, Performance, doku −2, %50 | S, Balanced, doku −1, %65 | S, Quality, doku −1, %65 |
| 12 GB | S, Balanced, doku −1, %65 | S, Quality, tam doku, %75 | güçlü kartta X, Quality, tam, %100 |
| 16 GB+ | S, Balanced, tam, %75 | güçlü kartta X, Quality, tam, %100 | X, en güçlü kartlarda DLAA, %100 |

Hepsinde 2× kare oluşturma. Önerilen: 6 GB Akıcı, 8 GB Dengeli, 12 GB güçlü kartta Net, 16 GB+ en güçlü kartlarda Konsol. FPS sınırı oyunun kendi kareleri: zayıf kartlarda ve 6 GB'de 30, diğerlerinde 40, 16 GB+ en güçlü kartlarda 60; Net bir adım aşağıda. Yazıdaki "8 ve 12 GB'de 60" kare oluşturmayla görülen sayı olarak alındı, çünkü RTX 4070 trafikte 42-52 tutuyor (@h4nkick ölçümü). 4K'da ve zayıf kartlarda yükseltici bir adım aşağı.

Arka plan (ZeroHook fikri, kodu kullanılmadı; GS-ZeroHook, GPL-3.0):

- **Overlay'leri oyuna sokma** (Ayarlar → Ekran, `LARP_BLOCK_OVERLAYS=1`, kapalı gelir): `vodka.exe` içinde `ntdll!LdrLoadDll` Steam, Discord, NVIDIA App/GeForce Experience yakalama, AMD Software, Epic, EA ve Overwolf overlay DLL'lerini yüklemez (`larp-loader/src/overlay_block.rs`). Yalnız oyunun süreci etkilenir, programlar çalışmaya devam eder; kapatınca bir sonraki açılışta eski haline döner. Listede olmayan overlay/hook/capture adlı DLL'ler günlüğe bir kez yazılır.
- **Windows Defender** (Sistem → Bilgisayar önerileri): tek tıkla ve bir yönetici onayıyla oyun klasörü, Beddie'nin veri ve önbellek klasörleri ve `vodka.exe` Defender taramasının dışında bırakılır; "Geri al" yalnız Beddie'nin eklediklerini kaldırır (`launcher/src-tauri/src/platform/windows/defender.rs`, kayıt `defender-exclusions.json`). Gerçek zamanlı koruma açık kalır; sürücü kökü, Windows klasörü ve kullanıcı klasörünün kendisi asla eklenmez. "Hepsini uygula" bunu kendiliğinden yapmaz.

İncelenip alınmayanlar (ayrıntı `dist/artifacts/INTEGRATION-REPORT.md`):

- PengVIn shader ısıtma ve uyarlanabilir VRAM: VODKA 0.7.6 oyunun bütün pipeline'larını kaydedip menüdeyken hazırlıyor (`pipeline/created.rs`). Loglarda 219 takılmanın hiçbiri pipeline beklemesi değil (`pso_wait_ms=0`). PengVIn'in uyarlanabilir VRAM'i Linux AMD sürücüsünün sayfalayıcısına bağlı.
- Clancy PSO sonrası RAM boşaltma: 0.7.6'da var ve açık (`pipeline.rs` `shed_dxil`, `LARP_SHED_DXIL`), loglarda 0-3 MB boşaltıyor. Clancy'nin eki LarpCity koduna dayanıyor.
- Clancy oyun içinde yükseltici değiştirme: 0.7.6'da var (`settings.rs` `upscaler`, `upscaler_mode`: `When::Reset`, `dlss.rs`).
- Clancy küçük kart blokları ve takma ad havuzu: küçük bloklar 1.0'dan önce bu tabanda denendi ve geri alındı; takma ad kuralı Clancy'nin kendi bütçe sistemine bağlı.
- VODKA 0.8.1 ve 0.9 RC: kare akışı (#2566), hızlı sürüşte doku okuma (#2796), LMB'nin "en dolu bloğa yerleştirme" yaklaşımı 0.7.6'da olmayan ya da çok değişmiş koda dayanıyor (`texevents.rs` arada 1.865 satır değişti, `directslab.rs` 0.7.6'da yok).
- AMER hazır pipeline listesi ve 5.2.8'in küçük motor değişiklikleri: LarpCity alt sistemlerine yazılmış, ölçüm yok.
- Darner, LarpCity, Victory Bogdy, jaxe kaynaklı hiçbir kod alınmadı.

## Dal A: 25 Aralık port taraması (2.0 üstünde)

Dokuz portun kaynağı (`_research/`) Karşılaştırma raporu `_research/PORT-RESEARCH-REPORT.md`'de. **Hiçbiri oyunda ölçülmedi.**

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| RAM azken elastik akış bütçesi büyümez, küçülme sürer (`pager.rs` `elastic_tick`) | açık | `LARP_HOST_RAM_FLOOR_MB` eşikleri aynen | VODKA 0.9.1 `cd44b4d4`, Tequila'da da; tek satır |
| 16-bit derinlik 24-bit stand-ininde barındırılırken başlığın derinlik kaydırma adımı 256 ile ölçeklenir (`pipeline/host.rs` `host_rasterizer`) | açık | `LARP_D16_BIAS=0` kapatır | larp-more-better `LARP_D16_BIAS`, GPL-3.0 |
| Seri S'in elle keskinliği (`manual_mip_bias`, −1.5) yükselticimiz cevap verirken 0'da tutulur; oyuncunun değeri her zaman geçer (`larp-hle/src/settings.rs` `applying`) | açık | `LARP_TITLE_MIP_BIAS=1` başlığınkini tutar | Tequila e314476, GPL-3.0 |
| Hava/mevsim düzeltmeleri kendiliğinden kurulur | açık | `LARP_WEATHER_FIX=0` kapatır; launcher'ın kendi düğmesi açıkça 0 gönderir | Tequila 0.5.0 varsayılanı; sov87'nin düzeltmesi zaten 1.0'dan beri içeride |
| Launcher, shader hazırlığının "hazır" işaretini motor exe'sinin SHA-256'sına bağlar; launcher sürümü exe okunamadığında yedek (`launcher/src/preparation.ts`, `main.rs` `engine_fingerprint`) | — | — | Victory Bogdy `engineprep` fikri, kod baştan |
| Launcher, oyunda geçilen toplam süreyi tutar: dakika dakika yazılır, çökme en fazla bir dakika kaybettirir, iki dakikadan uzun aralık (uyku) iki dakika sayılır; Oyun sayfası oynarken "şu ana dek oyunda" yazar (`launcher/src/playtime.ts`) | — | — | Americas Launcher `PlayTime` fikri, kod baştan |

İncelenip zaten bu tabanda olanlar (ekleme gerekmedi): takma ad havuzu rezidans önceliği (`poolheap.rs` `alias_pool_high`, larpcity #3789/#4650), RT `PREFER_FAST_TRACE` (`rt.rs` `LARP_RT_FAST_TRACE`, TLAS-only varsayılan), DLSS preset K varsayılanı (`dlss.rs` `preset`), Oyna düğmesinin oyunda "durdur"a dönmesi ve ikinci başlatışın kilidi (`actionbar.ts`/`render.ts` `isBusyProcess`).

## Dal D: ölçüm araçları (2.0 ve Dal A üstünde)

Kaynak: clancy-larp 2.1.0 (`hitch.rs` `DriverCall`, `stall.rs` örnekleyici, GPL-3.0-or-later). Kart zaman dilimleri (`LARP_CARD_TIMES`), çökme anı yığın dökümü (`larp_loader::dump_stacks`), `LARP_STACKS` zamanlı döküm ve F9'un ayrıntı kâğıdı bu tabanda zaten vardı. **Hiçbiri oyunda ölçülmedi.**

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| Hitch satırı, çerçevedeki yavaş sürücü çağrılarını da yazar: zamanlanan çağrılar (gönderim, bellek önceliği, yerleşmiş doku) arasından 1 ms'yi aşanlar, en uzundan kısaya en çok beşi (`larp-gpu/src/drivercall.rs`; zamanlama yalnız `LARP_HITCH_MS` açıkken) | `LARP_HITCH_MS` kapalı gelir | hitch eşiği 0'a çekilince hiçbir çağrı zamanlanmaz | Clancy `DriverCall`, GPL-3.0; sarma noktaları Beddie'nin kendi gönderim/öncelik/doku yollarına yazıldı |
| `LARP_HITCH_STACKS=<ms>`: bir kare bu kadar sürdüğünde her iş parçacığının yığını alınır, aynı karede 50 ms'de bir (karede en çok 20, koşuda 400 örnek), karenin sonunda ya da son örnekten sonra günlüğe yazılır; bir örnekten öbürüne yerinde duran iş parçacığı yalnız numarasıyla anılır (`stall.rs` `start_hitch_stacks`, `larp_loader::stacks.rs` `sample_stacks`) | kapalı | `LARP_HITCH_STACKS=90` gibi | Clancy `CLANCY_HITCH_STACKS`, GPL-3.0; yığın yürüyüşü bu tabanın `crash.rs` `walk_frames`'iyledir (kopyasız, kernel korumalı okuma) |
| "Times between presents" satırına 1% ve 99.9% eklendi (`host.rs` `intervals_line`); launcher'ın satır okuyan regex'leri değişmedi | her zaman | — | Bogdy'nin `frame-stats` 1%/0.1% kuralı |

Ölçülmeyen (bilinçli): tek koşuda A/B (`LARP_AB`) — Beddie'nin anahtarları ilk kullanımda `OnceLock`'a yazılır, koşu içinde çevirmek dürüst sonuç vermez; iki koşullu karşılaştırma launcher'ın iki ayrı açılışıyla yapılmalı. Takılma "olayı" kümeleme (PengVIn `incidents.rs`) ayrı bir iş: günlük son işlemesi olarak düşünülecek.

## Dal B: VRAM paketi, birinci bölüm (2.0, Dal A ve Dal D üstünde)

Kaynaklar: VODKA 0.9.1, Tequila 2fa71e6, LarpCity. **Hiçbiri oyunda ölçülmedi.**

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| RAM azken yükleme heap'leri kırpma iş parçacığında yok edilmez: bırakma iş parçacığı onları teker teker alır, yeri olmayan kalır (`heaps.rs` `SHARED_SHORT`, `defers`, `defer_heap`; `reserve_release` artık yalnız paylaşılan video belleği kıtken reddeder) | açık | `LARP_UPLOAD_ARENA_SHARED` aynen | VODKA 0.9.1 f1a64c91 + 5c40aa0c, Tequila 2fa71e6, GPL-3.0 |
| Duran kare oluşturmanın komut listeleri kilitten sonra bırakılır (`dlssfg.rs` `drop_finished` listeleri döndürür, `switch` `(u32, Vec<OwnList>)`) | her zaman | — | VODKA 0.9.1 f68af5a0 + cb6da9f, Tequila 2fa71e6, GPL-3.0 |
| Kart kopyalarının ölü kayıtları, serbest pencere yokken de budanır (`shadow.rs` `let_go_idle_with`) | her zaman | — | VODKA 0.9.1 4f04a5e (#5432), Tequila 2fa71e6, GPL-3.0 |
| Kart bellek rezervasyonu reddedilince bir daha sorulmaz; beş reddedilmeden sonra vazgeçilir, başarıda sayaç sıfırlanır (`cardmem/share.rs`) | açık | `LARP_CARD_RESERVE` aynen | LarpCity `LARP_VRAM_RESERVE`'in beş-red kuralı |

İncelenip zaten bu tabanda olanlar: elastik akış bütçesi (`pager.rs` `elastic_*`, LarpCity `LARP_STREAM_ELASTIC` ile aynı düzen; Dal A'daki RAM kilidiyle birleşti), bütçe sorgusu önbelleği (`cardmem.rs` `look()` 50 ms'lik `HELD`, PengVIn'in TTL'iyle aynı iş), VRAM rezervasyonu (`cardmem/share.rs`, LarpCity durum makinesinin sadeleştirilmişi), paylaşılan bellek bütçe koruması (`upload_spares`, Tequila'nın ayırdığı `SHARED_SHORT` hâli).

Dal B'nin kalanı (ayrı iş): LMB'nin yaş-kademeli proaktif kırpıcısı (`cardmem/trim.rs`, WDDM spill guard ile; Beddie kırpma koduna bağlanmalı), Clancy'nin yükleme yeniden denemesi (`uploadretry.rs`, 323 satır), LarpCity #786'nın soğuk doku heap'lerine WDDM LOW önceliği (Beddie'nin `larp_d3d12ma` shim'ine heap listesi + son kullanım API'si eklemek gerekir), VODKA #5186/#5237 (sığ klon 0.9.0'ın öncesiyle gelmedi; tam klon istenir), Tequila 2fa71e6'nın shadow/texevents kısımları (0.9 ağacına yazılı, Beddie'nin `texevents.rs`'i arada 1.865 satır sapmış).

## Dal C: çökme ve dayanıklılık (2.0, Dal A-D üstünde)

Kaynaklar: Tequila 0.6.0, larp-more-better, Bogdy, Americas Launcher. **Hiçbiri oyunda ölçülmedi.**

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| Başlığın script yorumlayıcısı olmayan bir nesnenin alanını okuyunca 0 okur, yazınca yok sayar ve script sürer; üç bilinen çökme yeri (alan erişimi, `read 0x2c/0x30`, modelsiz arama "no match" ile çıkar). Yalnız build 1.0.2.1'in yorumlayıcısında, bayt denetimiyle (`larp-loader/src/script_guard.rs`) | açık | `LARP_SCRIPT_GUARD=0` | Tequila 0.6.0 `script_guard.rs`, GPL-3.0 |
| Shader hazırlığında 300 s hiç shader bitmezce hazırlık, bitenleri tutup oyunu bırakır; oyun gerisini oynarken yapar (`apps/larp/src/translate/prepare.rs` `StallClock`, `leave_stalled`) | 300 s | `LARP_PREPARE_STALL_S` (0 bekler) | Tequila 87c5686, GPL-3.0 |
| `LARP_LEAVE_OUT=<hash>[,...]` ile adı geçen shader'ların pipeline'ları yapılmaz, çizimleri onsuz geçer; launcher'ın çökme kartından isimlendirilir (`pipeline/make.rs`) | boş | `LARP_LEAVE_OUT` | larp-more-better, GPL-3.0 |
| Launcher'ın çökme teşhisine iki imza: görüntü/heap sayfalandırma sınırı (`os error 1455`) ve eksik DLL (0xC0000135, VC++ çalışma zamanı) (`process/crash.rs`) | — | — | Americas Launcher `RunProblems` imzaları |
| Güvenli başlatma: çökmeden sonra sonraki başlatış kare oluşturma ve ışın izleme kapalı, akış dokuları bir bant aşağıyla oynar; çökmeyen oturum kendiliğinden kapatır, Oyun sayfasındaki kartla geri alınır (`config.rs` `safe_start`, `environment.rs`, `pages/play.ts`) | kapalı | Oyun sayfası kartı | Bogdy `safemode` fikri, kod baştan |

İncelenip zaten bu tabanda olanlar: NVIDIA sürücü shader heap biti (`larp-gpu/src/nvprofile.rs` her başlangıçta yazar, launcher'da "Apply NVIDIA profile" düzeltmesi var — Darner'ın 2048 MiB teklifinin kendi çözümümüz), `clzero` istisna-karşılığı döngü tanımayla (`console_insn.rs`; LarpCity'nin statik ön yaması iyileştirme olur), çökme teşhis tablosu (0x887A0005-7, 0xC000001D, sayfa dosyası, Agility, izleme köpeği... `process/crash.rs` `RULES`), SDK indirmede SHA-256 + DLSS hazır değilken FSR'ye düşüş (`runtimes.rs`, `dlss.rs` `asked_upscaler`), kayıt+yedek altyapısı.

Dal C'nin kalanı (ayrı iş): menüde/siyah ekranda kartı uyandıran `cardawake` (Tequila `cardawake.rs`, 344 satır; Reflex boost + karanlık ekranda kendi compute işi, `reflex.rs`'e dokunur).

## Dal B'nin devamı: kart belleği basınç durumu (2.0 ve dallar üstünde)

Kaynak: PengVIn 0.3.2 `pager_vram.rs` (`Pressure`, `Growth`; GPL-3.0-or-later), bu tabanın cardmem figures'lerine baştan yazıldı. **Oyunda ölçülmedi.**

| Ne | Varsayılan | Anahtar | Nereden |
|---|---|---|---|
| Tüm katman için tek kart belleği basınç durumu: **Open** (hedefin altında, büyüme istenildiği gibi), **OnDemand** (hedefe yakın ya da sert durumdan çıkmış: büyüme birer adım, en çok 256 MB), **Tight** (hedefin üstünde ya da PC'nin RAM'i kıt: büyüme yok), **Drain** (sistemin bütçesi aşılmış ya da hedefin üstünde RAM kıt: hiçbir şey büyümez, kart kopyaları PC'ye gider, bırakmalar hızlanır) (`larp-gpu/src/pressure.rs`) | açık | `LARP_PRESSURE=0` her tüketici kendi hükmünde kalır | PengVIn'in `Pressure`/`Growth`'unun fikri; eşikler bu tabanın target/budget mantığına göre |
| Durumun sürdüğü kapılar: `may_grow` (doku heap büyümesi) önce basınç kapısından geçer; `may_place` Drain'de kart kopyasını reddeder; elastik akış bütçesi Tight/Drain'de büyümez; kart tampon heap'leri önden yapılmaz (`card_ahead`) | — | — | — |
| Toparlanma: sert durumdan çıkışta 3 saniye birer adım, Drain çıkışında ilk 1 saniye hiç yok (PengVIn'in `Growth::paused` penceresi; dalgalanmayı keser) | — | — | — |

Okunacak yer: günlükte durum değişince bir satır — `card memory: pressure Tight (was Open, card_mb …, target_mb …, budget_mb …, low_ram …)`.

## Hazırlığa gerçek-kullanım sırası (2.0 ve dallar üstünde)

Beddie'nin hazırlığı önceki oturumların çizdiği pipeline listesini zaten okur (Balanced kipindeki `drawn_shaders_to_prepare`); yenilik **sıra**da: o shader'lar hazırlık kuyruğunun öncelik şeridine girer, keşif sırasından önce derlenir. Kısa ya da yarıda kesilen hazırlıkta oyunun kendi çizecekleri hazır olur. Kuyruğun `priority` şeridi ve `push_front`'i (`apps/larp/src/translate/prepare.rs`). Fikir PengVIn'in ilk-kullanım sayımından (`d3d12x/first_use.rs`); sayım sürümle gömme ayrı bir iş. **Oyunda ölçülmedi.**

## 1.0

- Launcher: logo, simge, renkler, görünüm görselleri, Exo 2 yazı tipi (OFL, `launcher/src/fonts/Exo2-OFL.txt`).
- Bilgisayara göre üç görünüm: `launcher/src/pc-looks.ts` (kurallar, kart sınıfları clancy-larp 1.9.2'den uyarlandı) ve `graphics-presets.ts`. Yeni kurulumda önerilen görünüm kendiliğinden seçilir (`chooseFirstLook`). Ayarlardaki RTX/FSR hazır ayar düğmesi kaldırıldı.
- Dördüncü görünüm **Konsol** (`console-look.ts`, `pc-looks.ts` `planConsole`): PS5 Pro'ya yakın 46 ayar, @h4nkick'in VODKA 0.7.6 için yayımladığı listeden (çoğu larp-more-better'ın PS5 Pro hazır ayarıyla aynı). Herkeste görünür. 16 GB'tan az VRAM'de kartın üstünde "Bu PC için önerilmez" yazar (`consoleTooHeavy`). RTX olmayan kartta DLSS yerine FSR kullanır. Oyunun okumadığı üç ayar alınmadı. Başka görünüme geçince bu 46 ayar eski değerine döner, oyuncunun sonradan değiştirdikleri kalır.
- Görünüm kartlarında FPS yerine ayarlar yazar: yükseltici, doku ayrıntısı, kalabalık ve trafik, görüş mesafesi.
- Launcher: Kayıtlar ve Modlar üst menüde. Ana sayfadaki logo diğer sayfalarla aynı boyutta.
- Shader hazırlığı: altta dolan tek çubuk (`actionbar.ts`, `play.ts` `updateShaderDrawer`), yüzde, kalan dakika ve "Bitince oyunu başlat". Sayaçlar yalnızca sonuç satırının ipucunda. Biten hazırlık launcher kapanınca da hatırlanır (`preparation.ts`, sürüm değişince yeniden ister). Bellek azalınca çıkıp kaybolan uyarı kaldırıldı, kalan süre bunu zaten gösteriyor.
- Kayıt aktarma: bütün bilgisayarda diğer portların kayıtları aranır (`pcsetup/sources/search.rs`, AppData, kullanıcı klasörleri, sabit diskler, 5 saniye sınırı, diğer launcher'ların `launcher-config.json` dosyasındaki yol). VODKA yalnızca LarpCity klasörlerine bakıyordu. Elle seçimde kayıtların üstündeki ya da içindeki herhangi bir klasör, tek başına `SARC…` klasörleri ve ZIP kabul edilir. Boş çıkarsa nedeni söylenir, sayfada adım adım anlatım vardır.
- Kayıtlarla birlikte `storage` klasörü de gelir, ama yalnızca Beddie'de henüz kayıt yokken (Tequila, funk-larp ve AMER belgeleri: onsuz oyun profili boş sayabiliyor). Eskisi `storage-backup-…` olarak kalır.
- Her görünümde 2× kare oluşturma. Oyun sonrası öneri: `play-advice.ts` (günlüğü okur ve karar verir), `play-coach.ts` (gösterir, uygular, geri alır). Motorun `Meter::frame` ve `card memory summary` satırlarına dayanır, bu satırlar değişirse testler uyarır.
- Motor: bellekte tutulan çizilmiş pipeline sayısına sınır (`crates/larp-gpu/src/pipeline/created.rs`, `LARP_DRAWN_CAP`, clancy-larp 1.9.2'den uyarlandı). Liste artık son kullanıma göre sıralı: her oturum çizdiği pipeline'ları bir kez yeniden yazar, `tidy_drawn` tekrarları temizler.
- Motor: kart belleğinde kalma önceliği (`crates/larp-gpu/src/residency.rs`, `hostmem.rs` içindeki `priority_of`, `LARP_RESIDENCY_PRIORITY=0` kapatır, larp-more-better v0.5.1'den uyarlandı).
- Motor: geç kalan kareden sonra tam kare aralığı (`frame.rs`, `LARP_EVEN_PACING=0` kapatır, vodka-rdna 1.4.0 üzerinden Zelbrad'ın VIda-LARP'ı).
- Motor: silah çekince gelen görünüm yığınını yardımcı iş parçacıkları hazırlar (`heappass.rs`, `LARP_HEAP_PASS_HELPERS=0`, vodka-rdna 1.4.1-pre.4).
- Motor: 4 hızlı + en az 4 verimli çekirdekli işlemcilerde (i5-13420H, i5-12450H, i7-1360P sınıfı) çizim listelerini 2 yerine 4 iş parçacığı çevirir (`list/thin.rs` `threads_for`, `LARP_THIN_THREADS` ile değişir). VODKA 0.7.5'e kadar 6'ydı, 0.7.6 dört çekirdekli her işlemcide 2'ye indirdi. i5-13420H + RTX 4050 günlüğünde yavaş karelerin 70 ms'sinin yaklaşık 48'i bu çeviriyi beklemekle geçiyordu. 4'ün kazancı oyunda henüz ölçülmedi.
- Motor: günlüğe 10 saniyede bir `processor load` satırı (`load.rs`): oyunun ve diğer programların işlemci payı, en çok çalışan iş parçacıkları, liste bekleme süresi ve bellek yetmeyince diskten geri okunan sayfalar. Diğer programların adı yazılmaz.
- Motor: kareyi kaydeden iş parçacıkları, iş havuzlarının önceliğine çıkar (`LARP_RECORD_PRIORITY=0` kapatır). Kod VODKA'da kapalı duruyordu, larp-dilih ölçümlerine dayanarak açıldı.
- Motor: NVIDIA shader önbelleği oyun içinde yalnızca RAM 2 GB'ın altına inince kırpılır (`drivercache.rs`, `LARP_DRIVER_CACHE_QUIET=0` VODKA gibi davranır). VODKA 0.7.2 bunu oyun içinde her yeni derlemeden sonra yapıyor.
- Motor: 6 GB kartlarda 16 MB doku bloğu denemesi geri alındı, VODKA'nın 32 MB'ı kaldı. LNX-victory küçük blokları ölçtü ve daha kötü buldu (%1 low 23'ten 13'e, en uzun kare 54'ten 143 ms'ye).
- Motor: kart FPS sınırına yetişemeyince çabuk biten kareleri son 31 karenin ortancasının %97'sine kadar bekletir, yetişince bırakır (`frame.rs` `Smooth`, `LARP_SMOOTH_PACING=0`, larp-more-better 0.5.3 fikri, kendiliğinden açılması bizden). İlk hâli bekletmeyi kendi kendine büyütüp FPS'i 20'ye kilitleyebilirdi (larp-dilih bunu yaşadı), yeniden yazıldı. Benzetimde 4 ms'yi aşan sıçramalar %46'dan %30'a iniyor, ortalama FPS yaklaşık %2 düşüyor.
- Motor: VRAM payı Windows'ta ayırtılır (`cardmem/share.rs`, `LARP_CARD_RESERVE=0`, funk-larp üzerinden LarpCity Neo). Orada ayırtmadan bütçe her oturumda 350-800 MB düşüyordu.
- Motor: tampon kopyaları çizimden önce hazırlanır (`bufahead.rs`, `LARP_BUFFER_AHEAD=0`, larp-dilih). Orada 50 ms'yi aşan kareler dakikada 13,8'den 6,0'a indi. Bizde yalnızca kayıtlı ve kopyası olmayan tamponlar için çalışır, kart hedefe yaklaşınca ya da RAM azalınca durur, 10 GB altında bekleyen kopyalar 32 MB'ı geçmez.
- Motor: kartın 64/128 MB'lık tampon blokları yer varken arka planda hazırlanır (`heaps.rs`, `LARP_CARD_HEAP_AHEAD=0`, larp-dilih). Orada uzun kareler dakikada 2,3'ten 1,1'e indi. VRAM dolmaya yakınken çalışmaz.
- Motor: VRAM sınırı daha sıkı tutulur (VODKA PR #3040, pitxyqq, konu #3157). 8 GB ve altı kartta daha geniş pay, kare oluşturma için her zaman ayrılan yer, boş duran blokların ve uzun süredir kullanılmayan gölge kopyalarının bırakılması. Yalnızca bütçe aşıldı diye en yakındaki dokular (yüz, kıyafet, yazı) artık inceltilmez, ancak bellek gerçekten verilemezse inceltilir (`LARP_NEAR_THIN_OVER_BUDGET=1` eskisi gibi davranır). Atılan ince seviyelerden 32 MB'ı bütçe aşılmışken de elde tutulur (`LARP_KEPT_FLOOR_MB`). Alınmayanlar: 16 MB'lık doku blokları (yukarıdaki ölçüm) ve `subrender.rs` değişiklikleri.
- Motor: 6 GB kartta bu pay bütçenin 1/12'si değil 1/24'ü (en az 192 MB) ve kare oluşturma yerinin yarısı (`cardmem.rs`, `SIX_UNDER`, `MARGIN_SIX`). VODKA 1/16'lık payın 6 GB kartta dokuları inceltiğini yazmıştı. Değerler hesapla seçildi, oyunda ölçülmedi.
- Motor: kart hedefi aşınca ışın izlemenin boş duran blokları 2 saniye yerine 0,5 saniyede geri verilir (`sparse.rs`, `LARP_SPARSE_HURRY=0`). Aşım sürerken günlüğe dakikada bir `ray tracing memory` satırı yazılır (`rt.rs`). #3157'deki ışın izleme belleğinin ikiye katlanmasının kesin nedeni bulunamadı, bu satır onu bulmak için.
- Motor: oyunun istediği gölgeleme hızları sayılır (`gamerate.rs`). Oyunun konsolda kullandığı çağrı (0x3e0/0x3f0) VODKA'da hiçbir şey yapmıyor, yani konsolun 2×2 pikselde bir gölgelediği yer varsa PC'de tam hızda çiziliyor. Günlüğe dakikada bir `shading rates the game asked for` satırı yazılır. `LARP_GAME_VRS=1` istenen hızı karta iletir (varsayılan kapalı, oyunda denenmedi).
- Motor: ışın izleme sayaçları kartın belleğinde, tanılama derlemesi dışında (`rt.rs`, larp-x3d). Kazancı küçük.
- Yeni ayar `match_refresh` (`refresh.rs`, `LARP_MATCH_REFRESH=1`, AMER fikri), kendiliğinden kapalı. G-SYNC/FreeSync olmayan ekranı oyun boyunca FPS'in tam böldüğü yenilemeye alır (60 FPS için 144 yerine 120 ya da 60 Hz). Geçici bir değişikliktir, Windows oyun kapanınca geri alır.
- Motor: 4K arayüz hedefleri 10 GB altı kartta ve 1080p'ye kadar çıkışta yarım boy (`uihalf.rs`, `LARP_UI_HALF=0`, AMER). Kazanç hesapla yaklaşık 100 MB. Çıkış boyutu başlatıcıdan verilmişse çalışır.
- Motor: yayın okumaları düşük disk önceliğinde (`dstorage.rs`, `LARP_DSTORAGE_LOW_IO_PRIO=0`, larp-more-better 0.5.3).
- Motor: ışık işinin dörde bölünmesi kapalı (`subrender.rs`, `LARP_LIGHTING_SPLIT_4WAY=1` açar). larp-more-better 0.5.3 gölgeler kaybolduğu için kapattı, orada kazancı karede 0,86 ms idi. Bizde hata görülüp görülmediği bilinmiyor.
- Motor: FSR kare oluşturma için ayrı sunum kuyruğu (`ownqueue.rs`, `LARP_PRESENT_QUEUE`, AMER). Kapalı gelir: `LARP_PRESENT_QUEUE=fsr` ile açılır. 2.4.0'a kadar FSR kare oluşturmada kendiliğinden açılıyordu, ama 0.9.2 birleştirmesinde `dlssfg.rs`'teki bağlantısı kaybolduğu için oyun `DXGI_ERROR_ACCESS_DENIED` ile çöküyordu. Bağlantı geri geldi, kartta denenmedi.
- Yeni ayar `ray_detail = light` (`light_rays.rs`, `LARP_RAY_DETAIL`, AMER Tier A'nın ışın izleme bölümü). 8 GB ve altı ya da zayıf kartlarda Akıcı görünümde açık.
- Öneri sistemi artık hafifletmeleri kendisi uygular ve geri alma sunar (`goesInByItself`). FPS sınırı, üst görünüm ve oyuncunun kendi ayarları yine sorulur.
- Motor: sürücünün arka plan shader derlemesini kapatma isteği (`host.rs`, `stop_background_compiles`, `LARP_D3D_BG_WORK=1` geri açar). Windows bunu yalnızca geliştirici modunda kabul eder.
- Launcher düzeni: eğik görünüm kartları, üst sekmeler ve alt ayar satırı (`launcher/src/beddie.css`, `shell.ts`, `pages/play.ts`).
- Günlükler sayfası menüden kaldırıldı. Günlük klasörü "⋯" menüsünden açılır.
- Uzman ayarları gizli (`launcher/src/pages/settings/sections.ts` içindeki `everydayKeys`).
- Oyun içi paneller baştan tasarlandı (`overlay/sheet.rs`, yazı tipi Exo 2, kenar yumuşatmalı, `fontdue`). Renkler `overlay.rs` içindeki "ember" sabitlerinden gelir.
  - F9 kartı (`overlay/perf.rs` `card`): gerçek FPS, ekrandaki FPS ve "(DLSS 2×)", kare süresi çizgisi, %1 low, ekran kartı, işlemci, VRAM ve RAM çubukları. İlk basışta küçük, ikincide tam. Bellek havuzlarının dökümü `LARP_PERF_DETAIL=1` ile döner.
  - F10 menüsü (`settings/menu/card.rs`): solda ayarlar, sağda açıklama ve seçenekler. Tuşların yaptığı iş değişmedi.
  - Üstteki shader yükleme çubuğu (`pipeline/make.rs` `progress_panel`), VRAM ve bellek uyarıları, "FPS'i sınırlayan" çubuğu (`overlay/advisor.rs`) aynı tasarımda.
  - Türkçe: `overlay/words.rs` ve `overlay/tr.txt` (422 satırın üstünde). Launcher dili Türkçeyse `LARP_OVERLAY_LANG=tr` gönderir. Diğer dillerde İngilizce kalır. Menüye yeni bir yazı eklenip çevrilmezse test uyarır.
- Launcher: "Alternatif shader dosyaları, düzeltme gerekiyor" uyarısı Beddie derlemelerinde hep yanlış çıkıyordu. Launcher paketi VODKA'nın kendi parmak iziyle karşılaştırıyordu. Artık her derleme kendi paketinin parmak izini taşır (`launcher/src-tauri/build.rs`, `BEDDIE_SHADER_PACK`).
- Launcher: yeni bir klasöre çıkarılan sürüm artık kendi `vodka.exe` dosyasını çalıştırır (`config.rs` `adopt_core`). Eskiden kayıtlı yol önceki klasörü gösterdiği için yeni launcher eski motoru açıyordu. İlk açılışta eski klasördeki bileşenler (DLSS, Streamline, FSR...) ve `mods` klasörü de kopyalanır. `vodka.exe` yanına konan yamalar kopyalanmaz.
- Launcher: Oyna'ya basınca eksik bileşenler (D3D12, DLSS, kare oluşturma) önce kendiliğinden indirilir (`shell.ts` `fetchMissingComponents`). D3D12 eksikken oyun açılır açılmaz kapanıyordu.
- Launcher dosyasının adı `beddie-launcher.exe`. Motorun adı `vodka.exe` olarak kaldı: NVIDIA sürücü profili ve komut dosyaları o adı kullanır.
- Güncelleyici arayüzde kapalı (`launcher/src/brand.ts`). Uygulama kimliği `app.beddie.launcher`.

## VODKA 0.7.6 ile birleştirirken

- Beddie'nin 0.7.5 üzerindeki bütün değişiklikleri kaldı.
- `drivercache.rs`: VODKA'nın açılıştaki önbellek hazırlığı alındı. Oyun sırasındaki temizlik yine yalnızca boş RAM 2 GB'ın altına inince yapılır, açılış hazırlığı tamamlanmadıysa ise hemen yapılır.
- `dstorage.rs`: düşük disk önceliği artık ilk okuyucuya uygulanmaz. VODKA 0.7.6 geciken dokuları onunla öne alabiliyor.
- Uyarılar: VODKA'nın oyun içi Perf Alerts uyarısı kapalı gelir (`perf_alerts`, F10'dan açılır). "VRAM'e sığdır" önerisi gösterilmez, Ayarlardaki VRAM tahmini kaldırıldı: sabit sayılardan toplanıyor, doku ayrıntısını ve kalabalığı bilmiyordu, 6 GB kartı hep kırmızı gösteriyordu. Yerinde son oyunda ölçülen en yüksek kullanım var (`vram-measured.ts`, Gelişmiş ayarlar). Öneriyi tek yer verir: `play-coach.ts`.
- `play-coach.ts`: yükseltme modu Otomatik ise Series S'te Quality, Series X'te Performance sayılır (0.7.6'nın yeni varsayılanı).
- Işığı dörde bölme hâlâ kapalı. 0.7.6 çizgilenmeyi düzelttiğini söylüyor, oyunda doğrulanınca açılabilir.

## Sürüm çıkarma

`main` dalında "Build Beddie" bitince GitHub'da Releases → Draft a new release: yeni etiket (`v1.0.1`), hedef `main`, Publish. `release.yml` aynı kaynaktan derlenmiş paketi ve `.github/release-notes.md` notlarını bir dakikada ekler.

## İlk sürümden önce

- [ ] Oyunda dene. GitHub derlemesi geçiyor ve launcher açılıyor, motor oyunda henüz denenmedi.
- [ ] Depo adresi belli olunca değiştir: `launcher/src-tauri/src/updater.rs` (`REPO`, `Source`), `main.rs` (`releases`, `fluxer`, `kofi` bağlantıları), `diagnostics.rs` (hata bildirme adresi). Şu an hepsi VODKA'ya gider.
- [ ] Yukarıdaki her motor değişikliğini kendi anahtarıyla tek tek aç kapa, `hitch:` satırlarını say.
- [ ] `ownqueue.rs` gerçek bir AMD kartta denenmedi: siyah ekran, pencere boyutu değişimi, F10'dan FSR açma kapama.
- [ ] `bufahead.rs`: yanlış ya da titreyen model var mı bak, `LARP_BUFFER_AHEAD=0` ile karşılaştır.
- [ ] `share.rs`: günlükte `card memory: reserved` satırını ve bütçenin düşüp düşmediğini kontrol et.
- [ ] `refresh.rs`: Alt+Tab, HDR ve ikinci ekranla dene, oyun çökünce yenilemenin geri döndüğünü gör.
- [ ] `LARP_LIGHTING_SPLIT_4WAY=1` ile gölge kaybı ya da çizgilenme var mı bak, yoksa aç.
- [ ] Karşılaştırmayı VODKA 0.7.6 ile yap, 0.7.5 ile değil.
- [ ] 6 GB kartta PR #3040 kısmını ölç: `LARP_NEAR_THIN_OVER_BUDGET=1` ile karşılaştır, `card memory summary` satırında bütçenin altında mı, yakındaki dokular net mi. Payı (`MARGIN_SIX`) buna göre ayarla.
- [ ] Günlükte `ray tracing memory` satırına bak: `own_mb` mi `prebuilt_mb` mi büyüyor. #3157'nin asıl çözümü buna bağlı.
- [ ] Günlükte `shading rates the game asked for` satırına bak. `tall`, `wide` ya da `quarter` sıfırdan büyükse `LARP_GAME_VRS=1` ile FPS ve görüntüyü karşılaştır. Hepsi `full` ise bu iş bırakılır.
- [ ] Konsol görünümünü 12 ve 16 GB kartta dene: VRAM, gerçek FPS, 46 ayar arasında görüntüyü bozan var mı.
- [ ] Yeni F9, F10 ve yükleme çubuğunu oyunda gör: boyut, HDR'de parlaklık, F10 açıkken FPS düşüyor mu.
- [ ] `uihalf.rs`: menü, harita, telefon ve HUD'da kayma ya da kesilme var mı bak.
- [ ] Bellek önceliğini `LARP_RESIDENCY_PRIORITY=0` ile karşılaştır, özellikle VRAM dolu 6 GB kartta.
- [ ] 0.7.4'ün iş zamanlamasını ölç. (larp-more-better aynı zamanlamanın bir benzerini kullanıp takılmıyor, yani tek suçlu olmayabilir.) @h4nkick'in RTX 4070 testinde Series S trafikte 1% low 0.7.3'te 26-41, 0.7.5'te 15-36. 0.7.5 motorda neredeyse hiçbir şey değiştirmedi, yani fark 0.7.4'ten gelmeli. Karşılaştır: `LARP_SUBRENDER_LPT=0`, `LARP_LIGHTING_SPLIT=0`, `LARP_LIGHTING_BOOST=0`, `LARP_P11_SPLIT=0`, `LARP_RT_PHASE_BOOST=0`.
- [ ] Öneri eşiklerini (%30 VRAM aşımı, %75 ekran kartı süresi, 2000 çizim) gerçek günlüklerle ayarla.
- [ ] 6 ve 8 GB kartta üç görünümün her birinde VRAM, gerçek FPS ve %1 low ölç.
- [ ] Güncelleyiciyi ancak kendi sürüm akışın hazır olunca aç: `BRAND.updates`.
