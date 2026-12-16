# Beddie değişiklikleri

Taban: VODKA 0.7.6 (`0f331e0`). Değişiklik tarihi: 16 Aralık 2026.

- Launcher: logo, simge, renkler, görünüm görselleri, Exo 2 yazı tipi (OFL, `launcher/src/fonts/Exo2-OFL.txt`).
- Bilgisayara göre üç görünüm: `launcher/src/pc-looks.ts` (kurallar, kart sınıfları clancy-larp 1.9.2'den uyarlandı) ve `graphics-presets.ts`. Yeni kurulumda önerilen görünüm kendiliğinden seçilir (`chooseFirstLook`). Ayarlardaki RTX/FSR hazır ayar düğmesi kaldırıldı.
- Launcher: Kayıtlar ve Modlar üst menüde. Ana sayfadaki logo diğer sayfalarla aynı boyutta.
- Shader hazırlığı: altta dolan tek çubuk (`actionbar.ts`, `play.ts` `updateShaderDrawer`), yüzde, kalan dakika ve "Bitince oyunu başlat". Sayaçlar yalnızca sonuç satırının ipucunda. Biten hazırlık launcher kapanınca da hatırlanır (`preparation.ts`, sürüm değişince yeniden ister).
- Kayıt aktarma: bütün bilgisayarda diğer portların kayıtları aranır (`pcsetup/sources/search.rs`, AppData, kullanıcı klasörleri, sabit diskler, 5 saniye sınırı, diğer launcher'ların `launcher-config.json` dosyasındaki yol). VODKA yalnızca LarpCity klasörlerine bakıyordu. Elle seçimde kayıtların üstündeki ya da içindeki herhangi bir klasör, tek başına `SARC…` klasörleri ve ZIP kabul edilir. Boş çıkarsa nedeni söylenir, sayfada adım adım anlatım vardır.
- Kayıtlarla birlikte `storage` klasörü de gelir, ama yalnızca Beddie'de henüz kayıt yokken (Tequila, funk-larp ve AMER belgeleri: onsuz oyun profili boş sayabiliyor). Eskisi `storage-backup-…` olarak kalır.
- Her görünümde 2× kare oluşturma. Oyun sonrası öneri: `play-advice.ts` (günlüğü okur ve karar verir), `play-coach.ts` (gösterir, uygular, geri alır). Motorun `Meter::frame` ve `card memory summary` satırlarına dayanır, bu satırlar değişirse testler uyarır.
- Motor: bellekte tutulan çizilmiş pipeline sayısına sınır (`crates/larp-gpu/src/pipeline/created.rs`, `LARP_DRAWN_CAP`, clancy-larp 1.9.2'den uyarlandı). Liste artık son kullanıma göre sıralı: her oturum çizdiği pipeline'ları bir kez yeniden yazar, `tidy_drawn` tekrarları temizler.
- Motor: kart belleğinde kalma önceliği (`crates/larp-gpu/src/residency.rs`, `hostmem.rs` içindeki `priority_of`, `LARP_RESIDENCY_PRIORITY=0` kapatır, larp-more-better v0.5.1'den uyarlandı).
- Motor: geç kalan kareden sonra tam kare aralığı (`frame.rs`, `LARP_EVEN_PACING=0` kapatır, vodka-rdna 1.4.0 üzerinden Zelbrad'ın VIda-LARP'ı).
- Motor: silah çekince gelen görünüm yığınını yardımcı iş parçacıkları hazırlar (`heappass.rs`, `LARP_HEAP_PASS_HELPERS=0`, vodka-rdna 1.4.1-pre.4).
- Motor: kareyi kaydeden iş parçacıkları, iş havuzlarının önceliğine çıkar (`LARP_RECORD_PRIORITY=0` kapatır). Kod VODKA'da kapalı duruyordu, larp-dilih ölçümlerine dayanarak açıldı.
- Motor: NVIDIA shader önbelleği oyun içinde yalnızca RAM 2 GB'ın altına inince kırpılır (`drivercache.rs`, `LARP_DRIVER_CACHE_QUIET=0` VODKA gibi davranır). VODKA 0.7.2 bunu oyun içinde her yeni derlemeden sonra yapıyor.
- Motor: 6 GB kartlarda 16 MB doku bloğu denemesi geri alındı, VODKA'nın 32 MB'ı kaldı. LNX-victory küçük blokları ölçtü ve daha kötü buldu (%1 low 23'ten 13'e, en uzun kare 54'ten 143 ms'ye).
- Motor: kart FPS sınırına yetişemeyince çabuk biten kareleri son 31 karenin ortancasının %97'sine kadar bekletir, yetişince bırakır (`frame.rs` `Smooth`, `LARP_SMOOTH_PACING=0`, larp-more-better 0.5.3 fikri, kendiliğinden açılması bizden). İlk hâli bekletmeyi kendi kendine büyütüp FPS'i 20'ye kilitleyebilirdi (larp-dilih bunu yaşadı), yeniden yazıldı. Benzetimde 4 ms'yi aşan sıçramalar %46'dan %30'a iniyor, ortalama FPS yaklaşık %2 düşüyor.
- Motor: VRAM payı Windows'ta ayırtılır (`cardmem/share.rs`, `LARP_CARD_RESERVE=0`, funk-larp üzerinden LarpCity Neo). Orada ayırtmadan bütçe her oturumda 350-800 MB düşüyordu.
- Motor: tampon kopyaları çizimden önce hazırlanır (`bufahead.rs`, `LARP_BUFFER_AHEAD=0`, larp-dilih). Orada 50 ms'yi aşan kareler dakikada 13,8'den 6,0'a indi. Bizde yalnızca kayıtlı ve kopyası olmayan tamponlar için çalışır, kart hedefe yaklaşınca ya da RAM azalınca durur, 10 GB altında bekleyen kopyalar 32 MB'ı geçmez.
- Motor: kartın 64/128 MB'lık tampon blokları yer varken arka planda hazırlanır (`heaps.rs`, `LARP_CARD_HEAP_AHEAD=0`, larp-dilih). Orada uzun kareler dakikada 2,3'ten 1,1'e indi. VRAM dolmaya yakınken çalışmaz.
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
- Oyun içi panel: "ember" renk sabitleri (`crates/larp-gpu/src/overlay.rs`).
- Güncelleyici arayüzde kapalı (`launcher/src/brand.ts`). Uygulama kimliği `app.beddie.launcher`.

## VODKA 0.7.6 ile birleştirirken

- Beddie'nin 0.7.5 üzerindeki bütün değişiklikleri kaldı.
- `drivercache.rs`: VODKA'nın açılıştaki önbellek hazırlığı alındı. Oyun sırasındaki temizlik yine yalnızca boş RAM 2 GB'ın altına inince yapılır, açılış hazırlığı tamamlanmadıysa ise hemen yapılır.
- `dstorage.rs`: düşük disk önceliği artık ilk okuyucuya uygulanmaz. VODKA 0.7.6 geciken dokuları onunla öne alabiliyor.
- Uyarılar: VODKA'nın oyun içi Perf Alerts uyarısı kapalı gelir (`perf_alerts`, F10'dan açılır). "VRAM'e sığdır" önerisi gösterilmez, VRAM tahmini yalnızca Gelişmiş ayarlarda görünür. Öneriyi tek yer verir: `play-coach.ts`.
- `play-coach.ts`: yükseltme modu Otomatik ise Series S'te Quality, Series X'te Performance sayılır (0.7.6'nın yeni varsayılanı).
- Işığı dörde bölme hâlâ kapalı. 0.7.6 çizgilenmeyi düzelttiğini söylüyor, oyunda doğrulanınca açılabilir.

## İlk sürümden önce

- [ ] Windows'ta derle ve dene. Bütün Rust kodu ve launcher `x86_64-pc-windows-msvc` için tip denetiminden geçti. C++ ve shader parçaları derlenmedi, oyunda denenmedi.
- [ ] Depo adresi belli olunca değiştir: `launcher/src-tauri/src/updater.rs` (`REPO`, `Source`), `main.rs` (`releases`, `fluxer`, `kofi` bağlantıları), `diagnostics.rs` (hata bildirme adresi). Şu an hepsi VODKA'ya gider.
- [ ] Yukarıdaki her motor değişikliğini kendi anahtarıyla tek tek aç kapa, `hitch:` satırlarını say.
- [ ] `ownqueue.rs` gerçek bir AMD kartta denenmedi: siyah ekran, pencere boyutu değişimi, F10'dan FSR açma kapama.
- [ ] `bufahead.rs`: yanlış ya da titreyen model var mı bak, `LARP_BUFFER_AHEAD=0` ile karşılaştır.
- [ ] `share.rs`: günlükte `card memory: reserved` satırını ve bütçenin düşüp düşmediğini kontrol et.
- [ ] `refresh.rs`: Alt+Tab, HDR ve ikinci ekranla dene, oyun çökünce yenilemenin geri döndüğünü gör.
- [ ] `LARP_LIGHTING_SPLIT_4WAY=1` ile gölge kaybı ya da çizgilenme var mı bak, yoksa aç.
- [ ] Karşılaştırmayı VODKA 0.7.6 ile yap, 0.7.5 ile değil.
- [ ] `uihalf.rs`: menü, harita, telefon ve HUD'da kayma ya da kesilme var mı bak.
- [ ] Bellek önceliğini `LARP_RESIDENCY_PRIORITY=0` ile karşılaştır, özellikle VRAM dolu 6 GB kartta.
- [ ] 0.7.4'ün iş zamanlamasını ölç. (larp-more-better aynı zamanlamanın bir benzerini kullanıp takılmıyor, yani tek suçlu olmayabilir.) @h4nkick'in RTX 4070 testinde Series S trafikte 1% low 0.7.3'te 26-41, 0.7.5'te 15-36. 0.7.5 motorda neredeyse hiçbir şey değiştirmedi, yani fark 0.7.4'ten gelmeli. Karşılaştır: `LARP_SUBRENDER_LPT=0`, `LARP_LIGHTING_SPLIT=0`, `LARP_LIGHTING_BOOST=0`, `LARP_P11_SPLIT=0`, `LARP_RT_PHASE_BOOST=0`.
- [ ] Öneri eşiklerini (%30 VRAM aşımı, %75 ekran kartı süresi, 2000 çizim) gerçek günlüklerle ayarla.
- [ ] 6 ve 8 GB kartta üç görünümün her birinde VRAM, gerçek FPS ve %1 low ölç.
- [ ] Güncelleyiciyi ancak kendi sürüm akışın hazır olunca aç: `BRAND.updates`.
