import { useState } from "react"
import {
  Check,
  ChevronRight,
  Copy,
  Cpu,
  FolderOpen,
  Gauge,
  Layers,
  Loader2,
  Play,
  Scale,
  Sparkles,
  Timer,
  TriangleAlert,
  Zap,
  type LucideIcon,
} from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { api, fpsTone, type Preset, type Settings, type Status, type View } from "@/lib/api"
import { cn } from "@/lib/utils"

const PRESETS: { id: Preset; icon: LucideIcon; title: string; text: string; facts: string[] }[] = [
  {
    id: "performance",
    icon: Zap,
    title: "Desempenho",
    text: "O máximo de fps: menos detalhe ao longe e mais passes cortados.",
    facts: ["Detalhe até 50 m", "Sem luz da água", "Mínimo 480p"],
  },
  {
    id: "balanced",
    icon: Scale,
    title: "Equilibrado",
    text: "O mesmo dos launchers .cmd, testado no RX 580.",
    facts: ["Detalhe até 97 m", "Cortes padrão", "Mínimo 540p"],
  },
  {
    id: "quality",
    icon: Sparkles,
    title: "Qualidade",
    text: "Mais bonito e mais pesado: nuvens e névoa de volta.",
    facts: ["Detalhe até 200 m", "Com nuvens", "Mínimo 720p"],
  },
]

const PRESET_NAMES: Record<Preset, string> = { performance: "Desempenho", balanced: "Equilibrado", quality: "Qualidade" }
const WAVES = { shared: "Ondas de 32 juntas", pairs: "Ondas de 32 em pares", off: "Ondas de 32 recusadas" }

export function PlayPage({
  view,
  status,
  update,
  applyPreset,
  start,
}: {
  view: View
  status: Status
  update: (change: Partial<Settings>) => void
  applyPreset: (preset: Preset) => void
  start: () => void
}) {
  const { settings, preset, problem } = view
  const live = status.running ? status.live : null

  return (
    <div className="space-y-8">
      <Card className="relative overflow-hidden border-primary/15 py-0">
        <div className="pointer-events-none absolute -right-24 -top-24 size-72 rounded-full bg-primary/15 blur-3xl" />
        <CardContent className="relative flex items-center gap-8 p-7">
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">
              {status.running ? (
                <>
                  <span className="size-1.5 rounded-full bg-good" /> Em jogo há {Math.floor(status.seconds / 60)} min
                </>
              ) : problem ? (
                <>
                  <TriangleAlert className="size-3.5 text-warn" /> Falta configurar
                </>
              ) : (
                <>
                  <Check className="size-3.5 text-good" /> Tudo pronto
                </>
              )}
            </div>
            <h2 className="mt-2 text-3xl font-semibold tracking-tight">
              {status.running ? "O jogo está rodando" : problem ? "Quase lá" : "Pronto para jogar"}
            </h2>
            <div className="mt-4 flex flex-wrap gap-2">
              <Badge variant="secondary">{preset ? PRESET_NAMES[preset] : "Personalizado"}</Badge>
              <Badge variant="secondary">Detalhe até {settings.lod_metres ?? 97} m</Badge>
              <Badge variant="secondary">{WAVES[settings.wave32]}</Badge>
              {settings.fsr && <Badge variant="secondary">FSR 3{settings.frame_gen ? " + geração de quadros" : ""}</Badge>}
            </div>
            {problem && <p className="mt-4 text-sm text-warn">{problem}</p>}
          </div>
          <Button
            size="lg"
            disabled={!!problem || status.running}
            onClick={start}
            className="h-14 shrink-0 gap-3 rounded-xl px-9 text-base font-semibold shadow-[0_8px_30px_-6px] shadow-primary/50 transition-all hover:-translate-y-0.5 hover:shadow-primary/70"
          >
            {status.running ? <Loader2 className="size-5 animate-spin" /> : <Play className="size-5 fill-current" />}
            {status.running ? "Rodando" : "Jogar"}
          </Button>
        </CardContent>
        {status.running && (
          <div className="relative grid grid-cols-4 divide-x divide-border border-t border-border bg-background/30">
            <LiveStat icon={Gauge} label="fps agora" value={live ? live.fps.toFixed(1) : "—"} tone={live ? fpsTone(live.fps) : ""} />
            <LiveStat icon={Timer} label="por quadro" value={live ? `${live.ms.toFixed(0)} ms` : "—"} />
            <LiveStat icon={Cpu} label="preparo na CPU" value={live ? `${live.preparing.toFixed(0)} ms` : "—"} />
            <LiveStat icon={Layers} label="desenhos" value={live ? String(live.draws) : "—"} />
          </div>
        )}
      </Card>

      <section>
        <h3 className="mb-3 text-sm font-medium text-muted-foreground">Perfil</h3>
        <div className="grid grid-cols-3 gap-4">
          {PRESETS.map(({ id, icon: Icon, title, text, facts }) => {
            const selected = preset === id
            return (
              <button
                key={id}
                onClick={() => applyPreset(id)}
                className={cn(
                  "group rounded-xl border bg-card p-5 text-left transition-all hover:-translate-y-0.5 hover:border-primary/40",
                  selected ? "border-primary/70 ring-1 ring-primary/40" : "border-border",
                )}
              >
                <div className="flex items-center justify-between">
                  <div
                    className={cn(
                      "flex size-9 items-center justify-center rounded-lg",
                      selected ? "bg-primary text-primary-foreground" : "bg-secondary text-muted-foreground group-hover:text-foreground",
                    )}
                  >
                    <Icon className="size-4.5" />
                  </div>
                  {selected && <Check className="size-4 text-primary" />}
                </div>
                <div className="mt-4 font-semibold">{title}</div>
                <p className="mt-1 text-[13px] leading-relaxed text-muted-foreground">{text}</p>
                <ul className="mt-4 space-y-1.5">
                  {facts.map((f) => (
                    <li key={f} className="flex items-center gap-2 text-xs text-muted-foreground">
                      <span className="size-1 rounded-full bg-primary/70" />
                      {f}
                    </li>
                  ))}
                </ul>
              </button>
            )
          })}
        </div>
      </section>

      <Card>
        <CardHeader>
          <CardTitle>Arquivos</CardTitle>
          <CardDescription>Onde estão o jogo e o polaris-port. Encontrados sozinhos na primeira abertura.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-5">
          <PathField
            id="exe"
            label="Executável do jogo"
            value={settings.game_exe}
            onChange={(game_exe) => update({ game_exe })}
            onPick={() => api.pickFile().then((f) => f && update({ game_exe: f }))}
          />
          <PathField
            id="repo"
            label="Pasta d3d12 do polaris-port"
            value={settings.repo}
            onChange={(repo) => update({ repo })}
            onPick={() =>
              api.pickFolder().then((d) => {
                if (d) api.findRepoAt(d).then((repo) => update({ repo }))
              })
            }
          />
          <div className="flex items-center justify-between rounded-lg border border-border bg-background/40 px-4 py-3">
            <div>
              <Label htmlFor="keep">Manter o console aberto</Label>
              <p className="mt-0.5 text-xs text-muted-foreground">Para ler o que o script disse quando o jogo fechar.</p>
            </div>
            <Switch id="keep" checked={settings.keep_console} onCheckedChange={(keep_console) => update({ keep_console })} />
          </div>
          <CommandPreview command={view.command} />
        </CardContent>
      </Card>
    </div>
  )
}

function LiveStat({ icon: Icon, label, value, tone }: { icon: LucideIcon; label: string; value: string; tone?: string }) {
  return (
    <div className="flex items-center gap-3 px-6 py-4">
      <Icon className="size-4 text-muted-foreground" />
      <div>
        <div className={cn("text-lg font-semibold tabular-nums", tone)}>{value}</div>
        <div className="text-xs text-muted-foreground">{label}</div>
      </div>
    </div>
  )
}

function PathField({
  id,
  label,
  value,
  onChange,
  onPick,
}: {
  id: string
  label: string
  value: string
  onChange: (v: string) => void
  onPick: () => void
}) {
  return (
    <div className="grid gap-2">
      <Label htmlFor={id}>{label}</Label>
      <div className="flex gap-2">
        <Input id={id} value={value} onChange={(e) => onChange(e.target.value)} className="h-9 font-mono text-[13px]" spellCheck={false} />
        <Button variant="outline" className="h-9 gap-2" onClick={onPick}>
          <FolderOpen className="size-4" /> Procurar
        </Button>
      </div>
    </div>
  )
}

function CommandPreview({ command }: { command: string }) {
  const [open, setOpen] = useState(false)
  const [copied, setCopied] = useState(false)
  return (
    <div>
      <button
        onClick={() => setOpen(!open)}
        className="flex items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground"
      >
        <ChevronRight className={cn("size-4 transition-transform", open && "rotate-90")} />
        Comando que será executado
      </button>
      {open && (
        <div className="relative mt-3 rounded-lg border border-border bg-background/60 p-4 pr-12">
          <code className="block whitespace-pre-wrap break-all font-mono text-xs leading-relaxed text-muted-foreground">{command}</code>
          <Button
            size="icon-sm"
            variant="ghost"
            className="absolute right-2 top-2"
            onClick={() => {
              navigator.clipboard.writeText(command)
              setCopied(true)
              window.setTimeout(() => setCopied(false), 1500)
            }}
          >
            {copied ? <Check className="size-3.5 text-good" /> : <Copy className="size-3.5" />}
          </Button>
        </div>
      )}
    </div>
  )
}
