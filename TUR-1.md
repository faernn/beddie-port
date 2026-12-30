# Tur 1: doğruluk

Yeni kodun tamamı baştan sona okundu (`beddie-native/`, `mips.rs`, `cardmem.rs`, `pager.rs`, native parçaları, hazırlık penceresi).

## Bulunan ve düzeltilen
1. **Anahtar shader ısınmasını sıfırlıyordu (önemli).** `LARP_BEDDIE_*` değişkenleri, hazır shader listesinin kimliğine giriyordu. Anahtar her açılıp kapandığında tüm liste soğuyacak, ilk oyun takılacak, açık/kapalı karşılaştırması yanlış çıkacaktı. Artık kimliğe girmiyor, testi var.
2. **Kopyadan dolan değişiklik, okuma bekleyen gibi sayılabiliyordu** (`read_levels`). Yalnız denetim kipinde etkiliydi, düzeltildi.
3. **Tahmin hesabı saçma bir bellek değerinde taşabilirdi.** Geniş sayıya geçti, 20.000 adımlık rastgele testi var.

## Bakılan, sorun çıkmayan
- Bellek sıkıştırma, kopyası bekleyen dokuyu taşıyamaz: ek kullanıcı sayıldığı için `users_all_shown` onu eler.
- Pipeline kodunun kimliği (`PIPELINE_CODE`) değişen dosyaların hiçbirini içermiyor. Güncelleme mevcut listeyi geçersiz kılmaz.
- Native motorun hazırlığı ortam değişkenlerini kimliğe katmıyor.

## Yapılmayanlar
| Fikir | Neden |
|---|---|
| Kopyalamak yerine ince dokuyu iki tutamağa paylaştırmak | VRAM kazancı küçük (kaba kopya incenin en çok dörtte biri), her görünümün taban seviyesini değiştirmek riskli |
| Kaynağın "son kullanım" sırasını korumak | Yeniden istenen doku gerçekten yeni kullanılmıştır, ölçüm olmadan değiştirilmez |
| `LARP_STREAM_STANDING`'i de kimlikten çıkarmak | Bizim anahtar değil, onu kullananlara bir kez yeniden ısınma yaşatır |

## Sonuç
- `larp-gpu` (Wine): 2988 test, 2817 geçti. Kalan 85 hata ve 1 çökme, değişmemiş motorda da aynı. Yeni bozulan yok.
- `beddie-native`: 10 test geçti.
