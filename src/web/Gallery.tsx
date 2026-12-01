import { useContext, useEffect, useId, useMemo, useRef, useState } from "react";
import { ImageScale } from "./controls";
import { type Catalogue, type StudioEngine, type Surface } from "./engine";
import { recentValues, svgUrl, workQueue } from "./previews";

export interface Filters { search: string; category: string }

const scheduleThumbnail = workQueue(2);
const caches = new WeakMap<StudioEngine, ReturnType<typeof recentValues<string>>>();

function thumbnails(engine: StudioEngine) {
  let cache = caches.get(engine);
  if (!cache) {
    cache = recentValues<string>(48);
    caches.set(engine, cache);
  }
  return cache;
}

function thumbnailLoad(engine: StudioEngine, catalogue: Catalogue, kind: "svg" | "deneb", id: string, surface: Surface) {
  const drawing = { surface };
  return async () => {
    if (kind === "deneb") {
      const template = catalogue.deneb.find((item) => item.id === id)!;
      return svgUrl(await engine.previewDeneb({ template: id, drawing }, template.rows));
    }
    const template = catalogue.svg.find((item) => item.id === id)!;
    return svgUrl((await engine.previewSvg({ template: id, drawing }, template.samples)).svg);
  };
}

function Thumbnail({ engine, catalogue, kind, id, theme }: {
  engine: StudioEngine; catalogue: Catalogue; kind: "svg" | "deneb"; id: string; theme: Surface;
}) {
  const mount = useRef<HTMLSpanElement>(null);
  const [url, setUrl] = useState<string>();
  const scale = useContext(ImageScale);

  useEffect(() => {
    const target = mount.current!;
    const cache = thumbnails(engine);
    const key = `${kind}/${id}/${theme}`;
    let pending: AbortController | undefined;
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) {
        pending?.abort();
        pending = undefined;
        setUrl(undefined);
        return;
      }
      const cached = cache.get(key);
      if (cached) {
        setUrl(cached);
        return;
      }
      if (pending) return;
      const current = new AbortController();
      pending = current;
      scheduleThumbnail(thumbnailLoad(engine, catalogue, kind, id, theme), current.signal)
        .then((source) => {
          if (!current.signal.aborted) {
            cache.put(key, source);
            setUrl(source);
          }
        })
        .catch(() => {
          if (!current.signal.aborted) setUrl(undefined);
        })
        .finally(() => { if (pending === current) pending = undefined; });
    }, { rootMargin: "96px" });
    observer.observe(target);
    return () => {
      observer.disconnect();
      pending?.abort();
    };
  }, [catalogue, engine, id, kind, theme]);

  return <span ref={mount} className="card-art">
    {url && <img src={url} width={Math.min(272, Math.floor(520 / scale))} alt="" decoding="async" />}
  </span>;
}

const normalize = (value: string) => value.toLocaleLowerCase("fr").normalize("NFD")
  .replace(/\p{M}/gu, "").replace(/[’‘]/g, "'");

export function Gallery({ kind, catalogue, engine, theme, filters, onFilter, onOpen }: {
  kind: "svg" | "deneb";
  catalogue: Catalogue;
  engine: StudioEngine;
  theme: Surface;
  filters: Filters;
  onFilter: (filters: Filters) => void;
  onOpen: (id: string) => void;
}) {
  const searchId = useId();
  const categories = useMemo(() => [...new Set(catalogue.svg.map((entry) => entry.category))], [catalogue]);
  const entries = catalogue[kind];
  const words = normalize(filters.search).trim().split(/\s+/).filter(Boolean);
  const visible = entries.filter((entry) => {
    const category = "category" in entry ? entry.category : "";
    const text = normalize(`${entry.name} ${entry.description} ${entry.title} ${category}`);
    return (!filters.category || filters.category === category) && words.every((word) => text.includes(word));
  });

  return (
    <>
      <div className="page-heading gallery-heading">
        <div>
          <h1 id="working-heading" tabIndex={-1}>Modèles {kind === "svg" ? "SVG" : "Deneb"}</h1>
          <p>{kind === "svg" ? "Crée une mesure Image URL pour Power BI." : "Prépare un modèle pour le visuel Deneb dans Power BI."}</p>
        </div>
        <label className="search" htmlFor={searchId}>
          <span className="sr-only">Rechercher un modèle</span>
          <input id={searchId} type="search" value={filters.search} placeholder="Rechercher un modèle"
            onChange={(event) => onFilter({ ...filters, search: event.target.value })} />
        </label>
      </div>
      <div className="gallery-toolbar">
        {kind === "svg" && (
          <div className="segments" role="group" aria-label="Catégories SVG">
            {["", ...categories].map((category) => (
              <button key={category} type="button" aria-pressed={filters.category === category}
                onClick={() => onFilter({ ...filters, category })}>{category || "Tous"}</button>
            ))}
          </div>
        )}
        <span role="status" className="results-count">{visible.length} modèle{visible.length === 1 ? "" : "s"}</span>
      </div>
      {visible.length ? (
        <div className="cards">
          {visible.map((entry) => (
            <button type="button" className="card" id={`model-${kind}-${entry.id}`} key={entry.id}
              aria-label={entry.name} onClick={() => onOpen(entry.id)}>
              <Thumbnail engine={engine} catalogue={catalogue} kind={kind} id={entry.id} theme={theme} />
              <span className="card-caption">
                <span><strong>{entry.name}</strong><small>{entry.description}</small></span>
                <span className="card-arrow" aria-hidden="true">›</span>
              </span>
            </button>
          ))}
        </div>
      ) : <p>Aucun modèle trouvé.</p>}
    </>
  );
}
