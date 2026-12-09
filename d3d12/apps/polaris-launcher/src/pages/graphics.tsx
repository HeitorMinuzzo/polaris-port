import { Car, FolderOpen, Mountain, Shapes, type LucideIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Separator } from "@/components/ui/separator"
import { Slider } from "@/components/ui/slider"
import { Switch } from "@/components/ui/switch"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { api, type Patches, type Settings, type Skip } from "@/lib/api"
import { cn } from "@/lib/utils"

type Update = (change: Partial<Settings>) => void

export function GraphicsPage({ settings: s, update }: { settings: Settings; update: Update }) {
  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle>Distância e detalhe</CardTitle>
          <CardDescription>
            Os maiores ganhos de fps. Desligado, cada um fica no valor dos ajustes de qualidade do código.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-1">
          <Tuning
            icon={Mountain}
            title="Distância de detalhe"
            text='Até onde os modelos detalhados aparecem. Abaixo disso entram as versões simples, e o "pop" fica mais perto.'
            value={s.lod_metres}
            standard={97}
            min={20}
            max={400}
            step={5}
            format={(v) => `${v.toFixed(0)} m`}
            onChange={(lod_metres) => update({ lod_metres })}
          />
          <Separator />
          <Tuning
            icon={Shapes}
            title="Objetos pequenos"
            text="Quanto maior, mais cedo objetos pequenos somem com a distância. O jogo original usa 1.0."
            value={s.small_cull}
            standard={3.5}
            min={1}
            max={8}
            step={0.25}
            format={(v) => v.toFixed(2).replace(/\.?0+$/, "")}
            onChange={(small_cull) => update({ small_cull })}
          />
          <Separator />
          <Tuning
            icon={Car}
            title="Detalhe dos veículos"
            text="Quanto maior, mais simples os modelos de carro. O jogo original usa 0."
            value={s.vehicle_lod_bias}
            standard={1.5}
            min={0}
            max={3}
            step={0.25}
            format={(v) => v.toFixed(2).replace(/\.?0+$/, "")}
            onChange={(vehicle_lod_bias) => update({ vehicle_lod_bias })}
          />
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Imagem</CardTitle>
          <CardDescription>Resolução, qualidade escrita no código do jogo e passes de efeito cortados.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-6">
          <Row title="Resolução mínima" text={s.fsr ? "Com o FSR, o jogo renderiza sempre em 720p." : "A resolução dinâmica do jogo nunca desce abaixo disso."}>
            <ToggleGroup
              type="single"
              variant="outline"
              disabled={s.fsr}
              value={String(s.lowest)}
              onValueChange={(v) => v && update({ lowest: Number(v) })}
            >
              {[480, 540, 720, 1080].map((h) => (
                <ToggleGroupItem key={h} value={String(h)} className="px-3.5 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground">
                  {h}p
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Row>
          <Row title="Ajustes de qualidade" text="Árvores, água, reflexos, terreno e volumétricos mais leves, escritos no código na memória.">
            <Select value={s.patches} onValueChange={(v) => update({ patches: v as Patches })}>
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="low">Baixo (recomendado)</SelectItem>
                <SelectItem value="lowest">Mínimo, sem sombra do sol</SelectItem>
                <SelectItem value="none">Original do jogo</SelectItem>
              </SelectContent>
            </Select>
          </Row>
          {s.patches === "none" && (
            <p className="-mt-3 text-xs text-warn">Sem os ajustes, a distância volta a 1000 m e a memória pode acabar.</p>
          )}
          <Row title="Passes cortados" text="Efeitos deixados de fora: raios na pele, efeito de morte, nuvens, névoa e outros.">
            <Select value={s.skip} onValueChange={(v) => update({ skip: v as Skip })}>
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="balanced">Muitos (mais leve)</SelectItem>
                <SelectItem value="default">Padrão</SelectItem>
                <SelectItem value="clouds">Padrão, com nuvens</SelectItem>
                <SelectItem value="none">Nenhum</SelectItem>
              </SelectContent>
            </Select>
          </Row>
          <Row title="Luz da água" text="Desligada, a água fica mais escura e azul, e a placa trabalha menos.">
            <Switch checked={!s.no_water_light} onCheckedChange={(on) => update({ no_water_light: !on })} />
          </Row>
          <Row title="Sombras de personagens nas lâmpadas" text="Desligadas, personagens não fazem sombra na luz de lâmpadas (a do sol fica). Na cela eram ~25% do trabalho da placa; ainda sem teste de fps.">
            <Switch checked={!s.no_lamp_shadows} onCheckedChange={(on) => update({ no_lamp_shadows: !on })} />
          </Row>
          <Row title="Reflexo nos espelhos" text="Desligado, espelhos não mostram personagens nem objetos (~6% da placa na cela).">
            <Switch checked={!s.no_mirror} onCheckedChange={(on) => update({ no_mirror: !on })} />
          </Row>
          <Row title="Todos os reflexos de espelho" text="Desligado, corta os 703 programas de reflexo de espelho (lista do OnyxLow), não só os mais pesados.">
            <Switch checked={!s.no_reflections} onCheckedChange={(on) => update({ no_reflections: !on })} />
          </Row>
          <Row title="Resolução de saída" text="Tamanho da imagem final. 720p é o que o OnyxLow usa na RX 580; a interface pode ficar grande. Experimental aqui.">
            <Select value={String(s.output)} onValueChange={(v) => update({ output: Number(v) })}>
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="0">1080p (padrão)</SelectItem>
                <SelectItem value="936">1664 x 936</SelectItem>
                <SelectItem value="720">1280 x 720</SelectItem>
              </SelectContent>
            </Select>
          </Row>
          <Row title="Pedestres" text="Quantas pessoas o jogo gera nas ruas. Os de missão continuam.">
            <Select value={String(s.peds)} onValueChange={(v) => update({ peds: Number(v) })}>
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="100">100% (original)</SelectItem>
                <SelectItem value="75">75%</SelectItem>
                <SelectItem value="50">50%</SelectItem>
                <SelectItem value="25">25%</SelectItem>
                <SelectItem value="0">Nenhum</SelectItem>
              </SelectContent>
            </Select>
          </Row>
          <Row title="Trânsito some além de" text="Carros longe somem antes: menos CPU e menos objetos. O OnyxLow recomenda 30 m.">
            <Select value={String(s.traffic_metres)} onValueChange={(v) => update({ traffic_metres: Number(v) })}>
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="0">Original</SelectItem>
                <SelectItem value="100">100 m</SelectItem>
                <SelectItem value="60">60 m</SelectItem>
                <SelectItem value="30">30 m</SelectItem>
              </SelectContent>
            </Select>
          </Row>
          <Row title="Tamanho máximo de textura" text="Os níveis maiores das texturas ficam de fora: menos memória de vídeo, texturas de perto mais borradas.">
            <Select value={String(s.texture_max)} onValueChange={(v) => update({ texture_max: Number(v) })}>
              <SelectTrigger className="w-56">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="0">Sem limite</SelectItem>
                <SelectItem value="2048">2048</SelectItem>
                <SelectItem value="1024">1024</SelectItem>
                <SelectItem value="512">512</SelectItem>
              </SelectContent>
            </Select>
          </Row>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            AMD FSR 3 <Badge variant="secondary">opcional</Badge>
          </CardTitle>
          <CardDescription>O jogo renderiza em 720p e o FSR 3.1 da AMD aumenta para 1080p.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-6">
          <Row title="FSR 3.1" text="Precisa da amd_fidelityfx_upscaler_dx12.dll do FidelityFX SDK 2.x.">
            <Switch checked={s.fsr} onCheckedChange={(fsr) => update({ fsr })} />
          </Row>
          <Row title="Geração de quadros" text="Um quadro inventado entre cada dois: mais fluido, mas a resposta aos comandos não muda.">
            <Switch disabled={!s.fsr} checked={s.fsr && s.frame_gen} onCheckedChange={(frame_gen) => update({ frame_gen })} />
          </Row>
          <div className={cn("grid gap-2", !s.fsr && "opacity-50")}>
            <Label htmlFor="ffx">Pasta do FidelityFX</Label>
            <div className="flex gap-2">
              <Input
                id="ffx"
                disabled={!s.fsr}
                value={s.fidelityfx_dir}
                placeholder="Padrão: d3d12\amd-sdk\FidelityFX\bin"
                onChange={(e) => update({ fidelityfx_dir: e.target.value })}
                className="h-9 font-mono text-[13px]"
                spellCheck={false}
              />
              <Button
                variant="outline"
                className="h-9 gap-2"
                disabled={!s.fsr}
                onClick={() => api.pickFolder().then((d) => d && update({ fidelityfx_dir: d }))}
              >
                <FolderOpen className="size-4" /> Procurar
              </Button>
            </div>
          </div>
        </CardContent>
      </Card>
    </div>
  )
}

/** A setting's name and what it does on the left, its control on the right. */
function Row({ title, text, children }: { title: string; text: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-8">
      <div className="min-w-0">
        <div className="text-sm font-medium">{title}</div>
        <p className="mt-0.5 text-xs leading-relaxed text-muted-foreground">{text}</p>
      </div>
      <div className="shrink-0">{children}</div>
    </div>
  )
}

/** A value that is either the standard one or the user's, on a slider. */
function Tuning({
  icon: Icon,
  title,
  text,
  value,
  standard,
  min,
  max,
  step,
  format,
  onChange,
}: {
  icon: LucideIcon
  title: string
  text: string
  value: number | null
  standard: number
  min: number
  max: number
  step: number
  format: (v: number) => string
  onChange: (v: number | null) => void
}) {
  const custom = value !== null
  return (
    <div className="py-4">
      <div className="flex items-start gap-4">
        <div className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-secondary text-muted-foreground">
          <Icon className="size-4" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center justify-between gap-4">
            <div className="flex items-center gap-2 text-sm font-medium">
              {title}
              <Badge variant={custom ? "default" : "secondary"} className="tabular-nums">
                {format(value ?? standard)}
                {!custom && " · padrão"}
              </Badge>
            </div>
            <div className="flex items-center gap-2 text-xs text-muted-foreground">
              Personalizar
              <Switch checked={custom} onCheckedChange={(on) => onChange(on ? standard : null)} />
            </div>
          </div>
          <p className="mt-1 text-xs leading-relaxed text-muted-foreground">{text}</p>
          {custom && (
            <div className="mt-4 flex items-center gap-4">
              <span className="w-10 text-right text-xs tabular-nums text-muted-foreground">{format(min)}</span>
              <Slider value={[value]} min={min} max={max} step={step} onValueChange={([v]) => onChange(v)} className="flex-1" />
              <span className="w-10 text-xs tabular-nums text-muted-foreground">{format(max)}</span>
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
