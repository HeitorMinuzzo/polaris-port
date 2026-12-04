import { useCallback, useEffect, useMemo, useState } from "react"
import { Cpu, FolderOpen, Gauge, Layers, RefreshCw, Timer, TrendingDown, type LucideIcon } from "lucide-react"
import { Area, AreaChart, CartesianGrid, ReferenceLine, XAxis, YAxis } from "recharts"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@/components/ui/chart"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { api, fpsTone, type RunEntry, type RunView, type Sample } from "@/lib/api"
import { cn } from "@/lib/utils"

export function PerformancePage({ running }: { running: boolean }) {
  const [runs, setRuns] = useState<RunEntry[]>([])
  const [path, setPath] = useState<string | null>(null)
  const [run, setRun] = useState<RunView | null>(null)

  const refresh = useCallback(() => {
    api.runs().then((list) => {
      setRuns(list)
      setPath((p) => (p && list.some((r) => r.path === p) ? p : (list[0]?.path ?? null)))
    })
  }, [])

  useEffect(refresh, [refresh])
  // While the game runs, its log grows: read it again every few seconds.
  useEffect(() => {
    if (!path) return setRun(null)
    let alive = true
    const read = () => api.run(path).then((r) => alive && setRun(r)).catch(() => {})
    read()
    const timer = running ? window.setInterval(read, 3000) : undefined
    return () => {
      alive = false
      window.clearInterval(timer)
    }
  }, [path, running])

  const sum = run?.summary
  return (
    <div className="space-y-6">
      <div className="flex items-center gap-2">
        <Select value={path ?? undefined} onValueChange={setPath}>
          <SelectTrigger className="w-72">
            <SelectValue placeholder="Nenhuma execução" />
          </SelectTrigger>
          <SelectContent>
            {runs.map((r, i) => (
              <SelectItem key={r.path} value={r.path}>
                Execução de {r.label}
                {i === 0 && " (última)"}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Button variant="outline" size="icon" className="size-9" onClick={refresh} aria-label="Atualizar">
          <RefreshCw className="size-4" />
        </Button>
        <Button variant="ghost" className="ml-auto h-9 gap-2 text-muted-foreground" onClick={() => api.openLogs()}>
          <FolderOpen className="size-4" /> Pasta dos logs
        </Button>
      </div>

      {!run ? (
        <Empty text="Nenhum log ainda. Jogue uma vez com o log ligado (aba Testes)." />
      ) : !sum ? (
        <Empty text="Essa execução não chegou ao mundo." />
      ) : (
        <>
          <div className="grid grid-cols-5 gap-4">
            <Stat icon={Gauge} label="fps (mediana)" value={sum.fps_median.toFixed(1)} tone={fpsTone(sum.fps_median)} />
            <Stat icon={TrendingDown} label="fps nos piores 10%" value={sum.fps_low.toFixed(1)} tone={fpsTone(sum.fps_low)} />
            <Stat icon={Timer} label="por quadro" value={`${sum.ms_median.toFixed(0)} ms`} />
            <Stat icon={Cpu} label="preparo na CPU" value={`${sum.preparing_median.toFixed(0)} ms`} tone="text-warn" />
            <Stat icon={Layers} label="desenhos por quadro" value={sum.draws_median.toLocaleString("pt-BR")} />
          </div>

          <Card>
            <CardHeader>
              <CardTitle>Quadros por segundo</CardTitle>
              <CardDescription>
                {sum.seconds} segundos no mundo. A linha tracejada é a mediana.
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Timeline samples={run.world} field="fps" unit="fps" color="var(--chart-1)" median={sum.fps_median} />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Preparo na CPU por quadro</CardTitle>
              <CardDescription>
                É {Math.round((sum.preparing_median / Math.max(sum.ms_median, 1)) * 100)}% do quadro. Quanto maior, mais a CPU
                segura o jogo, e mais ajuda diminuir a distância de detalhe.
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Timeline samples={run.world} field="preparing" unit="ms" color="var(--chart-2)" median={sum.preparing_median} />
            </CardContent>
          </Card>
          <p className="truncate text-xs text-muted-foreground/70">{run.path}</p>
        </>
      )}
    </div>
  )
}

function Stat({ icon: Icon, label, value, tone }: { icon: LucideIcon; label: string; value: string; tone?: string }) {
  return (
    <Card className="gap-0 py-4">
      <CardContent className="px-4">
        <div className="flex items-center justify-between text-xs text-muted-foreground">
          {label}
          <Icon className="size-3.5" />
        </div>
        <div className={cn("mt-2 text-2xl font-semibold tabular-nums tracking-tight", tone)}>{value}</div>
      </CardContent>
    </Card>
  )
}

function Empty({ text }: { text: string }) {
  return (
    <Card>
      <CardContent className="py-16 text-center text-sm text-muted-foreground">{text}</CardContent>
    </Card>
  )
}

/** One figure of the run over time. The scale follows the 95th percentile, so one hitch does not flatten the rest. */
function Timeline({
  samples,
  field,
  unit,
  color,
  median,
}: {
  samples: Sample[]
  field: "fps" | "preparing"
  unit: string
  color: string
  median: number
}) {
  const config = { value: { label: unit, color } } satisfies ChartConfig
  const { data, top } = useMemo(() => {
    const start = samples[0]?.at ?? 0
    const values = samples.map((s) => Number(s[field].toFixed(1)))
    const sorted = [...values].sort((a, b) => a - b)
    const p95 = sorted[Math.floor((sorted.length - 1) * 0.95)] ?? 1
    const top = Math.ceil(Math.max(p95, 1) * 1.3)
    // Drawn flat at the top past it; the tooltip still says the real value.
    const data = samples.map((s, i) => ({ t: Math.round(s.at - start), value: Math.min(values[i], top), real: values[i] }))
    return { data, top }
  }, [samples, field])
  const id = `fill-${field}`
  return (
    <ChartContainer config={config} className="aspect-auto h-56 w-full">
      <AreaChart data={data} margin={{ left: 0, right: 8, top: 8 }}>
        <defs>
          <linearGradient id={id} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="var(--color-value)" stopOpacity={0.35} />
            <stop offset="100%" stopColor="var(--color-value)" stopOpacity={0.02} />
          </linearGradient>
        </defs>
        <CartesianGrid vertical={false} strokeDasharray="3 3" />
        <XAxis
          dataKey="t"
          tickLine={false}
          axisLine={false}
          tickMargin={8}
          minTickGap={40}
          tickFormatter={(t: number) => `${Math.floor(t / 60)}:${String(t % 60).padStart(2, "0")}`}
        />
        <YAxis tickLine={false} axisLine={false} width={36} domain={[0, top]} />
        <ReferenceLine y={median} stroke="var(--color-value)" strokeDasharray="4 4" strokeOpacity={0.6} />
        <ChartTooltip
          cursor={{ stroke: "var(--border)" }}
          content={
            <ChartTooltipContent
              indicator="line"
              formatter={(_, __, item) => (
                <span className="font-mono font-medium tabular-nums text-foreground">
                  {item.payload.real} {unit}
                </span>
              )}
              labelFormatter={(_, p) => {
                const t = Number(p?.[0]?.payload?.t ?? 0)
                return `${Math.floor(t / 60)} min ${t % 60} s`
              }}
            />
          }
        />
        <Area dataKey="value" type="monotoneX" stroke="var(--color-value)" strokeWidth={2} fill={`url(#${id})`} isAnimationActive={false} />
      </AreaChart>
    </ChartContainer>
  )
}
