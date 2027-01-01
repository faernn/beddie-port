<p align="center"><img src="../.github/assets/beddie-sunset-banner.png" alt="Beddie: 6 ve 8 GB ekran kartları için"></p>

<p align="center"><a href="../README.md">English</a> &nbsp;·&nbsp; <b>Türkçe</b> &nbsp;·&nbsp; <a href="../docs/README.pt-BR.md">Português</a></p>

<p align="center">Oyunu <b>kendi kopyandan</b> çalıştıran Windows launcher'ı ve uyumluluk katmanı.<br><b>6 ve 8 GB</b> ekran kartları için ayarlandı.</p>

<p align="center"><a href="https://github.com/faernn/beddie-port/releases/latest"><img src="../.github/assets/download-tr.png" height="58" alt="Beddie'yi Windows için indir"></a></p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases/latest"><img src="https://img.shields.io/github/v/release/faernn/beddie-port?color=9926fc&labelColor=150d1c&style=for-the-badge&label=s%C3%BCr%C3%BCm" alt="sürüm"></a>
  <a href="https://github.com/faernn/beddie-port/releases"><img src="https://img.shields.io/github/downloads/faernn/beddie-port/total?color=fc3c99&labelColor=150d1c&style=for-the-badge&label=indirme" alt="indirme"></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/lisans-GPL--3.0-fd9e3d?labelColor=150d1c&style=for-the-badge" alt="lisans: GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://fluxer.gg/yPhZRkvX"><img src="../.github/assets/buttons/fluxer.svg" height="52" alt="Fluxer'da topluluğa katıl"></a>
  <a href="https://x.com/beddieport"><img src="../.github/assets/buttons/x.svg" height="52" alt="X'te @beddieport, resmî hesap"></a>
</p>

## 2.5 ile gelenler

**6 ve 8 GB kartlarda native motorla daha akıcı oyun.** Aynı bir dakikalık kamera rotası, 6 GB'lık bir dizüstü kartında Beddie Portwatch ile kaydedildi:

<p align="center"><img src="../.github/assets/results-2.5-tr.png" width="860" alt="Beddie 2.5 ve 2.4.1. Ortalama FPS 25,1'den 30,6'ya, %1 en düşük 16,4'ten 21,9'a, bir dakikada 50 ms'den uzun kare 576'dan 0'a"></p>

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB RAM, 1080p, DLSS Kalite, native motor, kare üretimi kapalı. Her sürümle bir kayıt alındı ve sahnenin gece ışıkları ikisinde farklıydı, farkın bir kısmı bundan gelebilir. Sende sonuç değişebilir.</sub>

- **Hızlı sürüşte daha az bekleme.** Karttaki dokular sen hızlı sürerken bozulmaz, yenilerini daha çok yardımcı okur.
- **Daha az takılma.** Yeni nesneler, shader'ları hazırlanırken bir kareyi en çok 8 ms bekletir.
- **Gerektiğinde yer açan bellek.** Kart dolunca oyunun uzun süredir kullanmadığı resimler RAM'e taşınır, gerekince geri gelir.
- **Bilgisayarın için seçilen ayarlar.** Launcher kartına, VRAM'e, RAM'e ve işlemcine bakar, uygun ayarları gösterir ve tek düğmeyle uygular.

<p align="center"><img src="../.github/assets/launcher-2.5-settings.jpg" width="860" alt="Beddie 2.5'in 6 GB'lık RTX 4050 Laptop için seçtiği ayarlar"></p>

## Kurulum

1. **[Son sürümü indir](https://github.com/faernn/beddie-port/releases/latest)**, dosyanın adı `Beddie-win64.zip`.
2. Yeni bir klasöre çıkar. Mümkünse SSD kullan.
3. `beddie-launcher.exe` dosyasını aç ve oyun klasörünü seç.
4. **Bilgisayarın için seçilen ayarlar**'ı aç, varsa **Önerilenleri uygula**'ya bas, sonra **Oyna**'ya bas.

D3D12 ve DLSS gibi eksik parçalar kendiliğinden iner.

> [!TIP]
> İlk kullanımda launcher'da **Takılmayı azaltmak için oyunu hazırla**'ya bas ve bitmesini bekle. İlk sefer uzun sürer, sonra kayıtlı kalır.

## İki motor

|  | Klasik | Native (deneysel) |
| --- | --- | --- |
| **Nedir** | Beddie'nin kendiliğinden açtığı motor. | PC için yazılmış bir çizici. Yukarıdaki sonuçlar bununla alındı. |
| **Nasıl başlar** | **Oyna**'ya bas. | **Oyna**'nın yanındaki menüden **Native (deneysel)** seç. |
| **İlk açılış** | Shader'ları hazırlar. | Shader'lar yaklaşık 10 dakika, hazırlık da 30 dakikaya kadar sürer. |
| **Ne ister** | Aşağıdaki gereksinimler. | Resizable BAR açık olmalı. Windows 10 ve 24H2 öncesi Windows 11'de Geliştirici Modu da gerekebilir. |

Native başlayamazsa klasik motor devralır.

## Modunu seç

Launcher kartına uygun modu işaretler. İstediğin zaman değiştirebilirsin. Dokular dördünde de tam ayrıntıda kalır.

| Mod | Ne için | Hız | Görüntü |
| --- | --- | :---: | :---: |
| **Akıcı** | Kartı en az yorar. 6 GB için en iyi başlangıç. | ●●●●● | ●●○○○ |
| **Dengeli** | Hız ve görüntü dengeli. | ●●●●○ | ●●●○○ |
| **Net** | En net görüntü. Kartı daha çok yorar. | ●●●○○ | ●●●●○ |
| **Konsol** | PS5 Pro'ya yakın. 16 GB kartlar için. | ●○○○○ | ●●●●● |

**Deneysel anahtarlar**, **Ayarlar > Kalite ve oyun dünyası** içinde:

| Anahtar | Ne yapar |
| --- | --- |
| **6/8 GB ekran kartı modu** | Yukarıda anlatılan bellek ve doku işleri. 10 GB'tan küçük kartlarda yeni kurulumda açık gelir. |
| **12 GB ve üstü ekran kartı modu** | 16 GB ve üstü kartlarda daha büyük doku havuzu, PS5 Pro'ya daha yakın bir Konsol modu. Kapalı gelir. |
| **Temiz görüntü** | Kenar kararmasını, mercek parlamasını ve odak bulanıklığını kaldırır. Kapalı gelir. |
| **İşlemci hızlandırma** | Native motorun işini daha çok iş parçacığına böler. İlk denememizde kazanç getirmedi. Kapalı gelir. |

## Neler var

|  |  |
| --- | --- |
| **Görüntü ölçekleme** | DLSS, FSR ve XeSS. |
| **Kare üretimi** | 2×, destekleyen kartlarda 4×'e kadar. |
| **HDR10** | HDR ekranlar için. Windows HDR açık olmalı. |
| **Ultrawide** | 21:9 ve 32:9. HUD ve menüler ekrana uyar. |
| **DualSense** | Uyarlanabilir tetikler ve ışık çubuğu. Titreşim USB ile. |
| **Oyun içi paneller** | **F10** ile oynarken ayar değiştirirsin. **F9** FPS'i ve belleği gösterir. |
| **Modlar ve kayıtlar** | Modları tek düğmeyle açarsın. Kayıtlarını yedekler, geri yüklersin. |
| **Güncelleme** | Launcher yeni sürümü kendisi indirip kurar. |
| **14 dil** | Launcher sisteminin dilini kullanır. |

<p align="center"><img src="../.github/assets/launcher-2.5-preview.jpg" width="860" alt="Beddie 2.5 launcher'ının Oyna sayfası"></p>

## Bir testle Beddie'ye destek ol

Launcher'daki **Beddie Portwatch**, [PortWatch](https://portwatch-vi.xyz/lab/)'ın istediği test kaydını alır. Kamera rotayı kendi gezer. Beddie bir ZIP hazırlar ve hiçbir şey göndermez: dosyayı sayfada sen seçersin, oraya gönderilen dosyalar herkese açıktır. Farklı kartlardan gelen testler Beddie'nin onlarda nasıl çalıştığını gösterir.

## Gereksinimler

|  |  |
| --- | --- |
| **Sistem** | 64 bit Windows 10 veya 11 ve AVX2 destekli işlemci |
| **Ekran kartı** | NVIDIA GeForce RTX. AMD RDNA 2 ve üstü deneysel |
| **Bellek** | 16 GB RAM önerilir |
| **Disk** | SSD önerilir |
| **Oyun** | Sana ait bir kopya |

**Bu depo oyun dosyası, oyun kodu, kayıt, NVIDIA veya Microsoft dosyası içermez.** Oyun dosyalarının nereden bulunacağına dair sorular yanıtlanmaz.

## Sorular

<details>
<summary><b>İlk dakikalarda takılıyor, normal mi?</b></summary>

<br>

Evet. Oyun yeni shader'larla karşılaşır ve bilgisayarın onları hazırlar. Launcher'daki **Takılmayı azaltmak için oyunu hazırla** bunun çoğunu sen oynamadan önce yapar.

</details>

<details>
<summary><b>Nasıl güncellerim?</b></summary>

<br>

Yeni sürüm çıkınca launcher'daki menüde pembe bir nokta belirir. Önce kayıtların yedeklenir, ayarların da taşınır. 2.5'e geçince bir kez **Bilgisayarın için seçilen ayarlar**'ı açıp **Önerilenleri uygula**'ya bas: kartın için gerekiyorsa 6/8 GB modunu da açar. Grafik ayarlarını değiştirir. Kendi ayarların kalsın istersen yalnız modu **Ayarlar > Kalite ve oyun dünyası**'ndan aç.

</details>

<details>
<summary><b>Native, kartımın veya Resizable BAR'ın yetmediğini söylüyor</b></summary>

<br>

BIOS'ta Resizable BAR'ı aç. Windows 10'da veya 24H2 öncesi Windows 11'de, Windows ayarlarından Geliştirici Modu'nu da aç. Native yine başlayamazsa yerine klasik motor açılır.

</details>

<details>
<summary><b>Açılmıyor veya kapanıyor, ne yapayım?</b></summary>

<br>

Launcher'ın **Sistem** sayfasındaki önerileri uygula. Düzelmezse [sorun bildir](https://github.com/faernn/beddie-port/issues) ve **Günlük klasörünü aç** ile açılan dosyaları ekle. Göndermeden önce dosyalara göz at, içlerinde bilgisayarındaki klasör adları olabilir.

</details>

<details>
<summary><b>Bir değişikliği kapatabilir miyim?</b></summary>

<br>

Evet. Beddie'nin kendi değişikliklerinin çoğunun bir anahtarı var, aşağıdaki değişiklik listesinde yazar.

</details>

## Daha fazlası

- [Bütün sürümler](https://github.com/faernn/beddie-port/releases) ve [değişiklik günlüğü](../CHANGELOG.md)
- [Beddie neyi değiştiriyor, nereden geldi, nasıl kapatılır](../BEDDIE-CHANGES.md)
- [Kendin derle](../UPSTREAM-README.md#build-from-source): Rust (MSVC), LLVM, Windows SDK, Node ve pnpm
- [Katkıda bulun](../CONTRIBUTING.md)

## Teşekkürler

**Beddie**'yi [bedirhanglr](https://github.com/faernn) yapıyor. [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) üzerine kuruludur ve [GPL-3.0](../LICENSE) ile dağıtılır.

Fikirleri ve kodları için: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila), [Darner](https://git.gtahub.st/TrustNo1/Darner), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq ve @h4nkick. Hangi değişikliğin nereden geldiği [değişiklik listesinde](../BEDDIE-CHANGES.md) yazar.
