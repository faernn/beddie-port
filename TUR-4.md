# Tur 4: native bellek parçaları

`small_card.rs`, `follow.rs`, `streamed.rs`, `space.rs`, `pipelines.rs` bağlantıları yeniden okundu.

## Bakılan, sorun çıkmayan
- Kilit sırası her yerde aynı (önce havuz, sonra `FOLLOW`), kilitlenme yok.
- 6 GB / 8 GB sınırları iki dosyada aynı (7 GiB ve 10 GiB).
- Başka biri bütçeyi değiştirirse takip kendini bırakıyor.

## Eklenen
1. 50.000 adımlık uydurma yük testi, 6 ve 8 GB için. Hiçbir bütçe sınırının dışına çıkmıyor, Windows bütçeyi yarıya indirse de; yer açılınca en üste geri dönüyor.

## Yapılmayanlar
| Fikir | Neden |
|---|---|
| Hedefi düşürdükten sonra motorun boşaltmasını beklemek | Şu an gecikme sırasında saniyede 64 MB daha inebilir (tahmin). Gerçek gecikme bilinmiyor. Günlükteki "so far X to Y" değeri görülünce karar verilmeli |
| Takılan shader için 30 saniyeyi kısaltmak | Bazı shader'lar sürücüde gerçekten uzun sürüyor, erken bırakılan nesne görünmez olur |

## Sonuç
- `tequila-pc` (Wine): 1345 test, 1276 geçti. 14 hata eskiden de aynı. `LARP_SMALL_CARD=1` ile de aynı sonuç.
