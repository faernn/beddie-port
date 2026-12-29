Beddie 2.3.0 - bellek dengesi, inceleme düzeltmeleri, siyah F9/F10

2.2'nin koruma hattı sürüyor: donma ve çıkma yerine erteleme ve rütbe. Bu sürümün kazançları topluluk incelemesinin bulgularından ve Clancy ile vcrr'nin fikirlerinden geldi; 40 FPS'in ve 2.1'in kazanılları aynen korunur.

Bellek (2.2.4'ten yeni): 1 GB'tan büyük ayırtmalarda iki yedek heap tutulur, tek yedeğin kur/yık döngüsünün harcadığı bant genişliği biter (kaynak: Clancy 3.1.1); akışın kategori hedefi kartın gerçek boş belleğini izler, 384 MB rezervle kademeli iner, boşalınca geri açar (deneysel, kapalı gelir: LARP_STREAM_STANDING=1; kaynak: vcrr); yükleme ekranlarında present çağrıları ~125 ile sınırlı; sürücünün shader derleyici iş parçacıkları E-çekirdeklere sabitlenebilir (LARP_PIN_NV_COMPILER=1); büyük kartlı sınayıcılar 6/8 GB davranışını dener (LARP_CARD_TEST_MB=6144; kaynak: xiaohu-launcher'ın kart katmanları, kod baştan).

İnceleme düzeltmeleri: bellek korumasının ertelediği shader derlemesi kuyruğa geri girer, eksik program bırakılmaz; kapalıyken doku önbelleği tamamen uyur, hat ayarı yapmaz.

Görsel: F9/F10 artık saf siyah, saydam olmayan paneller - beyaz "Beddie" yazısı, 2 piksel gradyan çizgi ve beyaz değerler (eski mor görünüm: LARP_OVERLAY_THEME=mor); 2.1'den taşınan başlık şeridinin genişlik hatası düzeltildi; yeni kare ikon (gradyan zemin üzerinde timsah, 16-256 px); launcher'ın Play sekmesinde Fluxer düğmesi; hazırlık log'unda 10 saniyelik işlemci/bellek satırı.

Native (deneysel): Tequila hattı çalışır durumda; eksik D3D12 bileşeni (Agility 1.620) launcher tarafından kendiliğinden iner. İlk açılışta bir kez shader dönüştürme + pipeline hazırlığı (~30 dk'ya dek, devam edilebilir), sonraki açılışlar çok kısa. Native başlamazsa klasik motor otomatik devralır - bir şey bozulmaz. Bloody denemesi geri alındı; 2.4'te Radicle kaynağından tekrar bakılır.

Ölçüm (gerçek oyuncu, RTX 4050 6 GB, sıcak oturum, 2.2.4 → 2.3.0): hitch/dk 65 → 25 (−%62), FPS 19,5 → 21,3 (+%9), 1% low kare süresi 42,6 → 36,3 ms (−%15).

Yayın paketi: Beddie-win64.zip (36,6 MB)
SHA-256: 7c57c3f4cd8873935042f93e1c9645e06fce672c9c7d34bf48a0f413eeb3f01f
