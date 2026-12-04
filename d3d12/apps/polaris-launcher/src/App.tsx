import { useCallback, useEffect, useRef, useState } from "react"
import { Activity, FlaskConical, Play, SlidersHorizontal, type LucideIcon } from "lucide-react"
import { toast } from "sonner"

import { Logo } from "@/components/logo"
import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import { api, type Preset, type Settings, type Status, type View } from "@/lib/api"
import { cn } from "@/lib/utils"
import { GraphicsPage } from "@/pages/graphics"
import { PerformancePage } from "@/pages/performance"
import { PlayPage } from "@/pages/play"
import { TestsPage } from "@/pages/tests"

type Page = "play" | "graphics" | "performance" | "tests"

const PAGES: { id: Page; label: string; icon: LucideIcon; title: string; description: string }[] = [
  { id: "play", label: "Jogar", icon: Play, title: "Jogar", description: "Escolha um perfil e comece. Os detalhes ficam nas outras abas." },
  {
    id: "graphics",
    label: "Gráficos",
    icon: SlidersHorizontal,
    title: "Gráficos",
    description: "Menos detalhe ao longe é menos desenho para a CPU preparar, e mais fps.",
  },
  {
    id: "performance",
    label: "Desempenho",
    icon: Activity,
    title: "Desempenho",
    description: "O que cada execução mediu no mundo. Menus e telas de carregamento ficam de fora.",
  },
  {
    id: "tests",
    label: "Testes",
    icon: FlaskConical,
    title: "Testes",
    description: "Para caçar travamentos e defeitos. Para jogar normalmente, deixe tudo desligado.",
  },
]

export default function App() {
  const [page, setPage] = useState<Page>("play")
  const [view, setView] = useState<View | null>(null)
  const [status, setStatus] = useState<Status>({ running: false, seconds: 0, note: null, live: null })
  const saving = useRef(0)

  useEffect(() => {
    api.load().then(setView).catch((e) => toast.error(String(e)))
    api.startPage().then((asked) => {
      const pages: Record<string, Page> = { graficos: "graphics", desempenho: "performance", testes: "tests" }
      if (asked && pages[asked]) setPage(pages[asked])
    })
  }, [])

  useEffect(() => {
    let alive = true
    const tick = () =>
      api
        .status()
        .then((s) => alive && setStatus(s))
        .catch(() => {})
    tick()
    const timer = window.setInterval(tick, 1000)
    return () => {
      alive = false
      window.clearInterval(timer)
    }
  }, [])

  /** Changes the settings at once on screen, then keeps them (the last change wins). */
  const update = useCallback((change: Partial<Settings>) => {
    setView((v) => {
      if (!v) return v
      const settings = { ...v.settings, ...change }
      const ticket = ++saving.current
      api.save(settings).then((next) => ticket === saving.current && setView(next))
      return { ...v, settings }
    })
  }, [])

  const applyPreset = useCallback(
    (preset: Preset) => {
      if (!view) return
      api.applyPreset(view.settings, preset).then(setView)
    },
    [view],
  )

  const start = useCallback(() => {
    if (!view) return
    api
      .start(view.settings)
      .then(() => toast.success("Jogo iniciado", { description: "O console mostra o que foi configurado." }))
      .catch((e) => toast.error("Não deu para iniciar", { description: String(e) }))
  }, [view])

  const current = PAGES.find((p) => p.id === page)!

  return (
    <TooltipProvider delayDuration={300}>
      <div className="flex h-full bg-background text-foreground">
        <aside className="flex w-60 shrink-0 flex-col border-r border-sidebar-border bg-sidebar px-3 py-5">
          <div className="flex items-center gap-3 px-2">
            <Logo className="size-9" />
            <div className="leading-tight">
              <div className="text-[15px] font-semibold tracking-wide">Polaris</div>
              <div className="text-xs text-muted-foreground">port para PCs modestos</div>
            </div>
          </div>

          <nav className="mt-8 flex flex-col gap-1">
            {PAGES.map(({ id, label, icon: Icon }) => (
              <button
                key={id}
                onClick={() => setPage(id)}
                className={cn(
                  "group relative flex h-10 items-center gap-3 rounded-lg px-3 text-sm font-medium transition-colors",
                  page === id
                    ? "bg-sidebar-accent text-sidebar-accent-foreground"
                    : "text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground",
                )}
              >
                {page === id && <span className="absolute left-0 top-2.5 h-5 w-0.5 rounded-full bg-primary" />}
                <Icon className={cn("size-4", page === id ? "text-primary" : "opacity-80")} />
                {label}
              </button>
            ))}
          </nav>

          <div className="mt-auto space-y-3 px-2">
            <div className="flex items-center gap-2 text-sm">
              <span className="relative flex size-2.5">
                {status.running && (
                  <span className="absolute inline-flex size-full animate-ping rounded-full bg-good opacity-60" />
                )}
                <span
                  className={cn("relative inline-flex size-2.5 rounded-full", status.running ? "bg-good" : "bg-muted-foreground/50")}
                />
              </span>
              <span className={status.running ? "text-foreground" : "text-muted-foreground"}>
                {status.running ? `Rodando · ${clock(status.seconds)}` : "Parado"}
              </span>
            </div>
            <div className="text-[11px] text-muted-foreground/70">GPL-3.0 · baseado no Leonida</div>
          </div>
        </aside>

        <main className="relative flex-1 overflow-y-auto">
          <div className="pointer-events-none absolute inset-x-0 top-0 h-64 bg-[radial-gradient(ellipse_at_top,oklch(0.7_0.15_268/0.10),transparent_70%)]" />
          <div className="relative mx-auto max-w-5xl px-10 py-8">
            <header className="mb-7">
              <h1 className="text-2xl font-semibold tracking-tight">{current.title}</h1>
              <p className="mt-1 text-sm text-muted-foreground">{current.description}</p>
            </header>
            {!view ? (
              <div className="text-sm text-muted-foreground">Carregando…</div>
            ) : page === "play" ? (
              <PlayPage view={view} status={status} update={update} applyPreset={applyPreset} start={start} />
            ) : page === "graphics" ? (
              <GraphicsPage settings={view.settings} update={update} />
            ) : page === "performance" ? (
              <PerformancePage running={status.running} />
            ) : (
              <TestsPage settings={view.settings} update={update} />
            )}
          </div>
        </main>
      </div>
      <Toaster position="bottom-right" />
    </TooltipProvider>
  )
}

export function clock(seconds: number) {
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`
}
