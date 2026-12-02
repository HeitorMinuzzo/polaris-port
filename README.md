# polaris-port

**Uma camada de compatibilidade para jogos de Xbox Series no PC, feita para computadores simples.**
Desempenho em primeiro lugar, gráficos depois: o objetivo é rodar em placas de vídeo mais antigas, sem mesh shaders
e sem ondas de 32 lanes, começando pela Radeon RX 580.

*A compatibility layer for Xbox Series games on modest PCs: performance first, aimed at older graphics cards without
mesh shaders or 32-lane waves, starting with the Radeon RX 580.*

> [!IMPORTANT]
> Este repositório **não contém nenhum jogo, chave ou executável** e não explica como obtê-los. É preciso ter a sua
> própria cópia, com os arquivos já legíveis no disco. Nada aqui descriptografa ou contorna proteção, e nada vai para a
> internet. Tudo o que o programa cria (shaders traduzidos, caches, saves) vem da sua cópia e fica no seu PC. Nunca
> compartilhe esses arquivos.

## Por que este projeto existe

As camadas de compatibilidade de onde este projeto vem pedem uma placa de vídeo recente: Shader Model 6.6, mesh
shaders e, na prática, uma NVIDIA RTX. Quem tem um PC mais simples fica de fora. O polaris-port quer mudar isso:

- **placas sem ondas de 32 lanes** (AMD GCN: RX 470/480/570/580/590, Vega), que só rodam ondas de 64;
- **placas sem mesh shaders**, com os mesh shaders do console rodando como compute;
- **PCs com 16 GB de RAM e processadores de 6 núcleos**, com as economias de memória e de CPU ligadas juntas.

## Onde está

| Etapa | Estado |
|---|---|
| 1. Tradutor de shaders em placas só de 64 lanes (RX 580) | **Pronta.** Todos os testes do runtime passam numa RX 580, inclusive com um contorno para um erro do driver AMD em somas de `double` na onda |
| 2. Otimizações de outros projetos para PCs fracos | **Em andamento.** Prioridade menor para as threads que descompactam dados, economias de memória e o iniciador `play-polaris.ps1` já estão aqui; falta o upscaling FSR 3.1 e os ajustes de LOD |
| 3. Mesh shaders como compute | **A fazer.** Até lá, o runtime recusa os pipelines de mesh shader numa placa que não os tem, e o jogo ainda não roda na RX 580 |

Nada do que está acima foi medido dentro de um jogo numa RX 580 ainda: os números virão quando a etapa 3 estiver
pronta.

## O que é preciso

- **A sua própria cópia** do jogo de Xbox Series que o runtime suporta ([d3d12/README.md](d3d12/README.md) diz qual
  versão).
- **Windows 10 ou 11, x64**, com um processador que tenha AVX2.
- **Uma placa de vídeo com Direct3D 12 e Shader Model 6.6.** Hoje ainda são precisos mesh shaders (etapa 3).
- **[Rust](https://rustup.rs/)** (o rustup instala sozinho a versão fixada) e o **Visual Studio 2022 Build Tools** com
  *Desktop development with C++*: o runtime é compilado no seu PC.

## Compilar e testar

```powershell
git clone --recursive https://github.com/HeitorMinuzzo/polaris-port
cd polaris-port\d3d12
cargo build --locked --profile diag -p leonida --features diagnostics,mimalloc
cargo test --workspace --exclude xtask --locked -- --skip depth_bounds_pipeline_loads_and_filters_draws
```

Uma dica no Windows: se o link falhar com `LNK1104`, o caminho da pasta de compilação passou de 260 caracteres. Use
uma pasta curta, por exemplo `$env:CARGO_TARGET_DIR = "$env:USERPROFILE\polaris-build"`.

Nenhum teste precisa de arquivos do jogo. As ferramentas Python do repositório que precisam do submódulo
`third_party/rpf9-explorer` pedem o clone com `git clone --recursive https://github.com/HeitorMinuzzo/polaris-port`.

## Jogar

Para um PC simples (6 núcleos, 16 GB de RAM, placa de 8 GB sem DLSS), o iniciador
[`d3d12/scripts/play-polaris.ps1`](d3d12/scripts/play-polaris.ps1) liga de uma vez as economias de memória e de
trabalho da placa, com o perfil Series S e resolução dinâmica a partir de 540 linhas:

```powershell
.\d3d12\scripts\play-polaris.ps1 -Exe "<caminho do executável da sua cópia>"
```

| Opção | O que faz |
|---|---|
| `-Lowest 480` | a menor altura da resolução dinâmica (540 por padrão) |
| `-NoWaterLight` | deixa de fora as passadas de luz da água: água mais escura, menos trabalho para a placa |
| `-StreamBound` | copia os vértices só até a próxima textura: menos memória de vídeo, mas um erro aparece como modelos deformados |
| `-Fsr` | o AMD FSR 3.1 faz a imagem de 1080 linhas no lugar do upscaler do jogo (ver abaixo) |
| `-Fsr -FsrFrom 540` | a altura de onde o FSR parte (720 por padrão, o modo qualidade; 540 é o modo desempenho) |
| `-Patches lowest` | qualidade reduzida escrita no código do jogo em memória: `low` (padrão) baixa volumétricos, distância de detalhe, árvores, água, reflexos e terreno; `lowest` tira também as sombras do sol; `none` deixa como o jogo define. Os arquivos em disco não são tocados, e nada é escrito se algum trecho não tiver os bytes esperados |
| `-Skip balanced` | grupos de passadas deixadas de fora ([lista](d3d12/scripts/skip/README.md)): `bvhskin,killfx` por padrão; `balanced` tira também nuvens, neblina, sombras distantes, sangue e partículas de impacto; `none` não tira nada |
| `-TitleHighest as-set` | a prioridade das threads "mais altas" do jogo (-1 por padrão, abaixo do normal: em 6 núcleos elas ocupavam todos e travavam as threads que o quadro espera) |
| `-Ram auto` | limita a memória em uso do processo para que sobre RAM livre (um oitavo da RAM do PC: 2 GB em 16 GB); o Windows tira do processo as páginas menos usadas, que voltam com uma falta de página leve. Um número é um limite fixo em MB; `off` (padrão) não limita. Observe se aparecem travadas |
| `-DryRun` | mostra as configurações que seriam usadas e para |

O `-Fsr` precisa da DLL assinada da AMD, `amd_fidelityfx_upscaler_dx12.dll` (FidelityFX SDK 2.x, pasta `signedbin`,
no GitHub da AMD), em `d3d12\amd-sdk\FidelityFX\bin` ou na pasta dada por `-FidelityFxDir`. Sem ela, o jogo segue
como antes. A assinatura da DLL é conferida antes de carregá-la.

Ele aceita também todas as opções de [`d3d12/scripts/play-nvidia.ps1`](d3d12/scripts/play-nvidia.ps1). No jogo, F1
abre as configurações e F3 o painel de números (fps, memória).

Num PC com 16 GB de RAM, deixe o arquivo de paginação do Windows em pelo menos 40 GB num SSD e feche os outros
programas.

## O que mudou em relação ao projeto de origem

- `leonida-shader`: detecta o menor tamanho de onda da placa (`WaveLaneCountMin`); um grupo de 32 threads ou menos
  roda inteiro numa onda de 64 sem declarar `WaveSize(32)`, e a soma de `double` na onda usa uma árvore de leituras
  de lanes onde o driver erra (`LEONIDA_HOST_MIN_WAVE` força o valor na tradução offline).
- `leonida-hle`: as threads que descompactam dados rodam abaixo do normal (`LEONIDA_DSTORAGE_PRIORITY`,
  `LEONIDA_DSTORAGE_WORKERS`).
- `leonida-gpu`: `LEONIDA_STREAM_BOUND` e `LEONIDA_LOOSE_READ`, economias de memória vindas do foxhound.
- `leonida-gpu`: AMD FSR 3.1 no lugar do upscale do jogo (`LEONIDA_UPSCALE=fsr`, `fsr/upscale.rs`, do foxhound),
  para placas sem DLSS; também entra quando o DLSS foi pedido e não pôde rodar.
- Do [bymsec/victory-rx580](https://github.com/bymsec/victory-rx580), feito para a RX 580:
  - `leonida-loader`: `LEONIDA_PATCH`, trechos de bytes escritos na imagem do jogo em memória, cada um conferido
    contra os bytes esperados (a ideia vem de LilBigJP/ztrx-ps5-save-import; os ajustes de qualidade, do
    ToLIManl/VIctory-Hydra);
  - `leonida-gpu`: `LEONIDA_SKIP_FILE`, listas de passadas deixadas de fora (`d3d12/scripts/skip`);
  - `leonida-hle`: `LEONIDA_TITLE_HIGHEST`, a prioridade das threads mais altas do jogo;
  - `leonida-shader` e `leonida-gpu`: mesh shaders emulados para placas sem eles (Polaris, Vega, Pascal). O mesh
    shader do jogo vira um compute que grava vértices e primitivas num buffer, e um vertex shader os desenha; as
    chamadas indiretas passam por um pequeno shader que escreve os comandos de cada passada. Liga sozinho quando a
    placa não tem mesh shaders (`LEONIDA_MESH_EMULATE=1` força, `=0` desliga; `LEONIDA_MESH_EMU_MB` e
    `LEONIDA_MESH_EMU_PASSES` dão o tamanho do buffer e as passadas). Portado do código do SimLauncher de Simo
    (@Nharzallah), como o victory-rx580 o traz, sobre o desenho original de EduBertozzi.
- `leonida-hle`: `LEONIDA_RAM_MB`, um limite para a memória em uso do processo (`auto`: segue a RAM livre, deixando
  `LEONIDA_RAM_FREE_MB` disponíveis), portado do `ram_budget.rs` do [xcl-dev/xcl](https://github.com/xcl-dev/xcl).
- `d3d12/scripts/play-polaris.ps1`: o iniciador para PCs simples.

Todas as opções estão em [d3d12/docs/switches.md](d3d12/docs/switches.md).

## Créditos

Este projeto é um fork e continua o trabalho de muita gente, sob a mesma licença:

- [VIctory](https://github.com/Marvisak/VIctory) de Marvisak e os seus forks, de onde vem o runtime Direct3D 12;
  [d3d12/README.md](d3d12/README.md#credits) lista todos.
- O projeto de onde este fork foi tirado: [ProjectLeonida/mandy](https://github.com/ProjectLeonida/mandy).
- [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound) e [srmooon/sixmoon](https://github.com/srmooon/sixmoon):
  as ideias de economia de memória e de prioridade de threads trazidas na etapa 2.
- [bymsec/victory-rx580](https://github.com/bymsec/victory-rx580): os patches de qualidade, as listas de passadas e a
  prioridade das threads para a RX 580; e, através dele, [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra)
  e [LilBigJP/ztrx-ps5-save-import](https://github.com/LilBigJP/ztrx-ps5-save-import).
- Simo (@Nharzallah), autor do SimLauncher, cujo código de mesh shaders emulados (como o victory-rx580 o traz) é a
  base da etapa 3; e EduBertozzi, de quem vem o desenho original dessa emulação.
- [xcl-dev/xcl](https://github.com/xcl-dev/xcl) (GPL-3.0-or-later): o limite de RAM do processo (`ram_budget.rs`).
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa), [LLVM](https://llvm.org/),
  [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools), [libHttpClient](https://github.com/microsoft/libHttpClient)
  e [rpf9-explorer](https://github.com/breadbbbb/rpf9-explorer), usados como referência ou como código de terceiros.

Este projeto não tem ligação com a Microsoft/Xbox, a AMD, a NVIDIA nem com os donos de qualquer jogo. Todas as marcas
pertencem aos seus donos.

## Licença

GPLv3 (ou qualquer versão posterior). Veja [LICENSE](LICENSE). Código de terceiros mantém a sua própria licença.
