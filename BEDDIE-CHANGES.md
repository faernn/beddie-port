# Beddie değişiklikleri

Taban: VODKA 0.7.5 (`926b76c`). Değişiklik tarihi: 16 Aralık 2026.

- Launcher: logo, simge, renkler, görünüm görselleri, Exo 2 yazı tipi (OFL, `launcher/src/fonts/Exo2-OFL.txt`).
- Bilgisayara göre üç görünüm: `launcher/src/pc-looks.ts` (kurallar, kart sınıfları clancy-larp 1.9.2'den uyarlandı) ve `graphics-presets.ts`. Yeni kurulumda önerilen görünüm kendiliğinden seçilir (`chooseFirstLook`). Ayarlardaki RTX/FSR hazır ayar düğmesi kaldırıldı.
- Her görünümde 2× kare oluşturma. Oyun sonrası öneri: `play-advice.ts` (günlüğü okur ve karar verir), `play-coach.ts` (gösterir, uygular, geri alır). Motorun `Meter::frame` ve `card memory summary` satırlarına dayanır, bu satırlar değişirse testler uyarır.
- Motor: bellekte tutulan çizilmiş pipeline sayısına sınır (`crates/larp-gpu/src/pipeline/created.rs`, `LARP_DRAWN_CAP`, clancy-larp 1.9.2'den uyarlandı). Liste artık son kullanıma göre sıralı: her oturum çizdiği pipeline'ları bir kez yeniden yazar, `tidy_drawn` tekrarları temizler.
- Motor: kart belleğinde kalma önceliği (`crates/larp-gpu/src/residency.rs`, `hostmem.rs` içindeki `priority_of`, `LARP_RESIDENCY_PRIORITY=0` kapatır, larp-more-better v0.5.1'den uyarlandı).
- Motor: geç kalan kareden sonra tam kare aralığı (`frame.rs`, `LARP_EVEN_PACING=0` kapatır, vodka-rdna 1.4.0 üzerinden Zelbrad'ın VIda-LARP'ı).
- Motor: silah çekince gelen görünüm yığınını yardımcı iş parçacıkları hazırlar (`heappass.rs`, `LARP_HEAP_PASS_HELPERS=0`, vodka-rdna 1.4.1-pre.4).
- Motor: kareyi kaydeden iş parçacıkları, iş havuzlarının önceliğine çıkar (`LARP_RECORD_PRIORITY=0` kapatır). Kod VODKA'da kapalı duruyordu, larp-dilih ölçümlerine dayanarak açıldı.
- Motor: NVIDIA shader önbelleği oyun içinde yalnızca RAM 2 GB'ın altına inince kırpılır (`drivercache.rs`, `LARP_DRIVER_CACHE_QUIET=0` VODKA gibi davranır). VODKA 0.7.2 bunu oyun içinde her yeni derlemeden sonra yapıyor.
- Motor: 6 GB kartlarda doku blokları 32 yerine 16 MB (`texheap.rs`, `LARP_TEX_BLOCK_MB`, victory-4050).
- Motor: kart FPS sınırına yetişemeyince kareleri eşit aralığa yayar, yetişince bırakır (`frame.rs` `Smooth`, `LARP_SMOOTH_PACING=0`, larp-more-better 0.5.3 fikri, kendiliğinden açılması bizden).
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

## İlk sürümden önce

- [ ] Windows'ta derle ve dene. `larp-gpu` ve launcher `x86_64-pc-windows-msvc` için tip denetiminden geçti. `apps/larp`, C++ ve shader parçaları derlenmedi, oyunda denenmedi.
- [ ] Depo adresi belli olunca değiştir: `launcher/src-tauri/src/updater.rs` (`REPO`, `Source`), `main.rs` (`releases`, `fluxer`, `kofi` bağlantıları), `diagnostics.rs` (hata bildirme adresi). Şu an hepsi VODKA'ya gider.
- [ ] Yukarıdaki her motor değişikliğini kendi anahtarıyla tek tek aç kapa, `hitch:` satırlarını say.
- [ ] `ownqueue.rs` gerçek bir AMD kartta denenmedi: siyah ekran, pencere boyutu değişimi, F10'dan FSR açma kapama.
- [ ] `uihalf.rs`: menü, harita, telefon ve HUD'da kayma ya da kesilme var mı bak.
- [ ] Bellek önceliğini `LARP_RESIDENCY_PRIORITY=0` ile karşılaştır, özellikle VRAM dolu 6 GB kartta.
- [ ] 0.7.4'ün iş zamanlamasını ölç. (larp-more-better aynı zamanlamanın bir benzerini kullanıp takılmıyor, yani tek suçlu olmayabilir.) @h4nkick'in RTX 4070 testinde Series S trafikte 1% low 0.7.3'te 26-41, 0.7.5'te 15-36. 0.7.5 motorda neredeyse hiçbir şey değiştirmedi, yani fark 0.7.4'ten gelmeli. Karşılaştır: `LARP_SUBRENDER_LPT=0`, `LARP_LIGHTING_SPLIT=0`, `LARP_LIGHTING_BOOST=0`, `LARP_P11_SPLIT=0`, `LARP_RT_PHASE_BOOST=0`.
- [ ] Öneri eşiklerini (%30 VRAM aşımı, %75 ekran kartı süresi, 2000 çizim) gerçek günlüklerle ayarla.
- [ ] 6 ve 8 GB kartta üç görünümün her birinde VRAM, gerçek FPS ve %1 low ölç.
- [ ] Güncelleyiciyi ancak kendi sürüm akışın hazır olunca aç: `BRAND.updates`.
