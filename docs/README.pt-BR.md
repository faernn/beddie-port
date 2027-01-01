<p align="center"><img src="../.github/assets/beddie-sunset-banner.png" alt="Beddie: feito para placas de 6 e 8 GB"></p>

<p align="center"><a href="../README.md">English</a> &nbsp;·&nbsp; <a href="../docs/README.tr.md">Türkçe</a> &nbsp;·&nbsp; <b>Português</b></p>

<p align="center">Um launcher e camada de compatibilidade para Windows que roda o jogo a partir da <b>sua própria cópia</b>,<br>ajustado para placas de vídeo com <b>6 e 8 GB</b> de memória.</p>

<p align="center"><a href="https://github.com/faernn/beddie-port/releases/latest"><img src="../.github/assets/download-pt.png" height="58" alt="Baixar o Beddie para Windows"></a></p>

<p align="center">
  <a href="https://github.com/faernn/beddie-port/releases/latest"><img src="https://img.shields.io/github/v/release/faernn/beddie-port?color=9926fc&labelColor=150d1c&style=for-the-badge&label=vers%C3%A3o" alt="versão"></a>
  <a href="https://github.com/faernn/beddie-port/releases"><img src="https://img.shields.io/github/downloads/faernn/beddie-port/total?color=fc3c99&labelColor=150d1c&style=for-the-badge&label=downloads" alt="downloads"></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0-fd9e3d?labelColor=150d1c&style=for-the-badge" alt="licença: GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://fluxer.gg/yPhZRkvX"><img src="../.github/assets/buttons/fluxer.svg" height="52" alt="Entre na comunidade no Fluxer"></a>
  <a href="https://x.com/beddieport"><img src="../.github/assets/buttons/x.svg" height="52" alt="@beddieport no X, a conta oficial"></a>
</p>

## Novidades da 2.5

**Jogo mais fluido em placas de 6 e 8 GB com o motor nativo.** O mesmo trajeto de câmera de um minuto, gravado com o Beddie Portwatch numa placa de notebook de 6 GB:

<p align="center"><img src="../.github/assets/results-2.5-pt.png" width="860" alt="Beddie 2.5 contra 2.4.1. FPS médio de 25,1 para 30,6, 1% low de 16,4 para 21,9, quadros com mais de 50 ms em um minuto de 576 para 0"></p>

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB de RAM, 1080p, DLSS Qualidade, motor nativo, sem geração de quadros. Uma gravação de cada versão, e as luzes noturnas da cena eram diferentes entre as duas, então parte do ganho pode vir disso. Seus resultados podem variar.</sub>

- **Menos espera em alta velocidade.** As texturas que já estão na placa continuam nítidas enquanto você dirige rápido, e mais ajudantes leem as novas.
- **Menos engasgos.** Objetos novos seguram um quadro por no máximo 8 ms enquanto os shaders são preparados.
- **Memória que abre espaço.** Quando a placa enche, imagens que o jogo não usa há muito tempo vão para a RAM e voltam quando são necessárias.
- **Ajustes escolhidos para o seu PC.** O launcher olha sua placa, VRAM, RAM e processador, mostra o que combina com eles e aplica com um botão.

<p align="center"><img src="../.github/assets/launcher-2.5-settings.jpg" width="860" alt="Os ajustes que o Beddie 2.5 escolhe para uma RTX 4050 Laptop de 6 GB"></p>

## Instalação

1. **[Baixe a versão mais recente](https://github.com/faernn/beddie-port/releases/latest)**, o arquivo `Beddie-win64.zip`.
2. Extraia numa pasta nova, de preferência num SSD.
3. Abra o `beddie-launcher.exe` e escolha a pasta do jogo.
4. Abra **Ajustes escolhidos para o seu PC**, aperte **Aplicar recomendações** se aparecer, e depois **Jogar**.

Partes que faltam, como D3D12 e DLSS, são baixadas para você.

> [!TIP]
> No primeiro uso, aperte **Prepare o jogo para reduzir travadas** no launcher e espere terminar. Demora uma vez e depois fica salvo.

## Dois motores

|  | Clássico | Native (experimental) |
| --- | --- | --- |
| **O que é** | O motor que o Beddie abre por padrão. | Um renderizador escrito para o PC. Os resultados acima são dele. |
| **Como iniciar** | Aperte **Jogar**. | Abra o menu ao lado de **Jogar** e escolha **Native (experimental)**. |
| **Primeira abertura** | Prepara os shaders. | Cerca de 10 minutos para os shaders e até mais 30 de preparação. |
| **O que precisa** | Veja os requisitos abaixo. | Resizable BAR ativado. Windows 10 e Windows 11 anterior ao 24H2 também podem precisar do Modo de Desenvolvedor. |

Se o Native não iniciar, o motor clássico assume.

## Escolha seu modo

O launcher marca o modo indicado para sua placa. Você pode trocar quando quiser. As texturas ficam com todos os detalhes nos quatro.

| Modo | Para que serve | Velocidade | Imagem |
| --- | --- | :---: | :---: |
| **Fluido** | O mais leve para a placa. O melhor começo com 6 GB. | ●●●●● | ●●○○○ |
| **Equilibrado** | Equilíbrio entre velocidade e imagem. | ●●●●○ | ●●●○○ |
| **Nítido** | A imagem mais nítida. Exige mais da placa. | ●●●○○ | ●●●●○ |
| **Console** | Perto de um PS5 Pro. Feito para placas de 16 GB. | ●○○○○ | ●●●●● |

**Opções experimentais**, em **Configurações > Qualidade e mundo**:

| Opção | O que faz |
| --- | --- |
| **Modo para placas de 6/8 GB** | O trabalho de memória e texturas descrito acima. Já vem ligado em instalações novas com placas de menos de 10 GB. |
| **Modo para placas de 12 GB ou mais** | Mais espaço para texturas em placas de 16 GB ou mais e um modo Console mais próximo do PS5 Pro. Vem desligado. |
| **Imagem limpa** | Remove a vinheta, o reflexo de lente e a profundidade de campo. Vem desligada. |
| **Aceleração do processador** | Divide o trabalho do motor nativo entre mais threads. Não trouxe ganho no nosso primeiro teste. Vem desligada. |

## O que vem junto

|  |  |
| --- | --- |
| **Upscaling** | DLSS, FSR e XeSS. |
| **Geração de quadros** | 2×, e até 4× em placas compatíveis. |
| **HDR10** | Para telas HDR, com o HDR do Windows ligado. |
| **Ultrawide** | 21:9 e 32:9, com HUD e menus ajustados. |
| **DualSense** | Gatilhos adaptáveis e barra de luz. Vibração por USB. |
| **Painéis no jogo** | **F10** muda as configurações enquanto você joga. **F9** mostra FPS e memória. |
| **Mods e saves** | Ligue mods com um botão. Faça backup dos saves e restaure. |
| **Atualizações** | O próprio launcher baixa e instala as novas versões. |
| **14 idiomas** | O launcher segue o idioma do sistema. |

<p align="center"><img src="../.github/assets/launcher-2.5-preview.jpg" width="860" alt="A página Jogar do launcher do Beddie 2.5"></p>

## Apoie o Beddie com um teste

O **Beddie Portwatch**, no launcher, grava o teste que o [PortWatch](https://portwatch-vi.xyz/lab/) pede. A câmera percorre o trajeto sozinha. O Beddie cria um ZIP e não envia nada: você mesmo escolhe o arquivo na página, e os arquivos enviados são públicos. Testes de placas diferentes mostram como o Beddie roda nelas.

## Requisitos

|  |  |
| --- | --- |
| **Sistema** | Windows 10 ou 11 de 64 bits e processador com AVX2 |
| **Placa de vídeo** | NVIDIA GeForce RTX. AMD RDNA 2 ou mais nova é experimental |
| **Memória** | 16 GB de RAM recomendados |
| **Disco** | SSD recomendado |
| **Jogo** | Sua própria cópia |

**Este repositório não contém arquivos do jogo, código do jogo, saves nem arquivos da NVIDIA ou da Microsoft.** Perguntas sobre onde encontrar os arquivos do jogo não são respondidas.

## Perguntas

<details>
<summary><b>Trava nos primeiros minutos. É normal?</b></summary>

<br>

Sim. O jogo encontra shaders novos e o PC precisa prepará-los. **Prepare o jogo para reduzir travadas**, no launcher, faz a maior parte disso antes de você jogar.

</details>

<details>
<summary><b>Como atualizo?</b></summary>

<br>

Um ponto rosa aparece no menu do launcher quando há versão nova. Os saves são copiados antes e as configurações vêm junto. Depois de atualizar para a 2.5, abra **Ajustes escolhidos para o seu PC** uma vez e aperte **Aplicar recomendações**: isso também liga o modo de 6/8 GB se a sua placa precisar. Isso troca suas configurações gráficas. Para mantê-las, ligue só o modo em **Configurações > Qualidade e mundo**.

</details>

<details>
<summary><b>O Native diz que minha placa ou o Resizable BAR não serve</b></summary>

<br>

Ative o Resizable BAR na BIOS. No Windows 10, ou no Windows 11 anterior ao 24H2, ative também o Modo de Desenvolvedor nas configurações do Windows. Se o Native ainda não iniciar, o motor clássico abre no lugar.

</details>

<details>
<summary><b>Não abre ou fecha sozinho. E agora?</b></summary>

<br>

Aplique o que a página **Sistema** do launcher recomenda. Se não resolver, [abra uma issue](https://github.com/faernn/beddie-port/issues) e anexe os arquivos de **Abrir pasta de logs**. Olhe antes de enviar: eles podem conter nomes de pastas do seu PC.

</details>

<details>
<summary><b>Posso desligar uma mudança?</b></summary>

<br>

Sim. A maioria das mudanças do Beddie tem uma opção para desligar, descrita na lista de mudanças abaixo.

</details>

## Mais

- [Todas as versões](https://github.com/faernn/beddie-port/releases) e o [registro de mudanças](../CHANGELOG.md)
- [O que o Beddie muda, de onde veio e como desligar](../BEDDIE-CHANGES.md) (em turco)
- [Compile você mesmo](../UPSTREAM-README.md#build-from-source): Rust (MSVC), LLVM, Windows SDK, Node e pnpm
- [Como contribuir](../CONTRIBUTING.md)

## Agradecimentos

O **Beddie** é feito por [bedirhanglr](https://github.com/faernn). É construído sobre o [VODKA](https://github.com/skuza-oss/vodka) (skuza-oss) e distribuído sob [GPL-3.0](../LICENSE).

Pelas ideias e pelo código: [clancy-larp](https://github.com/ka1qux/clancy-larp), [larp-more-better](https://github.com/larp-more-better/larp-more-better), [vodka-rdna](https://github.com/VGLALALA/vodka-rdna), [larp-dilih](https://github.com/RicerBoy/DropItLikeItsHot), [funk-larp](https://github.com/funkyraptorzz/funk-larp), [AMER](https://github.com/MorizBrasco/amer), [Tequila](https://github.com/recompdev/tequila), [Darner](https://git.gtahub.st/TrustNo1/Darner), [vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) (ClemEsBot1, Ibn_batutta), pitxyqq e @h4nkick. A [lista de mudanças](../BEDDIE-CHANGES.md) diz de onde veio cada uma.
