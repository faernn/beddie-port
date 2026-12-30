# Kararlar

- **Dal:** `native`, `main`'den (`93514cc`) sonra `0e93178` üstünden devam eder. Kullanıcı 30 Aralık'ta "son commit edilen halde devam edelim" dedi. Bu, "Tequila'ya bakarak yazma" kuralından önce gelir; `0e93178` geri alınmadı.
- **Köken:** `0e93178` Tequila 0.8.2'nin kaynağı okunduktan sonra yazıldı. "Görülmeden yazıldı" denmez. Yeni işlerde yine kod kopyalanmaz.
- **Kapsam:** Yeni kod `beddie-native/` klasörüne yazılır. Oyunu tek başına açmaz, önce klasik motora bağlanır. `LARP_BEDDIE_NATIVE=1` olmadan kapalıdır.
- **İlk iş:** İnce doku karttaysa kaba mip'i yeniden yüklememek. Üç oyunda %10,5, %14,2 ve %18,5 ölçüldü (sınır %10).
- **Ekran adları:** Yalnızca native hazırlık penceresi, F1 başlığı ve sürüm satırı "Beddie" oldu. Lisans, teşekkür ve kaynak satırları GPL gereği duruyor. Dosya adları, `TEQUILA_*` değişkenleri ve sürücü profili değişmedi: değişirse eski önbellek ve ayarlar bulunamaz.
- **Push yok:** Otomatik hatırlatma istese de push ve release yapılmaz.
- **Yol ile bağlama:** `beddie-native`, `larp-gpu`'ya `Cargo.toml` bağımlılığı olarak değil dosya yoluyla bağlı. `larp-gpu/Cargo.toml` ve kök `Cargo.lock` shader önbelleğinin kimliğinde, değişirse herkesin önbelleği soğur.
- **Anahtarlar kimlikte değil:** `LARP_BEDDIE_*` hazır shader listesini etkilemez. Açık/kapalı karşılaştırması ancak böyle adil olur.
- **İnce dokudan kopya:** Beklenen kazanç daha az okuma, çok daha az veri değil (kaba seviyeler küçük). Simülatörde okuma sayısı %3-10 az, veri %0,4-1,3 az. Uydurma yük, ölçüm değil.
- **Akıllı atma yazılmadı:** Simülatörde en çok %0,5 kazandırdı, çıkarıldı.
- **Tahmin:** Son saniyenin artışı hedefi 1,5 sn içinde aşacaksa yalnız en uzak iki bant bir seviye iner. Aşım başlayınca karar motorun kendi kuralında.
- **Shader sırası ve kare düzeni:** Motorda zaten olgun, ikincisi yazılmadı.
- **Hazırlık penceresi:** F9'un kütüphanesi `larp-overlay` kullanılıyor, kopyası çıkarılmadı. Launcher'a yeni gelen dış paketler yalnız yazı tipi çizimi için (`ab_glyph` ve bağımlılıkları), motor zaten kullanıyordu.
- **Xiaohu 4.1.2:** Kullanıcı 30 Aralık'ta özellikle bakılmasını istedi. VIctory çatalı olduğu için yalnız belgeleri okundu, kod alınmadı. Seçilenler ve gerekçeler `FIKIRLER-XIAOHU.md`'de.
- **Reddedilen doku:** Bekleyen yalnız depolama veya doku iş parçacığıdır, aynı anda bir tane. Başarısız okumayı bildiren çağrı oyunun iş parçacığından gelebilir, orada beklenmez.
- **Düşük öncelikli iş parçacıkları:** Yavaş çekirdeklere bağlanmıyor, iki tür çekirdek de açılıyor; seçimi Windows yapar.
