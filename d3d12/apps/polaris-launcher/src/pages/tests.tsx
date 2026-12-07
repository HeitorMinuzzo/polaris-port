import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Switch } from "@/components/ui/switch"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import type { AbDetail, AbPasses, Settings, Wave32 } from "@/lib/api"

type Update = (change: Partial<Settings>) => void
type Flag = "no_emu_draw" | "no_emu_indirect" | "mesh_one_pixel" | "loop_limit" | "in_place" | "short_lists" | "measure" | "card_timing"

const WAVES: Record<Wave32, string> = {
  shared: "Duas ondas do console numa onda de 64 da placa. É o que traz o mundo de volta.",
  pairs: "Como \"juntas\", mas cada onda fica nas suas 32 lanes, como no console. Ainda dá piscadas brancas.",
  off: "Sem elas, o mundo fica preto debaixo do HUD. Só para teste.",
}

type Trial = "mesh_vs_skip" | "mesh_indexed" | "heap_first_lane" | "short_shader_wait" | "residency_priority"

const TRIALS: { key: Trial; title: string; text: string; fresh?: boolean }[] = [
  {
    key: "mesh_indexed",
    title: "Mesh indexado",
    text: "Desenhos de mesh emulados viram desenhos indexados: o shader de vértice roda uma vez por vértice. Veja se falta ou estica geometria.",
    fresh: true,
  },
  {
    key: "mesh_vs_skip",
    title: "Pular triângulos descartados",
    text: "O shader de vértice dos meshes emulados não lê nada dos triângulos descartados.",
    fresh: true,
  },
  {
    key: "heap_first_lane",
    title: "Índice por onda",
    text: "Pixel shaders leem o índice de textura uma vez por onda (do larp-amd).",
    fresh: true,
  },
  {
    key: "residency_priority",
    title: "Prioridade na VRAM",
    text: "Com a placa cheia, o Windows tira primeiro texturas paradas e mantém os render targets (do larp).",
  },
  {
    key: "short_shader_wait",
    title: "Espera curta de shaders",
    text: "Cada quadro espera só 8 ms por shaders novos: menos engasgos, coisas aparecem um instante depois.",
  },
]

const AB: Record<AbDetail, string> = {
  off: "Desligado.",
  lod: "A distância dos modelos troca entre 50 m e 1000 m a cada 20 s, na mesma partida. Fique parado olhando uma rua.",
  cull: "O corte de objetos pequenos troca entre 1 e 16 a cada 20 s, na mesma partida.",
}

const AB_PASSES: Record<AbPasses, string> = {
  off: "Desligada.",
  shadows: "A cada 10 s as sombras de personagens nas lâmpadas, o espelho, os dois ou nenhum saem. Fique parado na cela uns 10 minutos.",
  pixels: "As sombras nas lâmpadas saem ou ficam, e os desenhos de mesh pintam um pixel ou a tela: diz se custam nos vértices ou nos pixels.",
  indexed: "Os desenhos de mesh emulados trocam entre indexado e normal a cada 10 s, no mesmo lugar. Se algo sumir ou esticar em metade do tempo, é o indexado.",
}

const FLAGS: { key: Flag; title: string; text: string; slow?: boolean }[] = [
  { key: "no_emu_draw", title: "Sem desenho emulado", text: "A emulação de mesh calcula, mas não desenha." },
  { key: "no_emu_indirect", title: "Sem execuções indiretas", text: "Emulação de mesh ligada, sem as execuções indiretas." },
  { key: "mesh_one_pixel", title: "Mesh de 1 pixel", text: "Desenhos de mesh rodam os shaders, mas pintam só um pixel." },
  { key: "loop_limit", title: "Laços curtos", text: "Laços dos shaders cortados em 4096 voltas. Retraduz os shaders." },
  { key: "in_place", title: "Sem cópia de memória", text: "Experimental: usa menos RAM." },
  { key: "short_lists", title: "Listas curtas", text: "Alocadores de comandos renovados a cada 5 s em vez de 30." },
  { key: "measure", title: "Medir", text: "Linhas do tempo e profiler na pasta dos logs. O fps dessa execução não vale.", slow: true },
  { key: "card_timing", title: "Cronometrar a placa", text: "Cada comando cronometrado na placa. Bem mais lento.", slow: true },
]

export function TestsPage({ settings: s, update }: { settings: Settings; update: Update }) {
  const on = FLAGS.filter((f) => s[f.key]).length
  const trying = TRIALS.filter((t) => s[t.key]).length + (s.ab_detail !== "off" ? 1 : 0) + (s.ab_passes !== "off" ? 1 : 0)
  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            Otimizações em teste {trying > 0 && <Badge>{trying} ligada{trying > 1 ? "s" : ""}</Badge>}
          </CardTitle>
          <CardDescription>Ligue uma de cada vez e compare o fps com tudo desligado, parado no mesmo lugar.</CardDescription>
        </CardHeader>
        <CardContent className="divide-y divide-border">
          {TRIALS.map(({ key, title, text, fresh }) => (
            <label key={key} className="flex cursor-pointer items-center justify-between gap-6 py-3.5 first:pt-0">
              <div>
                <div className="flex items-center gap-2 text-sm font-medium">
                  {title}
                  {fresh && (
                    <Badge variant="outline" className="text-[10px] text-warn">
                      retraduz shaders
                    </Badge>
                  )}
                </div>
                <p className="mt-0.5 text-xs text-muted-foreground">{text}</p>
              </div>
              <Switch checked={s[key]} onCheckedChange={(v) => update({ [key]: v })} />
            </label>
          ))}
          <div className="space-y-3 pt-3.5">
            <div className="text-sm font-medium">Comparação A/B de detalhe</div>
            <ToggleGroup type="single" variant="outline" value={s.ab_detail} onValueChange={(v) => v && update({ ab_detail: v as AbDetail })}>
              {(
                [
                  ["off", "Desligada"],
                  ["lod", "Distância"],
                  ["cull", "Objetos pequenos"],
                ] as const
              ).map(([value, label]) => (
                <ToggleGroupItem key={value} value={value} className="px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground">
                  {label}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
            <p className="text-xs text-muted-foreground">{AB[s.ab_detail]}</p>
          </div>
          <div className="space-y-3 pt-3.5">
            <div className="text-sm font-medium">Comparação A/B de sombras, espelho e mesh</div>
            <ToggleGroup type="single" variant="outline" value={s.ab_passes} onValueChange={(v) => v && update({ ab_passes: v as AbPasses })}>
              {(
                [
                  ["off", "Desligada"],
                  ["shadows", "Sombras e espelho"],
                  ["pixels", "Vértices x pixels"],
                  ["indexed", "Mesh indexado"],
                ] as const
              ).map(([value, label]) => (
                <ToggleGroupItem key={value} value={value} className="px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground">
                  {label}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
            <p className="text-xs text-muted-foreground">{AB_PASSES[s.ab_passes]}</p>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Ondas de 32</CardTitle>
          <CardDescription>Como rodam os shaders do TAA, da água e das sondas de luz numa placa de 64 lanes.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <ToggleGroup type="single" variant="outline" value={s.wave32} onValueChange={(v) => v && update({ wave32: v as Wave32 })}>
            {(
              [
                ["shared", "Juntas (padrão)"],
                ["pairs", "Em pares (novo)"],
                ["off", "Recusadas"],
              ] as const
            ).map(([value, label]) => (
              <ToggleGroupItem key={value} value={value} className="px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground">
                {label}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <p className="text-xs text-muted-foreground">{WAVES[s.wave32]}</p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            Diagnóstico {on > 0 && <Badge>{on} ligado{on > 1 ? "s" : ""}</Badge>}
          </CardTitle>
          <CardDescription>Cada um isola uma parte do jogo, para achar a causa de um travamento.</CardDescription>
        </CardHeader>
        <CardContent className="divide-y divide-border">
          {FLAGS.map(({ key, title, text, slow }) => (
            <label key={key} className="flex cursor-pointer items-center justify-between gap-6 py-3.5 first:pt-0 last:pb-0">
              <div>
                <div className="flex items-center gap-2 text-sm font-medium">
                  {title}
                  {slow && (
                    <Badge variant="outline" className="text-[10px] text-warn">
                      lento
                    </Badge>
                  )}
                </div>
                <p className="mt-0.5 text-xs text-muted-foreground">{text}</p>
              </div>
              <Switch checked={s[key]} onCheckedChange={(v) => update({ [key]: v })} />
            </label>
          ))}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Registro</CardTitle>
        </CardHeader>
        <CardContent className="divide-y divide-border">
          <label className="flex cursor-pointer items-center justify-between gap-6 pb-3.5">
            <div>
              <div className="text-sm font-medium">Gravar log</div>
              <p className="mt-0.5 text-xs text-muted-foreground">Necessário para a aba Desempenho e o fps ao vivo.</p>
            </div>
            <Switch checked={s.log} onCheckedChange={(log) => update({ log })} />
          </label>
          <label className="flex cursor-pointer items-center justify-between gap-6 pt-3.5">
            <div>
              <div className="text-sm font-medium">Reserva de memória de rascunho</div>
              <p className="mt-0.5 text-xs text-muted-foreground">O padrão dos launchers .cmd.</p>
            </div>
            <Switch checked={s.scratch_floor} onCheckedChange={(scratch_floor) => update({ scratch_floor })} />
          </label>
        </CardContent>
      </Card>
    </div>
  )
}
