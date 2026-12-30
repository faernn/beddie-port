# Xiaohu 4.1.2'den fikirler (6 ve 8 GB)

Bakılan: `larpxiaohu/xiaohu-launcher`, 29 Aralık 2026, sürüm 4.1.2. Kendi belgesine göre VIctory çatalı, bu yüzden **kod alınmadı**: yalnızca belgelerindeki özellik anlatımları okundu, uygun olanlar kendi kodumuz okunarak baştan yazıldı. Belgelerinde bu özelliklerin çoğu "oyunda henüz çalıştırılmadı" diye geçiyor; bizde de oyunda denenmedi.

## Eklendi (varsayılan kapalı)
| Sorun | Bizde ne vardı | Ne eklendi | Anahtar |
|---|---|---|---|
| Kart o an doluysa doku kaybediliyor, duvar kaba kalıyor | Bir kez soruluyor, sonra hiç | Doku yapan iş parçacığı en çok 315 ms içinde 6 kez daha sorar, kare ve okuma beklemez. O sırada yalnız saklanan dokular yer açar. Boşa çıkarsa 1 sn kimse beklemez | `LARP_BEDDIE_AGAIN` |
| Kart hedefin biraz üstündeyken saklanan dokuların tümü atılıyor, dönünce yeniden okunuyor | Fazlalık + pay kadar atılıyor | Bütçe aşılmadıkça yalnız pay kadar atılır | `LARP_BEDDIE_KEEP` |
| Yükleme ekranı saniyede yüzlerce kare çiziyor, doku basıncı kareyle saydığı için şaşırıp sonra 8 kat uzun bekliyor | Kare sayısı | En sık 8 ms'de bir adım. 125 FPS'e kadar oyunda fark yok | `LARP_BEDDIE_STEADY` |
| Az hızlı çekirdekli işlemcide (i5-13420H) oyunun bütün iş parçacıkları hızlı çekirdeklere sıkışıyor | Yalnız motorun arka plan işleri yavaş çekirdekte | Oyunun kendisinin düşük öncelik verdikleri yavaş çekirdekleri de kullanabilir | `LARP_BEDDIE_CORES` |
| Native: kart o an doluysa doku kalıcı olarak kayıp | Bir kez daha, hemen | İş sırada kalır, 1 sn boyunca 50 ms'de bir sorulur | `LARP_SMALL_AGAIN` |
| Native: Windows en yüksek bellek önceliğini vermezse blok en kolay atılanlardan oluyor | Sonuca bakılmıyordu | Reddedilirse bir altı istenir | yok, her zaman |

İlk dördünü `LARP_BEDDIE_NATIVE=1`, beşincisini `LARP_SMALL_CARD=1` da açar.

## Bizde zaten var
32 MB doku blokları, 8 GB'a sürücü shader alanı ayarı, çizim hedeflerine bellek önceliği, kare üretimine 512 MB pay, canlı akış bütçesi, yedek yükleme bloğu, dokuların önceden yapılması, küçük kart sınama kipi (`LARP_CARD_TEST_MB`), kaçan kareyi beklememe, yavaş kare günlüğü, 16 GB RAM'de küçük sıcak havuz, native'de saklanan dokulara 256 MB sınır.

## Alınmadı
- **Oyunun koduna yama (depolama sırası beklemesi):** adresleri onların çalışmasından almak gerekirdi.
- **İş (job) iş parçacıklarını yavaş çekirdeklere açmak:** kare en yavaş işi bekler, ölçmeden riskli.
- **Yalnız gereken GPU işaretini beklemek:** bizdeki bekleme bütün geç işleri topluyor. Yararlı olabilir, ama gönderim sırasına dokunuyor; ekran kartı olmadan sınanamaz.
- **Kare üretiminin kendiliğinden durup dönmesi:** bizde dolu kartta durdurulmuyor, geri getirecek bir şey yok.
- **Native'de sabit alanları küçültmek:** onların motorundaki alanlara ait, bizde aynı alanlar bulunamadı.
- **Sinir ağıyla giriş zamanlaması:** bellekle ilgisi yok; karede model çalıştırmak istenmemişti.
- **Yalnız ayar düşürmek (8 GB profili):** istenmemişti.
