# Tur 5: son okuma

`93514cc`'den bu yana bütün fark yeniden okundu. Yeni hata bulunmadı, kod değişmedi.

## Denetimler
- clippy: `beddie-native` temiz, `larp-gpu` yeni kod için uyarı vermiyor.
- MSVC tür denetimi: `larp-gpu`, `larp`, launcher ve `tequila-pc` geçti (gerçek Microsoft derleyicisiyle bağlama değil).
- Bütün testler son halde yeniden çalıştırıldı, sonuçlar `DURUM.md`'de.

## Shader sırası ve kare düzeni: eklenmedi
Klasik motorda zaten var: öncelikli derleme, iş parçacığı sınırları, kare geç kalınca kısma, kare aralama. Üstüne ikinci bir düzen yazmak ikisini çakıştırırdı. Oyunda ölçülmüş bir boşluk görülürse yeniden bakılır.

## Sonraya kalan fikirler (önce oyun ölçümü gerekir)
1. `foreseen` yüksek ve aşım sürüyorsa tahminin gücünü artırmak
2. Native tarafta hedef düşünce motorun boşaltmasını beklemek
3. İnce dokuyu kopyalamadan paylaşmak
