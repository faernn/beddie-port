# Tur 7: yeniden sorma ile bellek yolunun birleştiği yerler

## Düzeltilenler
1. **Saklanan dokular tek karede atılıyordu:** 200 MB'lık yüzlerce dokuyu bir anda bırakmak kendi başına takılma olabilir. Artık karede en çok 64 MB (6 GB'ta yaklaşık 4 kare).
2. **Yükleme sırası:** Ayıklama sürerken doku yapılırsa, aynı dokuya giden iki yüklemenin sırası ters dönebilirdi. Her doku için tek karar veriliyor.
3. **Native:** Kart uzun süre doluyken bazı dokular hiç sorulmadan "olmadı" sayılabiliyordu. Son denemede her zaman sorulur.
4. **Native'de yer açma yoktu:** Red gelince gösterilmeyen dokulardan 64 MB'a kadar bırakılıyor.
5. İlk redden sonra sıra her karede ayıklanıyordu. Artık yalnız redden sonraki 1 saniye.
6. `asked_again`, dinlenme süresindeki dokuları da sayıyordu. Düzeltildi.

## Eklenmedi
- Red nedenini (bütçe, sistem belleği) ayırmak: karttan gelen gerçek hata kodlarını oyunda görmek gerekir.

## Test sonucu
`beddie-native` 23 geçti. `larp-gpu` 3004: 2833 geçti, yeni başarısız yok. `tequila-pc` 1348: 1279 geçti, yeni başarısız yok (küçük kart anahtarı açıkken de aynı).
Bütün Beddie anahtarları açıkken `larp-gpu`'da 6 eski test düşüyor. Tek tek bakıldı, beklenen fark: 3'ü 300 kareyi süre geçmeden koşturuyor (`STEADY` süreye de bakar), 3'ü eski yer açma sayısını birebir bekliyor (`KEEP` onu değiştirir).
