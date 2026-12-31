**Beddie 2.4.1: PortWatch tests from the launcher, and fixes for the native engine and FSR**

**Download `Beddie-win64.zip` below**, extract it into an empty folder and open `beddie-launcher.exe`. Already using Beddie? The launcher offers the update by itself.

![Beddie 2.4 launcher](https://raw.githubusercontent.com/faernn/beddie-port/@TAG@/.github/assets/launcher-2.4-preview.jpg)

## 🇬🇧 English

- **Beddie Portwatch (experimental):** a new button records the test that PortWatch asks for. Choose Classic or Native, and the camera flies the route by itself. The panel in the game shows about how long it still takes. Beddie makes a ZIP and sends nothing: you choose the file on the page yourself, and files sent there are public
- **Native engine:** it no longer turns away capable cards, such as an RTX 3080, with "lacks shader model 6.6, enhanced barriers". This was most likely on Windows 10. If only Resizable BAR is still named, check that it is on in the BIOS
- **Classic engine:** a fix for the crash with FSR frame generation when the game world loads (`DXGI_ERROR_ACCESS_DENIED`)
- **Logs:** the native engine now writes `beddie-native.log` into the launcher's log folder
- The files are not signed, so Windows may show a warning. [Report a problem](https://github.com/faernn/beddie-port/issues)

## 🇹🇷 Türkçe

- **Beddie Portwatch (deneysel):** yeni düğme, PortWatch'ın istediği test kaydını alır. Klasik veya Native seçersin, kamera rotayı kendi gezer. Oyundaki panel yaklaşık kalan süreyi gösterir. Beddie bir ZIP hazırlar ve hiçbir şey göndermez: dosyayı sayfada sen seçersin, oraya gönderilen dosyalar herkese açıktır
- **Native motor:** RTX 3080 gibi yeterli kartları "lacks shader model 6.6, enhanced barriers" diye geri çevirmiyor. Bu daha çok Windows 10'da görülüyordu. Yalnız Resizable BAR yazıyorsa BIOS'ta açık olduğunu kontrol et
- **Klasik motor:** FSR kare üretimi açıkken oyun dünyası yüklenince olan çökme (`DXGI_ERROR_ACCESS_DENIED`) için düzeltme
- **Günlükler:** native motor artık `beddie-native.log` dosyasını launcher'ın günlük klasörüne yazıyor
- Dosyalar imzalı değil, Windows uyarı gösterebilir. [Sorun bildir](https://github.com/faernn/beddie-port/issues)

## 🇧🇷 Português

- **Beddie Portwatch (experimental):** um novo botão grava o teste que o PortWatch pede. Escolha Clássico ou Native, e a câmera percorre a rota sozinha. O painel no jogo mostra aproximadamente quanto tempo falta. O Beddie cria um ZIP e não envia nada: você mesmo escolhe o arquivo na página, e os arquivos enviados são públicos
- **Motor nativo:** não recusa mais placas compatíveis, como a RTX 3080, com "lacks shader model 6.6, enhanced barriers". Isso acontecia principalmente no Windows 10. Se aparecer apenas Resizable BAR, verifique se está ativado na BIOS
- **Motor clássico:** correção para o fechamento do jogo com a geração de quadros FSR ao carregar o mundo (`DXGI_ERROR_ACCESS_DENIED`)
- **Registros:** o motor nativo agora grava `beddie-native.log` na pasta de registros do launcher
- Os arquivos não são assinados, então o Windows pode mostrar um aviso. [Relatar um problema](https://github.com/faernn/beddie-port/issues)

---

GPL-3.0. The source of this release is the tag `@TAG@`. It contains no game files.
