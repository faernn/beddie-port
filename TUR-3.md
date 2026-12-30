# Tur 3: hazırlık penceresi

Pencere F9 panelinin kendi çizim kütüphanesine (`larp-overlay`) geçti. Bu turda kodu yeniden okundu, dört durumun resmi çizdirilip gözle bakıldı.

## Bulunan ve düzeltilen
1. Launcher pencereye F9'un siyah temasını gönderiyordu, pencere bu adı tanımadığı için laciverte düşüyordu. Artık aynı temayı okuyor.
2. Süre tahmini yokken "%" işareti yukarıda tek başına kalıyordu, rakamın dibine alındı.

## Eklenen
3. En uzun yazıların (saatler süren adım, 9000 saniye sessizlik) kesilmeden sığdığını ve düğmelerin çakışmadığını denetleyen test.
4. Başlık çubuğu Windows 11'de panelin siyahı oluyor, Windows 10'da koyu.

## Yapılmayanlar
| Fikir | Neden |
|---|---|
| Türkçe yazılar | Panelin yazı tipinde ş, ı, ğ yok, F9 da bu yüzden İngilizce |
| Enter tuşu ile seçme | Bilerek yok: başka pencereye basılan Enter hazırlığı yarıda bırakabilir |

## Sonuç
- Launcher (Wine): 676 test geçti. 15 hata var, hepsi değişiklikten önce de aynı.
- MSVC tür denetimi geçti (testten önceki halde, Tur 5'te yinelenecek). Pencere gerçek Windows'ta henüz açılmadı.
