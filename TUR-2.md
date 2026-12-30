# Tur 2: kararlılık ve ölçülebilirlik

Basınç seviyelerinin (`Pressure::step`) tahminle nasıl birleştiği yeniden okundu.

## Bulunan ve düzeltilen
1. **Tahmin, toparlanmayı geciktiriyordu.** Kart hedefi aştıktan sonra tahmin 2 saniye daha "doluyor" diyordu. Motor acil seviyeden (3-4) ancak "yer var" görünce döner, yani dokular 2 saniye geç netleşirdi. Artık aşım başlayınca karar tamamen motorun kendi kuralında; eğilim de sıfırdan başlıyor. Simülatör sonucu değişmedi (8,0 sn -> 3,9 sn; uydurma yük, ölçüm değil).

## Eklenen
2. **Oyunda karşılaştırma sayıları.** Günlükteki "card memory summary" satırına eklendi: `times_over_target` (hedef kaç kez aşıldı), `foreseen` (kaçı önceden bilindi), `over_target_ms` (hedef üstünde geçen süre), `most_over_mb` (en büyük aşım). Anahtar kapalıyken de sayılır, davranış değişmez. Böylece açık/kapalı iki oyun aynı sayılarla karşılaştırılır.

## Yapılmayanlar
| Fikir | Neden |
|---|---|
| Tahmini daha erken veya iki seviye birden devreye sokmak | Olmamış bir şey için görüntü bozar, önce oyunda `foreseen` görülmeli |
| `RAISE_FRAMES` ve bekleme sürelerini kısaltmak | Varsayılan davranışı herkes için değiştirir |

## Sonuç
- `larp-gpu` (Wine): 2990 test, 2819 geçti, yeni bozulan yok (85 hata ve 1 çökme eskiden de var).
- `beddie-native`: 12 test geçti.
