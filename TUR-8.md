# Tur 8: son okuma

`93514cc`'den bu yana bütün fark yeniden okundu.

## Düzeltilen
1. **Boşuna yeniden sorma:** Bir iş parçacığı yer beklerken diğeri, reddedilen dokuları 5 ms'de bir yeniden soruyordu. Sırada başka doku varken onu da geciktirirdi. Artık reddedilenler kenara konuyor, bekleyen bitince geri veriliyor. Hiçbirinin kaybolmadığı iki iş parçacığı ve 4000 işle sınandı.

## Eklenmedi (önce oyun ölçümü gerekir)
1. `foreseen` yüksek ve aşım sürüyorsa tahminin gücünü artırmak
2. Native tarafta hedef düşünce motorun boşaltmasını beklemek
3. İnce dokuyu kopyalamadan paylaşmak
4. Yalnız gereken kart işaretini beklemek (sırayı değiştirir, kart olmadan sınanamaz)
5. Red nedenine göre ayrı davranmak

## Test sonucu
`larp-gpu` 3005: 2834 geçti, yeni başarısız yok. MSVC tür denetimi (`larp-gpu`, `larp-hle`, `larp`, `tequila-pc`) geçti. Diğer sayılar `DURUM.md`'de.
