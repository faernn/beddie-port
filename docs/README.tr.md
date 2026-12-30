<p align="center"><img src="../.github/assets/banner.png" alt="Beddie: 6 ve 8 GB ekran kartları için"></p>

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

<p align="center"><img src="../.github/assets/beddie-2-launcher.png" width="860" alt="Beddie launcher ve dört modu"></p>

## Kurulum

1. **[Son sürümü indir](https://github.com/faernn/beddie-port/releases/latest)**, dosyanın adı `Beddie-win64.zip`.
2. Yeni bir klasöre çıkar. Mümkünse SSD kullan.
3. `beddie-launcher.exe` dosyasını aç, oyun klasörünü ve modunu seç, **Oyna**'ya bas.

D3D12 ve DLSS gibi eksik parçalar kendiliğinden iner.

> [!TIP]
> İlk kullanımda launcher'da **Takılmayı azaltmak için oyunu hazırla**'ya bas ve bitmesini bekle. İlk sefer uzun sürer, sonra kayıtlı kalır.

## Modunu seç

Launcher ekran kartını tanır ve sana uygun modu işaretler. İstediğin zaman değiştirebilirsin.

| Mod | Ne için | Hız | Görüntü |
| --- | --- | :---: | :---: |
| **Akıcı** | Kartı en az yorar. 6 GB için en iyi başlangıç. | ●●●●● | ●●○○○ |
| **Dengeli** | Hız ve görüntü dengeli. | ●●●●○ | ●●●○○ |
| **Net** | En net görüntü. Kartı daha çok yorar. | ●●●○○ | ●●●●○ |
| **Konsol** | PS5 Pro'ya yakın. 16 GB kartlar için. | ●○○○○ | ●●●●● |

## Neler var

|  |  |
| --- | --- |
| **Bellek koruması** | Ekran kartı belleğini ve RAM'i izler, sığmayacak işi erteler. |
| **Görüntü ölçekleme** | DLSS, FSR ve XeSS. |
| **Kare üretimi** | 2×, destekleyen kartlarda 4×'e kadar. |
| **HDR10** | HDR ekranlar için. Windows HDR açık olmalı. |
| **Ultrawide** | 21:9 ve 32:9. HUD ve menüler ekrana uyar. |
| **DualSense** | Uyarlanabilir tetikler ve ışık çubuğu. Titreşim USB ile. |
| **Oyun içi paneller** | **F10** ile oynarken ayar değiştirirsin. **F9** FPS'i ve belleği gösterir. |
| **Modlar ve kayıtlar** | Modları tek düğmeyle açarsın. Kayıtlarını yedekler, geri yüklersin. |
| **Güncelleme** | Launcher yeni sürümü kendisi indirip kurar. |
| **14 dil** | Launcher sisteminin dilini kullanır. |

**Deneysel native motor.** **Oyna**'nın yanındaki menüden **Native (deneysel)** seçersen oyun PC için yazılmış bir çiziciyle çalışır. İlk açılışta shader'lar yaklaşık 10 dakika, hazırlık da 30 dakikaya kadar sürer. Başlayamazsa klasik motor devralır.

## Sırada: 2.4

<p align="center"><img src="../.github/assets/launcher-2.4-preview.jpg" width="860" alt="Beddie 2.4 ile gelecek yeni launcher tasarımı"></p>

**2.4 test aşamasında, henüz yayımlanmadı.** Yeni launcher tasarımı ve işinin çoğunu sen oynamadan önce bitiren bir native motor geliyor. 6 GB'lık bir dizüstü kartındaki ilk sonuçlar:

|  | 2.3 | 2.4 test | 2.4 test, kare üretimi kapalı |
| --- | :---: | :---: | :---: |
| Gerçek FPS | 21,3 | **26,1** (+%23) | **30,6** |
| Dakikada donma | 25 | **10** | **7** |
| Ortalama kare süresi | 46,9 ms | **38,3 ms** | **32,7 ms** |

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB RAM, sürüm başına tek oturum. 2.3 klasik, 2.4 native motorla ölçüldü. İlk iki sütunda 2× kare üretimi açıktı, üretilen kareler sayılmadı. Son sütunda ayrıca XeSS kullanıldı. Yol ve donmaların sayılma şekli 2.3'ten farklı olabilir. Sayılar yön gösterir, söz değildir.</sub>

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

Yeni sürüm çıkınca launcher'daki menüde pembe bir nokta belirir. Önce kayıtların yedeklenir, ayarların da taşınır.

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
