# Kararlar

- **Dal:** `native`, `main`'den (`93514cc`) sonra `0e93178` üstünden devam eder. Kullanıcı 30 Aralık'ta "son commit edilen halde devam edelim" dedi. Bu, "Tequila'ya bakarak yazma" kuralından önce gelir; `0e93178` geri alınmadı.
- **Köken:** `0e93178` Tequila 0.8.2'nin kaynağı okunduktan sonra yazıldı. "Görülmeden yazıldı" denmez. Yeni işlerde yine kod kopyalanmaz.
- **Kapsam:** Yeni kod `beddie-native/` klasörüne yazılır. Oyunu tek başına açmaz, önce klasik motora bağlanır. `LARP_BEDDIE_NATIVE=1` olmadan kapalıdır.
- **İlk iş:** İnce doku karttaysa kaba mip'i yeniden yüklememek. Üç oyunda %10,5, %14,2 ve %18,5 ölçüldü (sınır %10).
- **Ekran adları:** Yalnızca native hazırlık penceresi, F1 başlığı ve sürüm satırı "Beddie" oldu. Lisans, teşekkür ve kaynak satırları GPL gereği duruyor. Dosya adları, `TEQUILA_*` değişkenleri ve sürücü profili değişmedi: değişirse eski önbellek ve ayarlar bulunamaz.
- **Push yok:** Otomatik hatırlatma istese de push ve release yapılmaz.
