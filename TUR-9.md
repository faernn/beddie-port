# Tur 9: native, 6 ve 8 GB için eksik ne var?

Native motorun bellek kodu ve launcher bağlantısı yeniden okundu. Hiçbiri kartta veya oyunda ölçülmedi.

## Eklendi
| Eksik | Yeni davranış | Anahtar |
|---|---|---|
| Doku hedefi kart dolunca düşüyordu | Son iki saniye üst üste artış varsa 2 sn sonrası hesaplanır, dolmadan düşer | `LARP_STREAM_AHEAD=0` kapatır |
| Eksik ne olursa olsun saniyede 64 veya 128 MB iniyordu | Kalan eksiğin yarısı kadar, en çok 256 MB iner; önceki adımın etkisi iki kez sayılmaz | aynı |
| Dağınık doku blokları kart daralmadan ancak 1/8'i boşsa toplanıyordu | Küçük kartta 1/16'da toplanır, taşıma hızı aynı | `LARP_SMALL_TIDY` |
| Küçük kart modu yalnız `.cmd` ile açılıyordu | Ayarlar'da "6/8 GB ekran kartı modu (deneysel)" anahtarı, iki motora da gider | launcher ayarı, varsayılan kapalı |

İlk üçünü `LARP_SMALL_CARD=1` açar.

## Uydurma yükte sonuç (ölçüm değil)
6 GB kart, payın altında kalınan saniye ve en büyük eksik, eski -> yeni:

| Yük | Eski | Yeni |
|---|---|---|
| Saniyede 30 veya 60 MB artış | 0 sn | 0 sn |
| Saniyede 120 MB artış | 1 sn, 52 MB | 0 sn |
| Saniyede 180 MB artış | 4 sn, 148 MB | 1 sn, 38 MB |
| Windows 300 MB geri alırsa | 2 sn, 128 MB | 2 sn, 128 MB |
| Windows 600 MB geri alırsa | 15 sn, 428 MB | 15 sn, 424 MB |

Kazanç yalnız hızlı artışta görünüyor. Windows belleği birden geri alırsa neredeyse fark yok: hedef alt sınırına dayanıyor.

## Zaten vardı
1 MB bloklar, küçük paylar, reddedilen dokuyu yeniden isteme, boş blokları geri verme, önemli dokulara öncelik, DLSS ve Ray Reconstruction için yer denetimi, sürücünün shader deposunu büyütme.

## Alınmadı
1. **Kare üretimi için ayrı pay:** Kare üretiminin belleği kullanılan toplamda zaten sayılıyor, doku hedefi ona göre iniyor. Ayrı pay aynı belleği iki kez ayırırdı.
2. **Alt sınırı düşürmek:** Windows belleği geri alınca işe yarardı ama dokular belirgin bozulur. Oyunda ölçmeden yapılmaz.
3. **Başlangıçtaki 832 MB hazırlık:** Yalnız 6 GB boş yer varken çalışıyor, küçük kartta zaten devre dışı.
4. **Native için "son oyunda VRAM" kutusu:** Native o özet satırını yazmıyor. Akıcılığa etkisi yok, sonraya kaldı.
