# Launchers for the RX 580 (polaris-port)

Atalhos para `scripts\play-polaris.ps1`. Na primeira vez cada um pergunta onde está o executável da **sua** cópia do
jogo e guarda o caminho em `game-path.txt`, nesta pasta (ignorado pelo git: nunca vai para o repositório).
Opções extras vão depois do nome, por exemplo `Jogar.cmd -Log -ScratchFloor -NoBvhBuild`
(as opções estão no começo de `play-polaris.ps1`).

| Arquivo | O que faz |
|---|---|
| `Jogar.cmd` | Abre o jogo com os ajustes da RX 580, com `-ScratchFloor -Wave32Shared` como os testes (sem eles a imagem ficou preta em 10/12), com a distância de detalhe em 50 m (no A/B de 7/12, ~35% mais fps que 1000 m; para voltar: `Jogar.cmd -LodMetres off`). Por padrão sem nuvens e neblina (grupo `fog`) e sem o preparo de raios principal das sondas de tela (`spsetup`): ~8% do quadro na cela, com a sala igual nas fotos. Para trazer as nuvens e a névoa de volta: `Jogar.cmd -Skip bvhskin,killfx` |
| `Jogar-RamAuto.cmd` | O mesmo, com o limite de RAM automático (`-Ram auto`). Numa RX 580 a GPU travou duas vezes logo depois de ele apertar o jogo a 4 GB: compare com `Jogar.cmd` |
| `Precompilar.cmd` | Traduz os shaders e prepara as pipelines, sem abrir o jogo. Rode depois de cada atualização, antes de jogar: o driver leva até segundos por pipeline na primeira vez |
| `Diagnostico.cmd` | Com log e breadcrumbs do DRED (`-Dred light`): diz em que lista e comando a GPU parou |
| `Diagnostico-Completo.cmd` | DRED completo (`-Dred full`): mais lento e usa muita RAM, mas nomeia o comando exato |
| `Teste-SemIndireto.cmd` | Emulação de mesh ligada, sem as execuções indiretas dela (teste de travamento) |
| `Teste-SemDesenhoEmulado.cmd` | Emulação de mesh calcula, mas não desenha (se travar mesmo assim, o problema é do cálculo) |
| `Teste-MeshUmPixel.cmd` | Desenhos de mesh rodam os shaders, mas pintam só 1 pixel (se não travar, o problema é a quantidade de pixels que eles cobrem) |
| `Teste-LacoCurto.cmd` | Laços dos shaders cortados em 4096 voltas (se não travar, o problema é um laço rodando até o limite). A primeira abertura retraduz todos os shaders |
| `Teste-SemCopia.cmd` | Janelas de memória do jogo entregues à placa sem cópia (experimental: menos RAM) |
| `Teste-ListasCurtas.cmd` | Alocadores de comandos renovados a cada 5 s em vez de 30 (menos memória compartilhada com a placa) |
| `Teste-Wave32.cmd` | Shaders de compute de várias ondas de 32 rodam juntos numa onda de 64 em vez de recusados (teste do mundo preto: o TAA é um deles; a imagem pode sair com defeitos). A primeira abertura retraduz todos os shaders |
| `Teste-Wave32Pares.cmd` | Como `Teste-Wave32.cmd`, mas cada onda de 32 fica nas suas 32 lanes dentro da onda de 64 (números das lanes, máscaras, primeira lane e somas como no console): o TAA e a água devem sair certos. Ainda não testado no jogo. A primeira abertura retraduz todos os shaders |
| `Teste-Distancia50m.cmd` | Como `Teste-Wave32.cmd`, mas os modelos detalhados só até 50 m (`-LodMetres 50`) em vez dos 97 m de sempre (`-Patches low`), travado a corrida toda. Menos desenhos para a CPU preparar; modelos simples e o "pop" ficam mais perto |
| `Teste-DistanciaAB.cmd` | Teste do que a distância de detalhe vale: a cada 20 s ela troca entre 50 m e 1000 m (`-AbDetail lod`), e o log diz qual está valendo (`detail A/B: now`). Fique parado olhando uma rua por 2 minutos ou mais: os desenhos por quadro de cada lado dizem se a distância corta desenhos ali. `-AbDetail cull` faz o mesmo com o corte de objetos pequenos (1 e 16) |
| `Teste-IndicePorOnda.cmd` | Pixel shaders leem o índice de cada textura uma vez por onda, quando ele é o mesmo em todos os pixels (`-HeapFirstLane`, do larp-amd): o driver da AMD não precisa repetir a leitura pixel a pixel. Compare o fps com `Teste-Wave32.cmd` no mesmo lugar. A primeira abertura retraduz os pixel shaders |
| `Teste-EsperaCurta.cmd` | Cada quadro espera no máximo 8 ms por shaders ainda sendo feitos, em vez de 10 s (`-ShaderWaitMs 8`, do larp-amd): menos travadas quando coisa nova aparece, que então surge um instante depois |
| `Teste-MeshPulaDescartados.cmd` | O shader de vértice dos desenhos de mesh emulados não lê os dados dos triângulos descartados (`-MeshVsSkip`): na maioria dos grupos, boa parte dos 128 espaços. Compare o fps com `Teste-Wave32.cmd` no mesmo lugar: se ganhar, vale fazer o desenho indexado (`docs/plan-mesh-emulation.md`) |
| `Teste-MeshIndexado.cmd` | Os desenhos de mesh emulados viram desenhos indexados quando o pixel shader deixa (`-MeshIndexed`): o shader de vértice roda uma vez por vértice, não três vezes por espaço de triângulo. Compare o fps com `Teste-Wave32.cmd` no mesmo lugar e veja se a imagem fica igual (`docs/plan-mesh-emulation.md`, passo 3) |
| `Teste-MeshIndexadoAB.cmd` | O mesh indexado contra o normal na mesma partida, trocando a cada 10 s (`-AbIndexed`): a comparação que vale, sem depender de voltar ao mesmo lugar. Se algo sumir ou esticar em metade do tempo, é o indexado. É só um teste |
| `Teste-PrioridadeVram.cmd` | Prioridade de residência na VRAM (`-ResidencyPriority`, do larp): com a placa cheia, o Windows tira primeiro texturas só de leitura e memória de cópia, e mantém render targets e o que os shaders escrevem. Compare o fps e os engasgos com `Teste-Wave32.cmd` no mesmo lugar |
| `Teste-Medir.cmd` | O mesmo de `Teste-Wave32.cmd`, medindo para onde vai o tempo de cada quadro (`-Measure`): linhas do tempo de 3 quadros, o tempo da própria placa e um profiler das threads do Leonida. Fique no mundo até o tempo que a janela diz; os arquivos `measure-*` ficam na pasta dos logs. O fps dessa execução não vale como medida |
| `Teste-MedirPlaca.cmd` | O mesmo de `Teste-Wave32.cmd`, cronometrando cada comando na placa (`-CardTiming`): o log diz em que a placa gasta o tempo. Bem mais lento, e usa mais memória |
| `Teste-RaiosAB.cmd` | O mesmo de `Teste-Wave32.cmd`, tirando e devolvendo a cada 10 s os passes de "resolve" dos raios (`-AbRtResolve`): as linhas `A/B phase` do log dizem quanto eles custam na placa, na mesma cena (RX 580: uns 5 ms por quadro). Blocos magenta na metade do tempo são esperados; é só um teste |
| `Teste-SondasNuvensAB.cmd` | O mesmo, alternando a cada 10 s o preparo dos raios das sondas de tela (`39f0e9aeb156a61c`) e as nuvens e a neblina (grupo `fog`) (`-AbSkip`): as linhas `A/B phase` dizem quanto cada um custa e como a imagem fica sem eles. É só um teste |
| `Teste-SombrasEspelhoAB.cmd` | O mesmo, alternando a cada 10 s as sombras de personagens nas luzes de lâmpada (grupo `lampskin`, ~70 ms no Teste-MedirPlaca de 7/12) e o espelho (grupo `mirror`, ~16 ms): as linhas `A/B phase` dizem quanto cada um custa; repare no que some da imagem. É só um teste |
| `Teste-OnyxLow.cmd` | As quatro opções trazidas do OnyxLow juntas: saída 1280x720 (`-Output`), metade dos pedestres (`-Peds 50`), trânsito some além de 30 m (`-TrafficMetres 30`), todos os reflexos de espelho cortados (`-NoReflections`) e texturas de no máximo 1024 (`-TextureMax 1024`). Compare o fps com o `Jogar.cmd` no mesmo lugar. A interface pode ficar grande em 720p |
| `Teste-Resolucao360.cmd` | Saída 1280x720 com a resolução interna podendo descer até 360 linhas (`-Lowest 360`). O `Teste-OnyxLow` manteve o piso em 540 linhas e não mudou o fps (10 dez): este mostra se os pixels pesam na placa. Compare com o `Jogar.cmd` no mesmo lugar |
| `Teste-ThreadsAB.cmd` | A cada 10 s, 3 das 6 threads que traduzem os comandos do jogo dormem (`-AbThreads 3`). Em 10/12 a CPU de 6 núcleos estava no limite (~1,4 s de CPU por frame de 155 ms) e a placa esperava o jogo uns 35 ms por frame. Fique parado uns 5 minutos; a imagem não muda. Resultado (11/12): sem diferença (−0,8%, 44 voltas) |
| `Teste-CorteAB.cmd` | A cada 20 s os objetos pequenos somem bem mais cedo (`-AbDetail cull`: limite 1, o do jogo, e 16). Em 11/12 o tempo da placa acompanhou o número de desenhos (3.500: ~135 ms; 5.000: ~235 ms), não os pixels. Fique parado uns 5 minutos e repare no que some. Resultado (11/12): sem diferença (−0,9%, 42 janelas; os desenhos não caíram, +2%) |
| `Teste-Distancia10AB.cmd` | A cada 20 s a distância de detalhe troca entre 50 m (a do `Jogar.cmd`) e 10 m (`-AbDetail lod10`). Fique parado uns 5 minutos olhando uma rua e repare no que fica mais feio a 10 m |
| `Teste-LatenciaAB.cmd` | Latência: a cada 10 s, no máximo 2 frames nossos esperam na fila da placa, ou nenhum limite (o do Windows, uns 3) (`-AbPresents`, `LEONIDA_PRESENTS_AHEAD`). Com a placa no limite, cada frame na fila é um frame inteiro de atraso. O log diz quanto fps o limite custa e quantos frames havia na fila. Fique uns 5 minutos, parado e andando |
| `Teste-Base.cmd` | A medida de comparação do `Teste-SemEfeitos.cmd`: as mesmas opções, sem cortar nada. Rode este primeiro (a primeira partida depois de uma atualização traduz os shaders de novo e demora para carregar). Espere o jogo ficar liso e fique parado uns 3 minutos num lugar que dê para repetir |
| `Teste-SemEfeitos.cmd` | Os cortes trazidos do VODKA: sem distorção de calor (`-NoHeatHaze`), sem profundidade de campo (`-NoDepthOfField`) e texturas um nível menores (`-MipBias 1`). Rode depois do `Teste-Base.cmd`, no mesmo lugar, parado uns 3 minutos. O log diz quantos shaders e samplers mudaram |
| `Teste-SombrasAB.cmd` | As sombras distantes sem os desenhos de mesh (ideia do Vodka Legacy) contra com eles, trocando a cada 10 s (`-AbShadowMesh`). As duas cascatas de sombra mais perto ficam inteiras. Fique parado uns 5 minutos num lugar aberto, de dia: as linhas `A/B phase` dizem quanto ganha, e repare se sombras ao longe somem e voltam |
| `Teste-SombraPerto.cmd` | Jogar com isso ligado (`-ShadowMesh far`). Para mais FPS, `-ShadowMesh keep=1` deixa só a cascata mais perto |
| `Teste-MeshProfundidade.cmd` | Os passes de sombra e profundidade feitos de mesh gravam e leem só a posição de cada vértice (`-MeshDepthOnly`, ideia do Vodka Legacy): menos memória escrita e lida pela placa. Rode depois do `Teste-Base.cmd`, no mesmo lugar, parado uns 3 minutos, e compare. Se sombras somem ou piscam, é isso |
| `Gravar-Frame.cmd` + `Gravar-Agora.cmd` | Grava um frame do jogo para medir a placa sem o jogo (`leonida replay`, [docs/replay.md](../../docs/replay.md)). Abra pelo `Gravar-Frame.cmd`, pare num lugar típico e rode o `Gravar-Agora.cmd`: o jogo congela alguns segundos e a gravação (uns 9 GB) fica em `E:\Leonida\captures` |
| `Teste-MeshJuntoAB.cmd` | Os conversores de cada sequência de desenhos de mesh emulados num dispatch só, contra um por desenho, trocando a cada 10 s (`-AbJoin`, ideia do victory-rx580), e as sombras dos cabos de energia (grupo `cableshadow`) saindo e voltando. Fique parado uns minutos: as linhas `A/B phase` dizem quanto cada um vale. É só um teste |
| `Teste-SombrasPixelAB.cmd` | O mesmo para as sombras de lâmpada só, junto com todos os desenhos de mesh em um pixel (`-AbSkip lampskin -AbOnePixel`): diz se elas custam nos vértices (o esqueleto de novo para cada luz) ou nos pixels. É só um teste |
| `Teste-SemMesh.cmd` | Emulação de mesh desligada (teste de travamento; falta geometria) |
| `pagefile-late.ps1` | Ativa um arquivo de paginação num segundo disco que o Windows não cria no boot (veja o começo do arquivo) |

Antes de jogar numa placa lenta como a RX 580, aumente o tempo limite da GPU do Windows (`TdrDelay` e `TdrDdiDelay`,
em `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers`, 60 s): os primeiros quadros do mundo levam segundos
cada, e com os 2 s padrão o Windows reinicia a placa. E deixe RAM + arquivo de paginação somando 40 GB ou mais.

Todos os atalhos já põem até 3 GB das janelas de memória do jogo na memória da placa (`-CardWindowsMB 3072`), com o
lado do processador em memória comum, e guardam espaço para elas na placa antes das texturas (`-ReserveCard 1`): com
16 GB de RAM, a memória que o Windows deixa a placa compartilhar acabava. `-CardWindowsMB 0 -ReserveCard 0` volta ao
jeito antigo.
