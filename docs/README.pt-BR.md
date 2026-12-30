<p align="center"><img src="../.github/assets/banner.png" alt="Beddie: feito para placas de 6 e 8 GB"></p>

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

<p align="center"><img src="../.github/assets/beddie-2-launcher-en.png" width="860" alt="O launcher do Beddie com os quatro modos"></p>

## Instalação

1. **[Baixe a versão mais recente](https://github.com/faernn/beddie-port/releases/latest)**, o arquivo `Beddie-win64.zip`.
2. Extraia numa pasta nova, de preferência num SSD.
3. Abra o `beddie-launcher.exe`, escolha a pasta do jogo e um modo, e aperte **Jogar**.

Partes que faltam, como D3D12 e DLSS, são baixadas para você.

> [!TIP]
> No primeiro uso, aperte **Prepare o jogo para reduzir travadas** no launcher e espere terminar. Demora uma vez e depois fica salva.

## Escolha seu modo

O launcher reconhece sua placa e marca o modo indicado. Você pode trocar quando quiser.

| Modo | Para que serve | Velocidade | Imagem |
| --- | --- | :---: | :---: |
| **Fluido** | O mais leve para a placa. O melhor começo com 6 GB. | ●●●●● | ●●○○○ |
| **Equilibrado** | Equilíbrio entre velocidade e imagem. | ●●●●○ | ●●●○○ |
| **Nítido** | A imagem mais nítida. Exige mais da placa. | ●●●○○ | ●●●●○ |
| **Console** | Perto de um PS5 Pro. Feito para placas de 16 GB. | ●○○○○ | ●●●●● |

## O que vem junto

|  |  |
| --- | --- |
| **Cuidado com a memória** | Acompanha a memória de vídeo e a RAM, e adia o que não caberia. |
| **Upscaling** | DLSS, FSR e XeSS. |
| **Geração de quadros** | 2×, e até 4× em placas compatíveis. |
| **HDR10** | Para telas HDR, com o HDR do Windows ligado. |
| **Ultrawide** | 21:9 e 32:9, com HUD e menus ajustados. |
| **DualSense** | Gatilhos adaptáveis e barra de luz. Vibração por USB. |
| **Painéis no jogo** | **F10** muda as configurações enquanto você joga. **F9** mostra FPS e memória. |
| **Mods e saves** | Ligue mods com um botão. Faça backup dos saves e restaure. |
| **Atualizações** | O próprio launcher baixa e instala as novas versões. |
| **14 idiomas** | O launcher segue o idioma do sistema. |

**Motor nativo experimental.** Abra o menu ao lado de **Jogar** e escolha **Native (experimental)** para usar um renderizador escrito para o PC. A primeira abertura leva cerca de 10 minutos para os shaders e até mais 30 de preparação. Se não iniciar, o motor clássico assume.

## A seguir: 2.4

<p align="center"><img src="../.github/assets/launcher-2.4-preview.jpg" width="860" alt="O novo visual do launcher que chega no Beddie 2.4"></p>

**A 2.4 está em testes e ainda não foi lançada.** Ela traz um novo visual para o launcher e um motor nativo que faz mais do trabalho antes de você jogar. Primeiros resultados numa placa de notebook de 6 GB:

|  | 2.3 | 2.4 teste | 2.4 teste, sem geração de quadros |
| --- | :---: | :---: | :---: |
| FPS real | 21,3 | **26,1** (+23%) | **30,6** |
| Travamentos por minuto | 25 | **10** | **7** |
| Tempo médio por quadro | 46,9 ms | **38,3 ms** | **32,7 ms** |

<sub>RTX 4050 Laptop 6 GB, i5-13420H, 16 GB de RAM, uma sessão cada. A 2.3 rodou no motor clássico e a 2.4 no nativo. As duas primeiras colunas usaram geração de quadros 2×; quadros gerados não são contados. A última também usou XeSS. O trajeto e a forma de contar os travamentos podem diferir da 2.3: são uma direção, não uma promessa.</sub>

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

Um ponto rosa aparece no menu do launcher quando há versão nova. Os saves são copiados antes e as configurações vêm junto.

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
