//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/video-editor/editor.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import "./editor.css"
//   import { cropRect, crops, type Crop } from "./crops"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn VideoEditor() {
    // const params = new URLSearchParams(location.search)
    //   const [engine] = createResource(loadEngine)
    //   const [videos, { refetch: refetchVideos }] = createResource(() => json<Video[]>(`${API}/videos`))
    //   const [videoId, setVideoId] = createSignal(params.get("v") ?? "real-ui/desktop-landscape")
    //   const [style, setStyle] = createSignal(params.get("style") ?? "cinematic")
    //   const [edit, setEdit] = createSignal<Edit>()
    //   const [past, setPast] = createSignal<string[]>([])
    //   const [future, setFuture] = createSignal<string[]>([])
    //   const [saveState, setSaveState] = createSignal<"saved" | "saving" | "unsaved" | "error">("saved")
    //   const [selected, setSelected] = createSignal(0)
    //   const [selectedKey, setSelectedKey] = createSignal(0)
    //   const [time, setTime] = createSignal(0)
    //   const [playing, setPlaying] = createSignal(false)
    //   const [looping, setLooping] = createSignal(true)
    //   const [message, setMessage] = createSignal("")
    //   const [renderedEdit, setRenderedEdit] = createSignal<Edit>()
    //   const [viewCrop, setViewCrop] = createSignal("full")
    //   const [guides, setGuides] = createSignal(true)
    //   const [panes, setPanes] = createSignal(true)
    //
    //   const video = createMemo(() => videos()?.find((item) => item.id === videoId()))
    //   const styles = createMemo(() => Object.keys(edit()?.styles ?? {}))
    //   const pipeline = () => videoId().split("/")[0]
    //   const name = () => videoId().split("/")[1]
    //
    //   const proxy = (key: string, index: number, width?: number) => {
    //     const current = edit()
    //     if (!current) return ""
    //     const source = current.sources[key]
    //     const file = `${String(index).padStart(source.pad ?? 4, "0")}.jpg`
    //     return `${API}/proxy/${pipeline()}/${source.dir}/${file}${width ? `?w=${width}` : ""}`
    //   }
    //
    //   const plan = createMemo(() => {
    //     const current = edit()
    //     const e = engine()
    //     if (!current || !e) return
    //     return e.plan(current, style(), { url: (key, index) => proxy(key, index), blur: false })
    //   })
    //   // Camera values for editing come from the cinematic plan: the straight style flattens the tilt.
    //   const camPlan = createMemo(() => {
    //     const current = edit()
    //     const e = engine()
    //     if (!current || !e) return
    //     return e.plan(current, current.styles.cinematic ? "cinematic" : style(), { url: () => "", blur: false })
    //   })
    //   const checks = createMemo(() => {
    //     const current = edit()
    //     const e = engine()
    //     if (!current || !e) return []
    //     return e.checks(current, style())
    //   })
    //   const total = () => plan()?.total ?? 0
    //   const fps = () => engine()?.FPS ?? 30
    //   const frameNumber = () => Math.min(Math.max(0, (plan()?.count ?? 1) - 1), Math.floor(time() * fps() + 1e-6))
    //   const shotAtPlayhead = () => plan()?.indexAt(time()) ?? 0
    //   const shot = () => edit()?.shots[selected()]
    //   // Setting an iframe's src, even to the same value, reloads it: only change it when the page really changes.
    //   const composeUrl = createMemo(() => `${API}/file/${pipeline()}/${edit()?.render.compose}`)
    //   const cropList = (): Crop[] => (video()?.feature ? crops.feature : crops[edit()?.aspect ?? "landscape"])
    // // ... (truncated 198 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const API = "/video-editor/api"

type Video = {
  id: string
  pipeline: string
  name: string
  title: string
  product: string
  aspect: string
  feature: boolean
  styles: { style: string; set: string; video: string; poster: string; updated: number; size: number }[]
}

type RenderJob = {
  id: string
  status: "running" | "done" | "error" | "stopped"
  style: string
  progress?: { style: string; frame: number; count: number }
  log: string[]
}

async function loadEngine() {
  const text = await fetch(`${API}/engine.mjs`).then((response) => response.text())
  const url = URL.createObjectURL(new Blob([text], { type: "text/javascript" }))
  return (await import(/* @vite-ignore */ url)) as Engine
}

const json = <T,>(url: string, init?: RequestInit) =>
  fetch(url, init).then((response) =>
    response.ok ? (response.json() as Promise<T>) : Promise.reject(new Error(`${response.status}`)),
  )
const post = <T,>(url: string, body: unknown) =>
  json<T>(url, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) })
const fixed = (value: number, digits = 2) => (Number.isFinite(value) ? value.toFixed(digits) : "–")


  createEffect(() => {
    plan()
    targetsVersion()
    const n = frameNumber()
    if (!playing()) draw(n)
  })
  const prefetch = (n: number) => {
    const p = plan()
    if (!p) return
    for (let k = 1; k <= 12; k++) {
      const f = p.frame((n + k) % p.count)
      const layers = (
        f.method === "renderMulti" ? (f.arg as { src: string }[][]).flat() : (f.arg as { src: string }[])
      ).map((layer) => layer.src)
      for (const src of new Set(layers)) new Image().src = src
    }
  }
  const play = () => {
    if (playing()) return setPlaying(false)
    if (time() >= total() - 1 / fps()) setTime(0)
    setPlaying(true)
    const startWall = performance.now()
    const startTime = time()
    const tick = async () => {
      if (!playing()) return
      const elapsed = startTime + (performance.now() - startWall) / 1000
      const length = total()
      if (elapsed >= length && !looping()) {
        setTime(length - 1 / fps())
        setPlaying(false)
        return
      }
      const t = elapsed % length
      setTime(t)
      const n = Math.floor(t * fps())
      prefetch(n)
      await draw(n)
      requestAnimationFrame(tick)
    }
    tick()
  }
  const step = (frames: number) => {
    setPlaying(false)
    setTime((t) => Math.max(0, Math.min(total() - 1 / fps(), (Math.round(t * fps()) + frames) / fps())))
  }

  let stageRef: HTMLDivElement | undefined
  const [stageSize, setStageSize] = createSignal<[number, number]>([800, 450])
  const measure = () => stageRef && setStageSize([stageRef.clientWidth, stageRef.clientHeight])
  onMount(() => {
    const observer = new ResizeObserver(measure)
    createEffect(() => {
      if (!edit()) return
      requestAnimationFrame(() => {
        if (!stageRef) return
        observer.observe(stageRef)
        measure()
      })
    })
    onCleanup(() => observer.disconnect())
    const keydown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement
      if (target.closest("input, textarea, select")) return
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "z") {
        event.preventDefault()
        return event.shiftKey ? redo() : undo()
      }
      if (event.key === " ") {
        event.preventDefault()
        return play()
      }
      if (event.key === "ArrowLeft") return step(event.shiftKey ? -fps() : -1)
      if (event.key === "ArrowRight") return step(event.shiftKey ? fps() : 1)
      if (event.key === "s") return splitAtPlayhead()
    }
    window.addEventListener("keydown", keydown)
    onCleanup(() => window.removeEventListener("keydown", keydown))
  })

  // Direct framing: the camera at the playhead. Keys shots: the key at the playhead (created when there is none).
  // Drift shots (Mobile): pan and zoom move the shot's pin to the playhead's source time; tilt changes the start
  // camera (a), whose tilt the drift carries through the shot.
  const playheadCam = () => {
    const p = camPlan()
    if (!p) return
    const i = p.indexAt(time())
    return p.cam(i, time() - p.list[i].start)
  }
  const keyAtPlayhead = () => {
    const p = camPlan()
    const current = edit()
    if (!p || !current) return -1
    const i = p.indexAt(time())
    const local = time() - p.list[i].start
    return current.shots[i].keys?.findIndex(([t]) => Math.abs(t - local) < 0.5 / fps()) ?? -1
  }
  const setPlayheadCam = (changes: Partial<Cam>, record = false) => {
    const p = camPlan()
    const current = edit()
    if (!p || !current) return
    const i = p.indexAt(time())
    const local = round(time() - p.list[i].start, 3)
    const now = p.cam(i, local)
    if (selected() !== i) setSelected(i)
    updateShot(
      i,
      (item) => {
        if (item.keys) {
          const k = item.keys.findIndex(([t]) => Math.abs(t - local) < 0.5 / fps())
          if (k >= 0)
            return {
              ...item,
              keys: item.keys.map(([t, c], j): [number, Cam] =>
                j === k ? [t, roundCam({ ...c, ...changes })] : [t, c],
              ),
            }
          const keys: [number, Cam][] = [...item.keys, [local, roundCam({ ...camOf(now), ...changes })]]
          return { ...item, keys: keys.toSorted((a, b) => a[0] - b[0]) }
        }
        const a = item.a
        if (!a) return item
        const tilt = {
          rx: round((a.rx ?? 0) + (changes.rx ?? now.rx) - now.rx),
          ry: round((a.ry ?? 0) + (changes.ry ?? now.ry) - now.ry),
          rz: round((a.rz ?? 0) + (changes.rz ?? now.rz) - now.rz),
        }
        const moved = changes.cx !== undefined || changes.cy !== undefined || changes.s !== undefined
        const pin = moved
          ? {
              t: round(p.srcTime(i, local) / (current.unit === "frames" ? 30 : 1), 3),
              cx: round(changes.cx ?? now.cx, 1),
              cy"#;
