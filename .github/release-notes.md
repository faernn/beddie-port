**Beddie 2.5: smoother play on 6 and 8 GB cards, and settings chosen for your PC**

**Download `Beddie-win64.zip` below**, extract it into an empty folder and open `beddie-launcher.exe`. Already using Beddie? The launcher offers the update by itself.

![Beddie 2.5 against 2.4.1](https://raw.githubusercontent.com/faernn/beddie-port/@TAG@/.github/assets/results-2.5-en.png)

One-minute PortWatch route, one run of each version: RTX 4050 Laptop 6 GB, 1080p, DLSS Quality, native engine, frame generation off. The night lights of the scene differed between the two runs, so part of the gain may come from that. Your results may vary.

![Beddie 2.5 launcher](https://raw.githubusercontent.com/faernn/beddie-port/@TAG@/.github/assets/launcher-2.5-preview.jpg)

## 🇬🇧 English

- **Native engine, 6/8 GB mode:** textures stay sharp while you drive fast, new objects hold a frame up for 8 ms at most while their shaders are prepared, and pictures not used for long move to RAM when the card fills up
- **Settings chosen for your PC:** a new box on the Play page shows what suits your card, VRAM, RAM and processor. **After updating, open it once and press Apply recommended**: this also turns the 6/8 GB mode on if your card has less than 10 GB. It replaces your graphics settings; to keep them, turn on only the mode under Settings > Quality & World
- **New experimental switches, off by default:** a mode for 12 GB and larger cards, Clean picture (no vignette, lens flare or depth of field) and Processor boost, which brought no gain in our first test
- **Classic engine:** the card modes and Clean picture are here too (experimental), and there is a fix for square blocks in the sky when the vignette is off
- **Compatibility:** Native no longer overlooks the `nvapi_cvv` setting, which sent an RTX 3080 to the classic engine. It can now also ask Windows 10 and Windows 11 before 24H2 for what it needs. If it still names Resizable BAR, check the BIOS and turn on Developer Mode in Windows
- **Beddie Portwatch:** now on the Play page. Tests from your card help Beddie
- The files are not signed, so Windows may show a warning. [Report a problem](https://github.com/faernn/beddie-port/issues)

## 🇹🇷 Türkçe

- **Native motor, 6/8 GB modu:** hızlı sürüşte dokular bozulmuyor, yeni nesneler shader'ları hazırlanırken bir kareyi en çok 8 ms bekletiyor, kart dolunca uzun süredir kullanılmayan resimler RAM'e taşınıyor
- **Bilgisayarın için seçilen ayarlar:** Oyna sayfasındaki yeni kutu kartına, VRAM'e, RAM'e ve işlemcine uygun ayarları gösterir. **Güncelledikten sonra bir kez aç ve Önerilenleri uygula'ya bas**: kartın 10 GB'tan küçükse 6/8 GB modunu da açar. Grafik ayarlarını değiştirir; kendi ayarların kalsın istersen yalnız modu Ayarlar > Kalite ve oyun dünyası'ndan aç
- **Yeni deneysel anahtarlar, kapalı gelir:** 12 GB ve üstü kartlar için mod, Temiz görüntü (kenar kararması, mercek parlaması ve odak bulanıklığı olmadan) ve ilk denememizde kazanç getirmeyen İşlemci hızlandırma
- **Klasik motor:** ekran kartı modları ve Temiz görüntü burada da var (deneysel). Kenar kararması kapalıyken gökyüzünde çıkan kare bloklar için düzeltme
- **Uyumluluk:** Native, `nvapi_cvv` ayarını artık görüyor; bir RTX 3080 bu yüzden klasik motora düşüyordu. Windows 10'dan ve 24H2 öncesi Windows 11'den gerekeni de artık isteyebiliyor. Yine Resizable BAR yazıyorsa BIOS'a bak ve Windows'ta Geliştirici Modu'nu aç
- **Beddie Portwatch:** artık Oyna sayfasında. Kartından gelen testler Beddie'ye yardım eder
- Dosyalar imzalı değil, Windows uyarı gösterebilir. [Sorun bildir](https://github.com/faernn/beddie-port/issues)

## 🇧🇷 Português

- **Motor nativo, modo 6/8 GB:** as texturas continuam nítidas em alta velocidade, objetos novos seguram um quadro por no máximo 8 ms enquanto os shaders são preparados, e imagens sem uso há muito tempo vão para a RAM quando a placa enche
- **Ajustes escolhidos para o seu PC:** um novo quadro na página Jogar mostra o que combina com sua placa, VRAM, RAM e processador. **Depois de atualizar, abra uma vez e aperte Aplicar recomendações**: isso também liga o modo de 6/8 GB se a placa tiver menos de 10 GB. Isso troca suas configurações gráficas; para mantê-las, ligue só o modo em Configurações > Qualidade e mundo
- **Novas opções experimentais, desligadas por padrão:** um modo para placas de 12 GB ou mais, Imagem limpa (sem vinheta, reflexo de lente nem profundidade de campo) e Aceleração do processador, que não trouxe ganho no nosso primeiro teste
- **Motor clássico:** os modos de placa e a Imagem limpa também estão aqui (experimental), e há uma correção para os blocos quadrados no céu quando a vinheta está desligada
- **Compatibilidade:** o Native não ignora mais a opção `nvapi_cvv`, o que mandava uma RTX 3080 para o motor clássico. Agora também pode pedir ao Windows 10 e ao Windows 11 anterior ao 24H2 o que precisa. Se ainda aparecer Resizable BAR, verifique a BIOS e ative o Modo de Desenvolvedor no Windows
- **Beddie Portwatch:** agora na página Jogar. Testes da sua placa ajudam o Beddie
- Os arquivos não são assinados, então o Windows pode mostrar um aviso. [Relatar um problema](https://github.com/faernn/beddie-port/issues)

---

GPL-3.0. The source of this release is the tag `@TAG@`. It contains no game files.
