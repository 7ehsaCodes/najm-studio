import { useCallback, useMemo, useState } from "react";
import { EditorHeading, ExportBar, SurfacePicker, Visual, useExportAction } from "./controls";
import { accentChannels, accentHex, readExamples, type SvgDraft } from "./drafts";
import type { Catalogue, Drawing, StudioEngine, Surface, SvgSettings, SvgTemplate } from "./engine";
import { decodedSvgUrl, usePreview } from "./previews";

type NumberSettings = NonNullable<SvgSettings["number"]>;

function Appearance({ template, settings, update }: {
  template: SvgTemplate; settings: SvgSettings; update: (settings: SvgSettings) => void;
}) {
  const number = settings.number!;
  const drawing = settings.drawing!;
  const design = (patch: Drawing) => update({ ...settings, drawing: { ...drawing, ...patch } });
  const format = (patch: Partial<NumberSettings>) => update({ ...settings, number: { ...number, ...patch } });
  return (
    <details>
      <summary>Apparence et nombres</summary>
      <div className="appearance">
        <label className="full">Titre du visuel<input value={drawing.title} maxLength={80}
          onChange={(event) => design({ title: event.target.value })} /></label>
        <label>Format<select value={settings.width}
          onChange={(event) => update({ ...settings, width: Number(event.target.value) as SvgSettings["width"] })}>
          <option value={520}>520 × 246 px</option><option value={400}>400 × 189 px</option><option value={320}>320 × 151 px</option>
        </select></label>
        <label>Couleur d’accent<input type="color" value={accentHex(drawing.accent)}
          onChange={(event) => design({ accent: accentChannels(event.target.value) })} /></label>
        {template.trendIcon && <label>Icône de tendance<select value={settings.trendIcon}
          onChange={(event) => update({ ...settings, trendIcon: event.target.value as SvgSettings["trendIcon"] })}>
          <option value="arrow">Flèche</option><option value="dot">Point</option><option value="none">Aucune</option>
        </select></label>}
        {template.trendDirection && <label>Sens favorable<select value={settings.trendDirection}
          onChange={(event) => update({ ...settings, trendDirection: event.target.value as SvgSettings["trendDirection"] })}>
          <option value="higherIsBetter">En hausse</option><option value="lowerIsBetter">En baisse</option>
        </select></label>}
        <label>Unités<select value={number.scaling}
          onChange={(event) => format({ scaling: event.target.value as NumberSettings["scaling"] })}>
          <option value="compact">k · M · Md</option><option value="full">Complet</option><option value="duration">Durée</option>
        </select></label>
        <label>Décimales<select value={number.decimals ?? "auto"} onChange={(event) => format({
          decimals: event.target.value === "auto" ? null : Number(event.target.value) as NumberSettings["decimals"],
        })}>
          <option value="auto">Auto</option>{[0, 1, 2, 3].map((count) => <option key={count}>{count}</option>)}
        </select></label>
        <label>Séparateur<select value={number.separator}
          onChange={(event) => format({ separator: event.target.value as NumberSettings["separator"] })}>
          <option value="comma">Virgule</option><option value="point">Point</option>
        </select></label>
        <label>Préfixe<input value={number.prefix} maxLength={12}
          onChange={(event) => format({ prefix: event.target.value })} /></label>
        <label>Suffixe<input value={number.suffix} maxLength={12}
          onChange={(event) => format({ suffix: event.target.value })} /></label>
        {template.signed && <label className="check full"><input type="checkbox" checked={settings.signed}
          onChange={(event) => update({ ...settings, signed: event.target.checked })} /> Afficher le signe</label>}
      </div>
    </details>
  );
}

export function SvgEditor({ template, draft, onDraft, theme, engine, catalogue, back }: {
  template: SvgTemplate; draft: SvgDraft; onDraft: (draft: SvgDraft) => void;
  theme: Surface; engine: StudioEngine; catalogue: Catalogue; back: () => void;
}) {
  const action = useExportAction();
  const [inspect, setInspect] = useState(false);
  const { samples, errors } = useMemo(
    () => readExamples(template, draft.examples, catalogue.maxSeriesPoints),
    [template, draft.examples, catalogue.maxSeriesPoints],
  );
  const surface = draft.settings.drawing?.surface ?? theme;
  const settings = useMemo(() => ({
    ...draft.settings, drawing: { ...draft.settings.drawing, surface },
  }), [draft.settings, surface]);
  const load = useCallback(async () => {
    const image = await engine.previewSvg(settings, samples!);
    return { image, source: await decodedSvgUrl(image.svg), surface };
  }, [engine, settings, samples, surface]);
  const loadInspection = useCallback(
    () => engine.inspectSvg(settings, draft.bindings, samples!, true),
    [engine, settings, draft.bindings, samples],
  );
  const preview = usePreview(samples ? load : undefined, surface);
  const rendered = samples && preview.value;
  const inspection = usePreview(inspect && samples ? loadInspection : undefined);

  function update(next: SvgDraft) {
    action.reset();
    onDraft(next);
  }
  function field(key: "examples" | "bindings", index: number, value: string) {
    update({ ...draft, [key]: draft[key].map((text, field) => field === index ? value : text) });
  }

  return (
    <>
      <EditorHeading title={template.name} back={back} />
      <div className="editor">
        <section className="panel controls" aria-labelledby="bindings-heading">
          <h2 id="bindings-heading">Liaisons Power BI</h2>
          <fieldset disabled={action.pending}>
            {template.bindings.map((binding, index) => (
              <div className={`binding${binding.kind === "measure" ? " scalar" : ""}`} key={index}>
                <label>
                  {binding.label}{binding.required ? "" : " · facultatif"}
                  <input className="reference" value={draft.bindings[index]} maxLength={256} spellCheck={false}
                    aria-invalid={action.error?.kind === "field" && action.error.field === binding.label}
                    placeholder={binding.reference} onChange={(event) => field("bindings", index, event.target.value)} />
                </label>
                {binding.kind !== "axis" && (
                  <label>
                    Exemple{binding.samplePercent ? " (%)" : binding.kind === "series" ? " · série" : ""}
                    <input className="reference" value={draft.examples[index]} aria-label={`Exemple · ${binding.label}`}
                      aria-invalid={Boolean(errors[index])} spellCheck={false}
                      maxLength={binding.kind === "series" ? 2048 : 64} inputMode={binding.kind === "series" ? "text" : "decimal"}
                      onChange={(event) => field("examples", index, event.target.value)} />
                    {errors[index] && <small role="alert">{errors[index]}</small>}
                  </label>
                )}
              </div>
            ))}
            <p className="muted">Les exemples servent uniquement à l’aperçu.</p>
            <Appearance template={template} settings={draft.settings}
              update={(settings) => update({ ...draft, settings })} />
          </fieldset>
        </section>
        <section className="panel result" aria-labelledby="preview-heading">
          <div className="panel-heading">
            <div><h2 id="preview-heading">Aperçu SVG</h2><p className="muted">Valeurs d’exemple</p></div>
            <SurfacePicker value={draft.settings.drawing?.surface} onChange={(surface) => update({
              ...draft, settings: { ...draft.settings, drawing: { ...draft.settings.drawing, surface } },
            })} />
          </div>
          <div className="artboard" data-surface={rendered ? rendered.surface : surface} aria-busy={preview.pending}>
            {rendered ? <Visual preview={rendered.image} source={rendered.source} alt={template.name} /> : (
              <p className="muted">{samples ? (preview.error?.message ?? "Calcul de l’aperçu…") : "Vérifie les valeurs d’exemple."}</p>
            )}
          </div>
          {rendered && <p className="preview-meta">{rendered.image.width} × {rendered.image.height} px <span>Image URL</span></p>}
          <details onToggle={(event) => setInspect(event.currentTarget.open)}>
            <summary>Contrôles avant copie</summary>
            <div className="inspection">
              {inspection.error && <p role="alert">{inspection.error.message}</p>}
              {!samples && <p>Corrige les exemples pour lancer les contrôles.</p>}
              {inspection.pending && !inspection.value && <p role="status">Contrôles en cours…</p>}
              {samples && inspection.value && (
                inspection.value.warnings.length ? (
                  <ul className="warnings">{inspection.value.warnings.map((warning) => <li key={warning}>{warning}</li>)}</ul>
                ) : <p>Aucun avertissement sur le rendu.</p>
              )}
              {samples && inspection.value && <div className="edge-cases">
                {inspection.value.cases.map((item) => <figure key={item.label}>
                  <Visual preview={item.preview} alt="" /><figcaption>{item.label}</figcaption>
                </figure>)}
              </div>}
            </div>
          </details>
        </section>
      </div>
      <ExportBar text="Dans Power BI, crée une mesure et choisis la catégorie Image URL." action={action}>
        <button className="primary" disabled={action.pending}
          onClick={() => action.copy(() => engine.exportDax(settings, draft.bindings), "DAX copié")}>
          {action.pending ? "Génération…" : "Copier le DAX"}
        </button>
      </ExportBar>
    </>
  );
}
