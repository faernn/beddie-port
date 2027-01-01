# Durum

Oturum kesilirse önce bu dosyayı, sonra `KARARLAR.md`'yi oku.

## Bitti (bulutta)
- [x] Launcher'daki konsol ve bellek seçimi native'e gidiyor
- [x] Native, 6/8 GB: bellek payı, 1 MB bloklar, canlı doku hedefi (`LARP_SMALL_CARD=1`)
- [x] Takılan shader yalnızca bir kez, en çok 30 sn bekleniyor
- [x] Hazırlık penceresi "Beddie" adıyla ve F9 panelinin tasarımıyla
- [x] `beddie-native/`: bellek kararları, simülatör, testler
- [x] İnce doku karttaysa kabası diskten okunmuyor, kartta kopyalanıyor (`LARP_BEDDIE_FINER`)
- [x] Kart dolmadan önce yalnız en uzak dokular bir seviye iniyor (`LARP_BEDDIE_FORECAST`)
- [x] `LARP_STREAM_STANDING` açıkken bütçelerin giderek küçülmesi düzeltildi
- [x] Shader sırası ve kare düzeni incelendi, motorda zaten var (`TUR-5.md`)
- [x] 5 inceleme turu: `TUR-1.md` ... `TUR-5.md`
- [x] Xiaohu 4.1.2 incelendi, önerilen fikirler yazıldı (`FIKIRLER-XIAOHU.md`): `LARP_BEDDIE_STEADY`, `_KEEP`, `_AGAIN`, `_CORES`, native'de `LARP_SMALL_AGAIN`
- [x] 3 inceleme turu daha: `TUR-6.md`, `TUR-7.md`, `TUR-8.md`
- [x] Launcher'ın beş sayfası yeni tasarımda (`launcher/src/night.css`): Oyna, Ayarlar, Kayıtlar, Modlar, Sistem; ilk kurulum, çökme ve tuş atama da uyumlu
- [x] Native'in oyun içi F9, F10, uyarı ve shader ilerleme panelleri Beddie'nin (eskileri: `LARP_NATIVE_TEQUILA_PANELS=1`)

- [x] Native artık launcher'daki mod, yama ve diğer başlatma ayarlarını klasik motorla aynı alıyor (`process/environment.rs` `native_launch`); VISE'ın `xinput1_4.dll` dosyası da yükleniyor
- [x] Beddie Fluxer düğmesi beş sayfanın hepsinde
- [x] Hazırlık ekranı yeni tasarımda: Oyna düğmesi ilerleme çubuğuna dönüşür, üstünde kalan süre, geçen süre ve shader sayısı
- [x] Native 6/8 GB için bir tur daha (`TUR-9.md`): önceden sezme, eksik kadar geri çekilme, daha sıkı doku blokları
- [x] "İşlemci hızlandırma (deneysel)" (`fastCpu`, `LARP_BEDDIE_FAST_CPU=1`), yalnız Native, varsayılan kapalı; oyunda denenmedi. Sıradaki: aynı ayarlarla kapalı ve açık iki Portwatch testi, günlükte `recording` satırları
- [x] "Temiz görüntü (deneysel)" (`cleanPicture`, `LARP_BEDDIE_CLEAN_PICTURE=1`), iki motorda, varsayılan kapalı; oyunda denenmedi
- [x] Klasik motorda 6/8 GB ve 12 GB modlarının yeni parçaları (`beddie-native/src/modes.rs`); oyunda denenmedi
- [ ] Panjur arkasındaki camlarda siyah kareler: oyunun o gölgelendiricisi elde olmadan yazılamıyor
- [x] "12 GB ve üstü ekran kartı modu (deneysel)" (`LARP_LARGE_CARD=1`, `largeCard`), varsayılan kapalı; Konsol görünümü bu modda PS5 Pro ayarlarıyla. 12 GB ve üstü kartta denenmedi
- [x] Launcher'da "6/8 GB ekran kartı modu (deneysel)" ayarı (Ayarlar > Kalite ve oyun dünyası), varsayılan kapalı
- [x] Native'in kart denetimi oyunun Direct3D'siyle (RTX 3080 bildirimi; Windows 10'da denenmedi)
- [x] Oyna sayfasında "Beddie Portwatch" kutusu (son test sonucu veya destek çağrısı); gerçek kayıttan sonra denenmedi
- [x] Oyundan sonra Portwatch daveti (`launcher/src/portwatch-invite.ts`); sahte launcher'da görüldü, gerçek oyundan sonra denenmedi
- [x] Portwatch kaydında F9 panelinin başlığında bölüm ve yaklaşık kalan süre (oyunda denenmedi)
- [x] Native: yük artınca okumaya yardım eden iş parçacıkları (`system/help.rs`) ve boş RAM'e göre büyüyen doku belleği (`system/warm.rs`); yardımcılar oyunda denendi, kullanıcı daha iyi buldu, korunacak. Büyüyen bellek RAM dolu olduğu için devreye girmedi, RAM boşken denenecek

`LARP_BEDDIE_NATIVE=1` klasik motordaki altı parçayı birden açar. Bir parçayı ayrı kapatmak için onun adını `0` yap (örnek: `LARP_BEDDIE_CORES=0`). Hepsi varsayılan kapalı.

## Test sonuçları (Linux'ta Wine ile)
| Parça | Geçen | Hata | Değişiklikten önce |
|---|---|---|---|
| `beddie-native` | 23 | 0 | yok |
| `larp-gpu` | 2834 | 85 + 1 çökme | aynı testler |
| `larp-hle` | 917 | 8 | aynı testler |
| `tequila-pc` | 1290 | 13 | önceki 14'ün içinden |
| launcher Rust | 678 | 15 | aynı testler |
| launcher sayfa testleri (JS) | 150 | 154 | aynı testler |

Kalan hatalar değişmemiş kodda da aynı. Wine kaynaklı oldukları tahmin, Windows'ta görülecek. MSVC tür denetimi geçti. Bütün Beddie anahtarları açıkken `larp-gpu`'da 6 eski test daha düşer, nedeni `TUR-7.md`'de.

`tequila-overlay`'in kendi testleri derlenmiyor: `panel.rs` depoda hiç yok, bu değişiklikten önce de öyleydi. Paneller `tequila-pc` testleriyle sınandı.

**Yapılmadı:** gerçek Windows derlemesi, gerçek ekran kartı, oyun. FPS veya takılma kazancı ölçülmedi.

## Kaldı (bilgisayarda, sırayla)
0. [ ] Yeni launcher tasarımını Windows'ta aç, sayfalara bak (yalnız tarayıcıda sahte verilerle görüldü)
0. [ ] Native'i bir `.asi`/`.dll` modla, sonra VISE ile aç; `tequila-native.log` içinde `mods summary` ve `mod loaded` satırlarına bak
1. [ ] Windows'ta derle; `larp-gpu`, `larp-launcher`, `tequila-pc`, `beddie-native` testlerini çalıştır
2. [ ] Kartta sahte dokularla kısa kopya testi (`LARP_BEDDIE_FINER`), görüntü bozulmadan aynı baytlar gelmeli
3. [x] Deneme paketi `Beddie-2.4-test.zip` bulutta derlendi (taşınabilir, native parçaları içinde); Windows'ta açılması denenmedi
4. [ ] Hazırlık penceresini gerçek Windows'ta aç, resmine bak. Oyunda F9 ve F10'u aç: klavye, fare, tekerlek, kol; bir ayarı değiştir, oyunu yeniden aç, ayar duruyor mu
5. [ ] Kullanıcı oynar: aynı yol, bir kez "6/8 GB ekran kartı modu" kapalı, bir kez açık. Native günlüğünde `the engine aims for` satırı (`times ahead of need`) da bakılır. Günlükte "card memory summary" satırındaki `finer_copies`, `times_over_target`, `foreseen`, `over_target_ms`, `most_over_mb`, `asked_again`, `came_after_all` karşılaştırılır
6. [ ] Son rapor

## İlk gerçek deneme (30 Aralık)
Paket Windows'ta açıldı ve native motorla oyuna girildi. Oyunda sürekli "Gölgelendiriciler oluşturuluyor" çıktı ve oyun dondu (6 gerçek FPS görüldü).
Nedeni: paketin içinde pipeline listesi yok, ilk oturumda yalnız compute shader'ları önden derleniyor.
- [x] Listesiz ilk oturumda sık çizilenler, motor onları oluşturdukça derlenir (`render/met.rs`).
- [x] Launcher ile native motorun ortak sayfası aynı düzene getirildi (`launcher/src-tauri/src/native/prepare.rs`).
- [ ] İkisi de oyunda denenmedi.

## Tam hazırlıktan sonraki deneme (30 Aralık, native, 3 dakika)
Önden hazırlık 11 dakika sürdü ve bitti. Oyunda ilk görüşte derlenen shader beklemesi görülmedi, hazır olanlar diskten geldi.
Günlükten: 26,5 gerçek FPS, 11,6 uzun kare/dk (50 ms ve olağanın 1,5 katı üstü), en uzun kare 363 ms (dünyaya girişte).
2.2.4 ve 2.3.0 ile karşılaştırma kesin değil: onlar klasik motorla ölçüldü, yöntemleri yazılı değil.
- [ ] Kart belleği kullanımı ayrılan sınırın üstünde (5,2-5,8 / 5,15 GiB): kalan uzun karelere etkisi ölçülmeli.
- [x] Launcher'daki Günlükler düğmesinin klasöründe artık native günlüğü de var: `beddie-native.log`, `beddie-native-previous.log`, `beddie-native-pipelines.log`, `launcher.log` içinde `[native]` satırları. Oyunda denenmedi, 2.4.0'da yok.
- [ ] Listesiz ilk oturumda `Programs::keep` on binlerce pipeline'ı oyun sırasında derliyor.
- [x] Klasik motorda FSR kare üretimi çökmesi (`DXGI_ERROR_ACCESS_DENIED`) düzeltildi; gerçek kartta denenmedi, 2.4.0'da yok.
- [x] Beddie Portwatch düğmesi eklendi (Fluxer'ın üstünde); tarayıcıda sahte verilerle görüldü, Windows'ta tıklanmadı.
- [x] Portwatch düğmesi artık kaydı kendisi alıyor (`launcher/src-tauri/src/portwatch.rs`, `launcher/src/portwatch.ts`), resmî VIrage 1.1.1 ile.
- [x] Kayıttan önce motor soruluyor (klasik / Native). Native ayrı süreçte çalışır, `LARP_MODS_DIR_ONLY=1` artık onda da geçerli. 2.4.1 deneme paketinde yok.
- [ ] Bu kayıt gerçek oyunda denenmedi: VIrage yükleniyor mu, ayarları kabul ediyor mu (`run_01.json` içinde `settings.seal`), oyun 3. bölümde kapanıyor mu, PortWatch ZIP'i alıyor mu.
- Eski `benchmark.rs` (VIrage 0.7.3) ekranı olmadığı için olduğu gibi duruyor.
- [x] Deneme paketi `Beddie-2.4.1-test.zip` derlendi (Portwatch kaydı, FSR düzeltmesi, native günlüğü); Windows'ta denenmedi.

- [x] 2.4.1 yayım için hazırlandı (`main`, `Beddie-win64.zip`). İçindeki yenilikler gerçek oyunda denenmedi.
- [x] Native kart denetimi `nvapi_cvv` satırını artık doğru `settings.ini`'den okuyor (RTX 3080 bildirimi). Yalnız yerelde, 2.4.1'de yok; gerçek kartta denenmedi.
- [x] Native, eski Windows'tan kart belleğini Geliştirici Modu ile istiyor (`render/cvv.rs`, `native/card.rs`). Yalnız yerelde; Windows 10'da denenmedi.
- [x] Native, hızlı sürüşte dokular (`engine/speed_textures.rs`, `LARP_SPEED_TEXTURES`): küçük kart modunda açık. Oyunda denenmedi; günlükte `textures at speed` sayıları.
- [x] Native, küçük kart modunda üç ekleme: gölgelendirici bekleme sınırı (`programs.rs`), taşma takibi ve 6 GB bütçesi (`overflow.rs`). Oyunda denenmedi; günlükte `moved off the card` ve `so as not to hold a frame up`.

- [x] Launcher: bilgisayara göre seçilen ayarlar kutusu (`pc-plan.ts`, `pc-engine.ts`), RAM algılama; Native'de 6 GB için 2600 hedefi. Oyunda denenmedi.
- [x] Native, küçük kart modunda şişen kart belleği (`render/written_depth.rs`, `small_card.rs`, `system/follow.rs`): geç açılan derinlik kopyaları, daha az boş yığın, oyuncunun doku hedefinin geçici inmesi. Birim testleri ve yazılım kartında (Mesa, vkd3d-proton) derinlik kopyası testi geçti; 16 bit derinlik testleri yazılım kartında eski kodla da düşüyor. Oyunda denenmedi.

- [x] Native, küçük kart modunda dört ekleme: unutulan resimler RAM'e (`render/forgotten.rs`), RTX 40'ta DLSS K (`dlss.rs`), kartta öncelik (`card::stays`), değişmeyen arabellekler (`render/unchanged.rs`). Birim testleri ve yazılım kartında testler geçti. Oyunda denenmedi.
- [x] Deneme paketi kart süresini program program günlüğe yazar (`BEDDIE_TEST_TIMES` derlerken verilirse). Yayın paketinde kapalı.
- [ ] Kısa gölgelendiriciler: 7 programdan 3'ü bizde zaten var (`117143a278e9a631`, `488b12f581b37bfc`, `2f03a2df10503cef`). Kalan 4'ü yazılmadı, gerekçesi `KARARLAR.md`'de.

- [x] 2.4.1'den sonraki kod yeniden baştan sona okundu. Launcher'da üç hata düzeltildi (eski doku önerisi, eksik liste, Konsol'da kalabalık), Native'e üç önlem eklendi.

- [x] 2.5.0 yayıma hazırlandı, yalnız yerelde: sürüm numarası, sürüm notları, ana sayfa (üç dil), değişiklik günlüğü. Yayımlanmadı.

## Sıradaki adım
Kullanıcı onaylarsa `native` dalı `main`'e gönderilir, `v2.5.0` etiketi ve iki dosya (`Beddie-win64.zip`, `SHA256SUMS.txt`) yayımlanır.

Önceki:
Kullanıcı yeni paketle, doku hedefi 2600 iken en az 30 dakika oynar. Günlükte `forgotten ones`, `stayed at home`, DLSS modeli ve program başına kart süreleri okunur.

Önceki:
Kullanıcı yeni paketle, doku hedefi 2600 iken en az 30 dakika oynar. Günlükte `depth ones with another for shaders to write (… there now, … given back)` ve `the engine aims for … as the player said` satırlarına, 25. dakikadan sonraki kart belleğine bakılır.

Önceki:
Yukarıdaki üç madde.
