# Beddie değişiklikleri

Taban: VODKA 0.7.6 (`0f331e0`). Değişiklik tarihi: 16 Aralık 2026.

- Launcher: logo, simge, renkler, görünüm görselleri, Exo 2 yazı tipi (OFL, `launcher/src/fonts/Exo2-OFL.txt`).
- Bilgisayara göre üç görünüm: `launcher/src/pc-looks.ts` (kurallar, kart sınıfları clancy-larp 1.9.2'den uyarlandı) ve `graphics-presets.ts`. Yeni kurulumda önerilen görünüm kendiliğinden seçilir (`chooseFirstLook`). Ayarlardaki RTX/FSR hazır ayar düğmesi kaldırıldı.
- Dördüncü görünüm **Konsol** (`console-look.ts`, `pc-looks.ts` `planConsole`): PS5 Pro'ya yakın 46 ayar, @h4nkick'in VODKA 0.7.6 için yayımladığı listeden (çoğu larp-more-better'ın PS5 Pro hazır ayarıyla aynı). Herkeste görünür. 16 GB'tan az VRAM'de kartın üstünde "Bu PC için önerilmez" yazar (`consoleTooHeavy`). RTX olmayan kartta DLSS yerine FSR kullanır. Oyunun okumadığı üç ayar alınmadı. Ağaç kabartması (`tree_tessellation_enabled`) kapalı, larp-more-better 0.6.1 gibi. Başka görünüme geçince bu 46 ayar eski değerine döner, oyuncunun sonradan değiştirdikleri kalır.
- Görünümler ölçümlere göre yeniden ayarlandı (`pc-looks.ts` `classOf`, `steps`, kaynaklar kodda). RTX'li 6 GB kartta Akıcı artık DLSS Performance yerine Balanced, Dengeli ve Net Quality: RTX 4050 günlüğünde Balanced + doku -1 ile 19, Performance + doku -2 ile 17 gerçek FPS (farklı güzergâh, aynı VRAM, kare işlemciyi bekliyor). RTX 4070 sınıfında Dengeli Series S ve 40 FPS sınırı, Net Series X ve 30 (@h4nkick: S 42-52, en ağır çatışmada 40, X 39-49 ve 30). Net görünümde hareket bulanıklığı ve alan derinliği kapalı. 12 iş parçacığına kadar kalabalık en çok %75. Konsol 9 GB altında doku -1 ve Ray Reconstruction kapalı. Yeni ayarlar oyunda ölçülmedi.
- Düzeltme: oyun sonrası öneri kartın yükünü yanlış okuyordu. Günlükteki "ms on the GPU" işlemcinin kartı beklediği süre ve hep 0'a yakın, o yüzden takılan her oyunda suç işlemciye atılıyordu. Motor artık kare satırının sonuna kartın doluluk yüzdesini yazar (`host.rs` `card_busy`), `play-advice.ts` bunu okur, yoksa öneri vermez. 1.0.0'da öğrenilen ayarlar sıfırlanır (`beddie.tuning2`).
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
- Motor: 4 çekirdek 8 iş parçacıklı eski işlemcilerde (i7-7700K sınıfı) bu sayı 2 yerine 3. 0.7.6 ile 7700K kullanan bir oyuncu karede 50-80 ms çeviri beklediğini, ekran kartının hiç beklemediğini yazdı. Ölçülmedi.
- Motor: 6 GB kartta su için ayrılan render hedefleri artık paylaşılır (`poolheap.rs` `fits`, `LARP_ALIAS_OWN=26` geri açar). VODKA 0.7.1 bunları ayırmaya başladı, yer olup olmadığına oyun açılırken bakıyordu ve kart o an boş olduğu için hep yer buluyordu. RTX 4050 günlüğünde havuz 504 MB, bunun 128 MB'ı bu kural için. VODKA 0.7.0'da havuz 394 MB'tı. Beklenen kazanç 110-128 MB, oyunda ölçülmedi. Riski: su kenarında renkli noktalar.
- Motor: geometri belleği 10 GB altı bütçede 4 MiB yerine 1 MiB'lık parçalarla eşlenir (`pieces.rs`, `LARP_GEOMETRY_CHUNK_MB=4` eskisi gibi yapar, nerr-kodachrome yaması, larp-dilih 1.4.1 üzerinden). Onların 10 GB kartında boşa tutulan bellek 537 MB'tan 369 MB'a inmiş. RTX 4050'de geometri yaklaşık 1 GB. Bedeli: grafik kuyruğunda daha çok eşleme. Bizde ölçülmedi.
- Motor: 7 GB altı kartta tampon blokları 64 yerine 32 MB (`heaps.rs` `SIX_CARD_HEAP`, `LARP_CARD_HEAP_MB=64` geri alır). RTX 4050 günlüğünde kart bütçeyi 350-790 MB aşarken bu blokların içinde 80-290 MB boş duruyordu. Bizde ölçülmedi.
- Araştırıldı, alınmadı: `LARP_DRAWN_CAP`'i 6000'in altına indirmek VRAM kazandırmıyor. Clancy pipeline başına 70 KB hesaplıyor, ama RTX 4050 günlüğünde 80 000 pipeline yüklüyken adsız bellek 767-868 MB, 11 500 yüklüyken 666-803 MB.
- Motor: hızlı çekirdekleri 14 iş parçacığından az olan Intel işlemcilerde (4P+4E, 6P+8E, 8P+12E) oyunun açtığı iş parçacıkları bütün çekirdekleri kullanır (`placement.rs` `too_few_fast`, `LARP_CORES=fast` eskisi gibi yapar). Ana iş parçacığı, katmanın kare iş parçacıkları ve oyunun ses iş parçacıkları hızlı çekirdeklerde kalır. i5-13420H günlüğünde hepsi 8 iş parçacığına bağlıydı (`bound="0-7"`), 4 verimli çekirdek yalnızca arka plana ayrılmıştı. Sınır larp-more-better 0.6.0'dan (orada böyle işlemcide hiçbir şey bağlanmaz) ve funk-larp'ın `hybrid` modundan. Bizde ölçülmedi.
- larp-more-better 0.6.0/0.6.1 incelendi. 7 GB altı kartta 32 MB tampon blokları onlarda da var. Alınmayanlar: 10 ms'lik mimalloc temizliği (bizde 200 ms), `LARP_XMEM_LAZY_COMMIT` (yalnızca ayrılmış bellek sayısını düşürür, RAM'i değil), WDDM taşma koruması (7-17 GB, bizde 2. düzey baskı var), dört dosyalık shader önbelleği (herkes shader'ları baştan hazırlamak zorunda kalır). "1,2 GB VRAM" kazancının ölçümü notlarda yok.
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
- Motor: FSR kare oluşturma için ayrı sunum kuyruğu (`ownqueue.rs`, `LARP_PRESENT_QUEUE`, AMER). FSR seçiliyse kendiliğinden açılır. İlk 600 sunum bitmeden oyun kapanırsa önbellekteki `present-queue.trial` kalır ve sonraki açılışlar eski yolu kullanır.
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
- [ ] Güncelleyici (`launcher/src-tauri/src/updater.rs` `REPO`, `Source`) ve `main.rs` içindeki `fluxer`, `kofi` hâlâ VODKA'ya gider. Sürümler ve hata bildirme bağlantısı değişti.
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
