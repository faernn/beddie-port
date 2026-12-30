# Tur 6: Xiaohu fikirlerinden yazılan kodun incelemesi

## Bulunan ve düzeltilenler (fayda sırasıyla)
1. **Yeniden sorma işe yaramayabilirdi:** Beklerken bir sonraki kare aynı dokuyu isteyip reddi kesinleştirebiliyordu. Kart yeni reddettiyse, yapılmamış dokuya giden yüklemeler en çok 1 saniye sırada kalıyor. Gösterme veya kopyalama emri olan dokunun yüklemesi beklemez, sıra bozulmaz.
2. **Bekleyen depolama iş parçacığıydı:** Okumaları 315 ms geciktirebilirdi. Bekleme, doku yapan ayrı iş parçacığına taşındı. Kare ve okuma beklemiyor.
3. **Yer açan yoktu:** Kart reddettikten sonraki 1 saniye, yalnız saklanan dokular bırakılıyor; aynı bloklarda durdukları için yer onlardan çıkar.
4. **Native, uzun süre dolu kart:** Bekleyen her doku 50 ms'de bir ayrı sorardı. Artık tur başına en çok bir reddedilen istek var.
5. **İş parçacığı numarası yeniden kullanılırsa** düşük öncelikli yeni iş parçacığı yavaş çekirdeklere açılmıyordu. Düzeltildi.

## Simülatör (uydurma yük, ölçüm değil)
Saklanan dokuların tümü atılırsa okuma sayısı 6 GB'ta %3, 8 GB'ta %5 artıyor. `LARP_BEDDIE_KEEP`'in kazancı en çok bu kadar beklenir.

## Eklenmedi
- Yeni reddedilen dokuyu daha kaba seviyeyle yapmak: görünüm ve seviye hesabı değişir, kart olmadan sınanamaz.
- İki iş parçacığının aynı anda beklemesi: doku yapımı tümüyle dururdu.

## Test sonucu
`beddie-native` 22 geçti. `larp-gpu` 3003 test: 2832 geçti, 85 başarısız + 1 çökme (hepsi önceden de vardı), 85 atlandı. `larp-hle` 932: 917 geçti, 8 başarısız (değişiklikten önce de aynı), 7 atlandı. `tequila-pc` 1347: 1278 geçti, 14 başarısız (önceden de vardı), 55 atlandı. MSVC tür denetimi geçti. Hepsi Wine altında, gerçek kart ve oyun yok.
