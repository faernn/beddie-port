<p align="center"><img src=".github/assets/beddie-banner.png" alt="Beddie: 6 ve 8 GB ekran kartları için özel olarak hazırlandı / Specially made for 6 and 8 GB graphics cards"></p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases/latest"><img src=".github/assets/badges/release.svg" height="60" alt="Sürüm / Release · v2.3.0"></a>
  <a href="https://github.com/faernn/beddie-port/releases"><img src=".github/assets/badges/downloads.svg" height="60" alt="İndirme / Downloads · 4.3K"></a>
  <a href="LICENSE"><img src=".github/assets/badges/license.svg" height="60" alt="Lisans / License · GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases"><b>⬇ Beddie 2.3.0 İndir / Download / Baixar</b></a>
  &nbsp;·&nbsp; <a href="#-türkçe">🇹🇷 Türkçe</a> &nbsp;·&nbsp; <a href="#-english">🇬🇧 English</a> &nbsp;·&nbsp; <a href="#-português-do-brasil">🇧🇷 Português</a></p>

<p align="center">
  <a href="https://fluxer.gg/yPhZRkvX"><img src=".github/assets/buttons/fluxer.svg" height="60" alt="Fluxer · Topluluğa katıl / Join"></a>
  <a href="https://x.com/beddieport"><img src=".github/assets/buttons/x.svg" height="60" alt="X · @beddieport · Resmi hesap / Official"></a>
</p>

---

## 🇹🇷 Türkçe

**Beddie**, [VODKA](https://github.com/skuza-oss/vodka) 0.9.2 tabanlı bir Windows D3D12 uyumluluk katmanı ve launcher'dır. Tek bir hedefi var: **6 ve 8 GB ekran kartlarında oyunu olabildiğince akıcı oynatmak.** Ekran kartını, işlemcini ve ekranını tanır, sana uygun ayarları kendisi seçer. Oyunu kendi kopyanla çalıştırır.

### Kurulum

1. **[Beddie 2.3.0'yi indir](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip)** (`Beddie-win64.zip`). VODKA'nın kurulu olması gerekmez.
2. ZIP'i SSD'de yeni bir klasöre çıkar.
3. `beddie-launcher.exe` dosyasını aç, oyun klasörünü seç, görünümünü seç ve **Oyna**'ya bas. Eksik bileşenler (D3D12, DLSS) kendiliğinden iner.

### Beddie 2.3.0 çıktı

<p align="center"><img src=".github/assets/beddie-2-launcher.png" width="860" alt="Beddie 2.3.0 launcher"></p>

> **[2.3'ü indir](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip).** 2.1 ve 2.0'dan geçenler güncellemeyi launcher'ın içinden alır; kayıtlar otomatik yedeklenir, ayarlar taşınır.

- **⭐ Native motor (deneysel):** Tequila'nın native PC motoru Beddie'de. Oyun artık PC için yazılmış bir çiziciyle oynayabilir; Xbox → PC çevirisi ortadan kalkar, işlemci rahatlar. Play menüsündeki ⌄ → **"Native (deneysel)"** ile başlar. İlk açılışta bir kez shader dönüştürme (~10 dk) + pipeline hazırlığı (~30 dk'ya dek) yapılır. Native başlamazsa klasik motor otomatik devralır — bir şey bozulmaz. (Kaynak: Tequila, Darner/Hustler — GPL-3.0)
- **🛡️ Residency rütbeleri:** render hedefleri HIGH, akan dokular LOW rütbede. Windows bellek isterken önce "zaten tekrar yüklenecek" dokuyu indirir — oyundaki görüntü yerinde kalır, yanlış doku inmez. (`LARP_RESIDENCY_STREAMED_LOW=0` kapatır; fikir: Darner)
- **🛡️ Derleme öncesi commit kontrolü:** ekran kartının shader derlemesi RAM'i tüketince oyun "ptxas fatal" diye ölüyordu. Artık her derlemeden önce PC'nin kalan belleği bakılır: yer yoksa derleme ertelenir ve sonra güvenle yapılır; RAM daraldıkça derlemeler tek tek başlar. (`LARP_COMPILE_MEMORY=0` kapatır; kaynak: Darner memguard)
- **🔧 İnceleme düzeltmesi:** RAM baskısında oyunun beklediği iş parçacığının derleme bekleme payı 1000 ms'den 200 ms'ye indi — topluluk incelemesi yakaladı, 2881 test yeşil.
- **🧪 Doku önbelleği (kapalı gelir):** akış dokularının çevrilmiş hâli diske yazılıp sonraki açılışlarda tek kopyayla yüklenir. Kod incelemesi varsayılanı kapattı: bugünkü anahtarı çevirmenin kendisinden pahalı. Denemek: `LARP_PREPARED_TEXTURES=1`. 2.3'te akıllı anahtarla geri gelir.
- **Güncelleme launcher'ın içinden:** 2.1 ve 2.0'dan doğrudan bu sürüme güncellenir; kayıtlar otomatik yedeklenir, ayarlar taşınır.

<details>
<summary><b>2.1'de neler vardı</b> (açmak için tıkla)</summary>

<br>

- **Bellek dengesi:** yedek heap kuralı (tek yedeğin kur/yık döngüsü biter), RAM-kısa baskısında kartın büyümesi donmaz, kategori hedefi kartın boş belleğini izler (deneysel) — Clancy ve vcrr'nin fikirleriyle.
- **İnceleme düzeltmeleri:** ertelenen shader derlemesi kuyruğa geri girer, doku önbelleği kapalıyken tamamen uyur, yükleme ekranı present'ı ~125 ile sınırlı, derleyici iş parçacıkları E-çekirdeklere sabitlenebilir.
- **vodka-continued'dan 23 yama** (ClemEsBot1, Ibn_batutta): bellek serisi (boş title sayfaları RAM'den çıkar, upload arena'ları geri verilir, 12 GB render hedefi paylaşımı), takılma serisi (bir karenin shader beklemeleri tek saniyede toplanır, vazgeçilmiş shader her kareyi bekletmez, hazır dokular önce), DLSS FG çökme düzeltmesi.
- **F9/F10 mor tema + gün batımı:** gece moru zemin, pembe-mor-turuncu degrade başlık bandı ve grafik; mor tema launcher'dan bağımsız (`LARP_OVERLAY_THEME` ile değiştirilebilir).
- **F10 yenilikleri:** Match screen refresh, Ray tracing detail, Keep overlays out of the game; Perf Alerts varsayılan kapalı.
- **Ölçüm (2.0 → 2.1):** takılmalar oturum başına **−%51**, büyük takılmalar **−%36**, VRAM medyan kullanım **−%4**, en kötü p95 ani **−%20** — 40 FPS istikrarı aynen korundu (RTX 4050 6 GB, i5-13420H).

</details>

<details>
<summary><b>2.0'da neler vardı</b> (açmak için tıkla)</summary>

<br>

![Beddie 2.0 launcher](.github/assets/beddie-2-launcher.png)

- **Yeni görünüm:** timsah logo ve neon tasarım. F9, F10 ve shader hazırlama ekranları da aynı renklerde.
- **Güncelleme launcher'ın içinden:** yeni sürüm çıkınca ☰ menüsünde pembe bir nokta belirir, oradan indirip kurarsın.
- **Grafik modlar yeniden ayarlandı:** VODKA kullanıcılarının 6, 8, 12 ve 16 GB kartlardaki paylaşımlarına göre. Kartlarda artık sadece modun ne işe yaradığı yazar.
- **Düzenli kare aralığı:** oyun FPS sınırının altında kalınca bir kısa bir uzun kare gelmez; FPS sınırı daha hassas bir zamanlayıcıyla tutulur (VODKA 0.9.0). F10'dan açılıp kapanır.
- **İşlemci yükü için:** Intel işlemcilerde oyunun bir konsol komutu (`insertq`) artık her çalıştığında hata yakalanarak değil, doğrudan çalışır. Çizim listelerini oyunun kendi iş parçacıkları çevirir. P ve E çekirdekli işlemcilerde E çekirdekleri de kullanılır.
- **Bellek için:** 8 GB kartlarda VRAM bütçesi kendiliğinden 6400 MB'a tutulur. Kare oluşturma kapanınca DLSS-G'nin belleği geri verilir. RAM azken açılışta NVIDIA sürücü önbelleği zorla belleğe alınmaz.
- **Overlay'leri oyuna sokma (isteğe bağlı):** Steam, Discord, NVIDIA, AMD, Epic, EA ve Overwolf overlay'leri oyuna yüklenmez; programlar çalışmaya devam eder.
- **Windows Defender:** Sistem sekmesinden tek tıkla oyun klasörünü taramadan çıkarır, "Geri al" ile eski haline döner.
- **Fare:** bir overlay fareyi kısa süre alınca nişanın kesik kesik kalması düzeldi.
- **F9 göstergesi:** her şey yolundaysa beyaz, yüksekse sarı, doluysa pembe; sağ üstte kare süresi (ms).

Her değişiklik tek bir ayarla kapatılabilir: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

</details>

### Gereksinimler

| | |
| --- | --- |
| Sistem | Windows 10 veya 11 x64, AVX2 destekli işlemci |
| Ekran kartı | NVIDIA GeForce RTX (AMD RDNA 2 ve üstü deneysel) |
| Bellek | 16 GB RAM ve SSD önerilir |
| Oyun | Sana ait bir kopya |

**Bu depo oyun dosyası, oyun kodu, kayıt veya NVIDIA/Microsoft dosyası içermez.** Oyun dosyasının nereden bulunacağına dair sorular yanıtlanmaz.

### Teşekkürler

**Beddie:** [bedirhanglr](https://github.com/faernn).

Beddie, [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) üzerine kuruludur ve GPL-3.0 ile dağıtılır. Fikirleri ve kodları için: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila) ve [Darner](https://git.gtahub.st/TrustNo1/Darner) (native motorun fikir ve kodu), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq ve @h4nkick. Hangi değişikliğin nereden geldiği [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md) dosyasında yazar.

### Derleme

Hazır sürüm: [Beddie 2.3.0](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip). Kendin derlemek için Rust (MSVC), LLVM, Windows SDK, Node ve pnpm gerekir; adımlar [VODKA README](UPSTREAM-README.md#build-from-source) dosyasında.

---

## 🇬🇧 English

**Beddie** is a Windows D3D12 compatibility layer and launcher built on [VODKA](https://github.com/skuza-oss/vodka) 0.9.2. It has one goal: **to run the game as smoothly as possible on 6 and 8 GB graphics cards.** It reads your graphics card, processor and screen, and picks the settings that suit them. It runs the game from your own copy.

### Setup

1. **[Download Beddie 2.3.0](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip)** (`Beddie-win64.zip`). VODKA does not need to be installed.
2. Extract the ZIP to a new folder on an SSD.
3. Open `beddie-launcher.exe`, choose your game folder, pick a look and press **Play**. Missing components (D3D12, DLSS) are downloaded for you.

### Beddie 2.3.0 is out

<p align="center"><img src=".github/assets/beddie-2-launcher-en.png" width="860" alt="Beddie 2.3.0 launcher"></p>

> **[Download 2.3](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip).** Coming from 2.1 or 2.0, the update arrives inside the launcher; saves are backed up first and settings carry over.

- **⭐ The experimental native engine:** Tequila's native PC engine is in Beddie. The game can now run on a renderer written for the PC — the Xbox → PC translation is gone, and the processor breathes. Play menu ⌄ → **"Native (experimental)"**. The first start does a one-time shader conversion (~10 min) and pipeline preparation (up to ~30 min). If native cannot start, the classic engine takes over automatically — nothing breaks. (Source: Tequila, Darner/Hustler — GPL-3.0)
- **🛡️ Residency ranks:** render targets ride HIGH, streamed textures ride LOW. When Windows wants memory it evicts the "reloaded anyway" texture first — the picture you see stays, and the wrong texture no longer leaves. (`LARP_RESIDENCY_STREAMED_LOW=0` turns it off; idea: Darner)
- **🛡️ A commit check before every compile:** the GPU's shader compiler exhausting RAM used to kill the game with "ptxas fatal". The PC's remaining commit is checked before every compile now: without room the compile is put off and made later, and under low RAM compiles start one at a time. (`LARP_COMPILE_MEMORY=0` turns it off; Darner's memguard)
- **🔧 A review fix:** under RAM pressure, the title-waiting thread's compile patience went from 1000 ms to 200 ms — the community review caught it, 2881 tests green.
- **🧪 The texture cache (ships off):** the streamed textures' detiled pictures are kept on disk, and later starts load them with one copy. The review shipped it off: today's key costs more than the detile itself. To try: `LARP_PREPARED_TEXTURES=1`. It returns in 2.3 with a smart key.
- **Updates from inside the launcher:** 2.1 and 2.0 install straight to this one; saves are backed up first and settings carry over.

<details>
<summary><b>What was in 2.1</b> (click to open)</summary>

<br>

- **Memory balance:** the spare-heap rule (the make/give-back churn ends), a short-RAM squeeze no longer freezes the card's growth, the category target follows the card's real free memory (experimental) — ideas from Clancy and vcrr.
- **Review fixes:** a compile the memory guard defers goes back in the queue, the texture cache sleeps fully when off, loading screens present at ~125, and the driver's compiler threads can pin to the efficiency cores.
- **23 patches from vodka-continued** (ClemEsBot1, Ibn_batutta): memory series (empty title pages leave RAM when it is short, upload arenas are given back, 12 GB render-target sharing), hitch series (a frame's shader waits share one second, a given-up shader no longer holds every frame, ready textures first), and the DLSS FG crash fix.
- **F9/F10 in purple with a sunset:** night-purple ground, a pink-purple-orange gradient header band and graph; the panel theme is independent of the launcher's (`LARP_OVERLAY_THEME`).
- **New in F10:** Match screen refresh, Ray tracing detail, Keep overlays out of the game; Perf Alerts default off.
- **Measured (2.0 → 2.1):** hitches per session **−51%**, big hitches **−36%**, median VRAM **−4%**, the worst p95 spike **−20%** — the 40 FPS stability untouched (RTX 4050 6 GB, i5-13420H).

</details>

<details>
<summary><b>What was in 2.0</b> (click to open)</summary>

<br>

![Beddie 2.0 launcher](.github/assets/beddie-2-launcher-en.png)

- **A new look:** the crocodile logo and a neon design. The F9, F10 and shader preparation screens use the same colours.
- **Updates from inside the launcher:** when a new version is out, a pink dot appears on the ☰ menu, and you download and install it from there.
- **Graphics looks retuned:** after what VODKA players reported on 6, 8, 12 and 16 GB cards. The cards now only say what each look is for.
- **Smooth frame pacing:** when the game runs below the frame rate limit, a short frame no longer follows a long one, and the limit is held by a finer timer (VODKA 0.9.0). Toggle it in F10.
- **For processor load:** on Intel processors, one of the game's console instructions (`insertq`) now runs directly instead of being caught as a fault every time. Draw lists are translated by the game's own threads. On processors with P and E cores, the E cores are used too.
- **For memory:** on 8 GB cards the VRAM budget is held to 6400 MB by default. DLSS-G's memory is given back when frame generation is turned off. When RAM is short, the NVIDIA driver cache is not forced into memory at start.
- **Keep overlays out of the game (optional):** Steam, Discord, NVIDIA, AMD, Epic, EA and Overwolf overlays are not loaded into the game; the programs keep running.
- **Windows Defender:** one click in the System tab leaves the game folder out of scans; "Undo" puts it back.
- **Mouse:** aiming no longer stays choppy after an overlay briefly takes the mouse.
- **F9 meters:** white when all is well, yellow when high, pink when full; frame time (ms) in the top right.

Each change can be turned off with a single setting: [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

</details>

### Requirements

| | |
| --- | --- |
| System | Windows 10 or 11 x64, AVX2-capable processor |
| Graphics card | NVIDIA GeForce RTX (AMD RDNA 2 and newer is experimental) |
| Memory | 16 GB of RAM and an SSD recommended |
| Game | Your own copy |

**This repository contains no game files, game code, saves or NVIDIA/Microsoft files.** Questions about where to find game files are not answered.

### Thanks

**Beddie:** [bedirhanglr](https://github.com/faernn).

Beddie is built on [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) and distributed under GPL-3.0. For their ideas and code: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila) and [Darner](https://git.gtahub.st/TrustNo1/Darner) (the native engine's ideas and code), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq and @h4nkick. Which change came from where is in [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

### Building

The ready-made release: [Beddie 2.3.0](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip). To build it yourself you need Rust (MSVC), LLVM, the Windows SDK, Node and pnpm; the steps are in the [VODKA README](UPSTREAM-README.md#build-from-source).

---

## 🇧🇷 Português do Brasil

**Beddie** é uma camada de compatibilidade D3D12 para Windows e um launcher construídos sobre o [VODKA](https://github.com/skuza-oss/vodka) 0.9.2. Tem um único objetivo: **rodar o jogo da forma mais fluida possível em placas de 6 e 8 GB.** Ele lê sua placa de vídeo, processador e tela, e escolhe as configurações certas para eles. Roda o jogo a partir da sua própria cópia.

### Instalação

1. **[Baixe o Beddie 2.3.0](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip)** (`Beddie-win64.zip`). Não precisa ter o VODKA instalado.
2. Extraia o ZIP numa pasta nova no SSD.
3. Abra o `beddie-launcher.exe`, escolha a pasta do jogo, escolha o visual e aperte **Play**. Os componentes que faltam (D3D12, DLSS) são baixados automaticamente.

### Beddie 2.3.0 saiu

<p align="center"><img src=".github/assets/beddie-2-launcher-en.png" width="860" alt="Beddie 2.3.0 launcher"></p>

> **[Baixe a 2.3](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip).** Quem vem da 2.1 ou da 2.0 recebe a atualização pelo próprio launcher; os saves são copiados antes e as configurações vêm junto.

- **⭐ O motor nativo (experimental):** o motor nativo de PC da Tequila agora está no Beddie. O jogo pode rodar com um renderizador escrito para o PC — a tradução Xbox → PC desaparece, e o processador respira. Menu Play ⌄ → **"Native (experimental)"**. A primeira abertura faz a conversão dos shaders (~10 min) e a preparação dos pipelines (até ~30 min), uma vez só. Se o nativo não iniciar, o motor clássico assume sozinho — nada quebra. (Fonte: Tequila, Darner/Hustler — GPL-3.0)
- **🛡️ Ranks de residency:** render targets em HIGH, texturas de streaming em LOW. Quando o Windows pede memória, ele descarrega primeiro a textura "que será recarregada de qualquer jeito" — a imagem do jogo fica no lugar. (`LARP_RESIDENCY_STREAMED_LOW=0` desliga; ideia: Darner)
- **🛡️ Verificação de commit antes de compilar:** o compilador de shaders da GPU esgotando a RAM derrubava o jogo com "ptxas fatal". Agora o commit restante do PC é verificado antes de cada compilação: sem espaço, ela é adiada e feita depois; com RAM baixa, as compilações começam uma por vez. (`LARP_COMPILE_MEMORY=0` desliga; memguard de Darner)
- **🔧 Correção da análise:** sob pressão de RAM, a espera do thread que o jogo aguarda caiu de 1000 ms para 200 ms — a análise da comunidade pegou, 2881 testes verdes.
- **🧪 O cache de texturas (vem desligado):** as texturas de streaming convertidas ficam guardadas no disco, e as aberturas seguintes carregam com uma única cópia. A análise de código deixou o padrão desligado: a chave de hoje custa mais que a própria conversão. Para testar: `LARP_PREPARED_TEXTURES=1`. Volta na 2.3 com uma chave inteligente.
- **Atualização pelo launcher:** da 2.1 e da 2.0 direto para esta; os saves são copiados antes e as configurações vêm junto.

<details>
<summary><b>O que vinha na 2.1</b> (clique para abrir)</summary>

<br>

- **O motor é o VODKA 0.9.2:** frame pacing refeito, suporte a DualSense, controles ao vivo do DLSS 5, sistema de orçamento/deficit de VRAM, WarmMode do cache de driver, script guard, overlay translúcido (40-100%) e perfis de mods (lado do motor).
- **23 patches do vodka-continued** (ClemEsBot1, Ibn_batutta): série de memória (páginas vazias saem da RAM, arenas de upload devolvidas, compartilhamento de render targets de 12 GB), série de travamentos (as esperas de shader de um quadro somam um segundo, shader abandonado não segura todo quadro, texturas prontas primeiro) e a correção da queda do DLSS FG.
- **F9/F10 roxo com pôr do sol:** fundo roxo-noite, faixa de título e gráfico com gradiente rosa-roxo-laranja; o tema dos painéis é independente do launcher (`LARP_OVERLAY_THEME`).
- **Novidades no F10:** Match screen refresh, Ray tracing detail, Keep overlays out of the game; Perf Alerts desligado por padrão.
- **Medido (2.0 → 2.1):** travamentos por sessão **−51%**, travamentos grandes **−36%**, VRAM mediana **−4%**, o pior pico p95 **−20%** — a estabilidade dos 40 FPS intocada (RTX 4050 6 GB, i5-13420H).

</details>

### Requisitos

| | |
| --- | --- |
| Sistema | Windows 10 ou 11 x64, processador com AVX2 |
| Placa de vídeo | NVIDIA GeForce RTX (AMD RDNA 2 ou mais nova é experimental) |
| Memória | 16 GB de RAM e SSD recomendados |
| Jogo | Sua própria cópia |

**Este repositório não contém arquivos do jogo, código do jogo, saves nem arquivos da NVIDIA/Microsoft.** Perguntas sobre onde encontrar os arquivos do jogo não são respondidas.

### Agradecimentos

**Beddie:** [bedirhanglr](https://github.com/faernn).

O Beddie é construído sobre o [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) e distribuído sob GPL-3.0. Pelas ideias e pelo código: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila) e [Darner](https://git.gtahub.st/TrustNo1/Darner) (as ideias e o código do motor nativo), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq e @h4nkick. De onde veio cada mudança está no [BEDDIE-CHANGES.md](BEDDIE-CHANGES.md).

### Compilar

O lançamento pronto: [Beddie 2.3.0](https://github.com/faernn/beddie-port/releases/download/v2.3.0/Beddie-win64.zip). Para compilar você mesmo precisa de Rust (MSVC), LLVM, Windows SDK, Node e pnpm; os passos estão no [README do VODKA](UPSTREAM-README.md#build-from-source).
