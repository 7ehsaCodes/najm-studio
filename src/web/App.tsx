import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import { DenebEditor } from "./DenebEditor";
import { readSettings, Titlebar, writeSettings, type Settings } from "./Titlebar";
import { UpdateNotice, UpdateTile, useUpdates } from "./Updates";
import { AboutTile } from "./Credits";
import { ImageScale } from "./controls";
import { Gallery, type Filters } from "./Gallery";
import { newPeriodDraft, Periods } from "./Periods";
import { SvgEditor } from "./SvgEditor";
import { newDenebDraft, newSvgDraft, type DenebDraft, type SvgDraft } from "./drafts";
import { studioError, type Catalogue, type StudioEngine } from "./engine";

const tools = [["svg", "SVG"], ["periods", "Périodes"], ["deneb", "Deneb"]] as const;
type Tool = typeof tools[number][0];
type GalleryKind = Exclude<Tool, "periods">;

const deviceScale = () => window.devicePixelRatio || 1;

function subscribeDeviceScale(update: () => void) {
  let resolution = matchMedia(`(resolution: ${deviceScale()}dppx)`);
  function changed() {
    resolution.removeEventListener("change", changed);
    resolution = matchMedia(`(resolution: ${deviceScale()}dppx)`);
    resolution.addEventListener("change", changed);
    update();
  }
  resolution.addEventListener("change", changed);
  window.addEventListener("resize", changed);
  return () => {
    resolution.removeEventListener("change", changed);
    window.removeEventListener("resize", changed);
  };
}

export function App({ engine }: { engine: StudioEngine }) {
  const [settings, setSettings] = useState<Settings>(() => readSettings(globalThis.localStorage));
  const { theme, zoom } = settings;
  const [catalogue, setCatalogue] = useState<Catalogue>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const [tool, setTool] = useState<Tool>("svg");
  const [templateId, setTemplateId] = useState("");
  const scroller = useRef<HTMLDivElement>(null);
  const updates = useUpdates();
  const dpi = useSyncExternalStore(subscribeDeviceScale, deviceScale);
  const [filters, setFilters] = useState<Record<GalleryKind, Filters>>({
    svg: { search: "", category: "" }, deneb: { search: "", category: "" },
  });
  const [svg, setSvg] = useState<Record<string, SvgDraft>>({});
  const [deneb, setDeneb] = useState<Record<string, DenebDraft>>({});
  const [periods, setPeriods] = useState<ReturnType<typeof newPeriodDraft>>();
  const destination = useRef<{ id: string; scroll: number } | undefined>(undefined);
  const galleryScroll = useRef(0);

  useEffect(() => {
    let current = true;
    engine.catalogue().then(
      (result) => {
        if (current) {
          setCatalogue(result);
          setPeriods((existing) => existing ?? newPeriodDraft(result.periods));
        }
      },
      (failure: unknown) => { if (current) setError(studioError(failure).message); },
    );
    return () => { current = false; };
  }, [engine, attempt]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    writeSettings(globalThis.localStorage, settings);
  }, [settings, theme]);

  useLayoutEffect(() => {
    const target = destination.current;
    if (target) {
      document.getElementById(target.id)?.focus({ preventScroll: true });
      scroller.current?.scrollTo(0, target.scroll);
      destination.current = undefined;
    }
  }, [tool, templateId]);

  function open(id: string) {
    const svgTemplate = tool === "svg" && catalogue?.svg.find((item) => item.id === id);
    const denebTemplate = tool === "deneb" && catalogue?.deneb.find((item) => item.id === id);
    if (svgTemplate && !svg[id]) setSvg((previous) => ({ ...previous, [id]: newSvgDraft(svgTemplate) }));
    if (denebTemplate && !deneb[id]) setDeneb((previous) => ({ ...previous, [id]: newDenebDraft(denebTemplate) }));
    galleryScroll.current = scroller.current?.scrollTop ?? 0;
    destination.current = { id: "working-heading", scroll: 0 };
    setTemplateId(id);
  }
  function goBack() {
    destination.current = { id: `model-${tool}-${templateId}`, scroll: galleryScroll.current };
    setTemplateId("");
  }

  const svgTemplate = tool === "svg" ? catalogue?.svg.find((item) => item.id === templateId) : undefined;
  const denebTemplate = tool === "deneb" ? catalogue?.deneb.find((item) => item.id === templateId) : undefined;
  let workspace;
  if (catalogue) {
    if (tool === "periods" && periods) {
      workspace = <Periods draft={periods} onDraft={setPeriods} engine={engine} maxDays={catalogue.maxPeriodDays} />;
    } else if (svgTemplate && svg[svgTemplate.id]) {
      workspace = <SvgEditor key={svgTemplate.id} template={svgTemplate} catalogue={catalogue}
        draft={svg[svgTemplate.id]} theme={theme} engine={engine} back={goBack}
        onDraft={(draft) => setSvg((previous) => ({ ...previous, [svgTemplate.id]: draft }))} />;
    } else if (denebTemplate && deneb[denebTemplate.id]) {
      workspace = <DenebEditor key={denebTemplate.id} template={denebTemplate}
        draft={deneb[denebTemplate.id]} theme={theme} engine={engine} back={goBack}
        onDraft={(draft) => setDeneb((previous) => ({ ...previous, [denebTemplate.id]: draft }))} />;
    } else if (tool !== "periods") {
      workspace = <Gallery kind={tool} catalogue={catalogue} theme={theme} engine={engine} onOpen={open}
        filters={filters[tool]} onFilter={(next) => setFilters((previous) => ({ ...previous, [tool]: next }))} />;
    }
  }

  return (
    <div className="studio" data-theme={theme} data-zoom={zoom}>
      <Titlebar theme={theme} settings={settings} onSettings={setSettings} settingsExtra={<><UpdateTile state={updates} /><AboutTile version={updates.version} /></>}>
        <nav className="segments app-nav" aria-label="Outils">
          {tools.map(([value, label]) => (
            <button key={value} type="button" aria-current={tool === value ? "page" : undefined}
              onClick={() => {
                if (tool === value && !templateId) return;
                destination.current = { id: "working-heading", scroll: 0 };
                setTool(value);
                setTemplateId("");
              }}>{label}</button>
          ))}
        </nav>
      </Titlebar>
      <div className="studio-body" ref={scroller}>
      <main>
        {error ? (
          <div className="panel connection">
            <p role="alert">{error}</p>
            <button className="secondary" onClick={() => { setError(""); setAttempt(attempt + 1); }}>
              Réessayer
            </button>
          </div>
        ) : <ImageScale value={dpi * Number(zoom) / 100}>
          {workspace ?? <p role="status">Chargement des modèles…</p>}
        </ImageScale>}
      </main>
      </div>
      <UpdateNotice state={updates} />
    </div>
  );
}
