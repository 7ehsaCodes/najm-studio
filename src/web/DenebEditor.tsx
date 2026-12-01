import { useCallback, useMemo } from "react";
import { EditorHeading, ExportBar, SurfacePicker, Visual, useExportAction } from "./controls";
import { accentChannels, accentHex, type DenebDraft } from "./drafts";
import type { DenebTemplate, StudioEngine, Surface } from "./engine";
import { decodedSvgUrl, usePreview } from "./previews";

const roleLabels = { category: "Catégorie", date: "Date", order: "Ordre", measure: "Mesure" };

export function DenebEditor({ template, draft, onDraft, theme, engine, back }: {
  template: DenebTemplate; draft: DenebDraft; onDraft: (draft: DenebDraft) => void;
  theme: Surface; engine: StudioEngine; back: () => void;
}) {
  const action = useExportAction();
  const surface = draft.drawing.surface ?? theme;
  const settings = useMemo(() => ({
    template: template.id, drawing: { ...draft.drawing, surface },
  }), [template.id, draft.drawing, surface]);
  const load = useCallback(async () => {
    const svg = await engine.previewDeneb(settings, draft.rows);
    return { svg, source: await decodedSvgUrl(svg), surface };
  }, [engine, settings, draft.rows, surface]);
  const preview = usePreview(load, surface);

  function update(next: DenebDraft) {
    action.reset();
    onDraft(next);
  }

  return (
    <>
      <EditorHeading title={template.name} back={back} />
      <div className="editor">
        <section className="panel controls" aria-labelledby="deneb-settings">
          <h2 id="deneb-settings">Réglages du graphique</h2>
          <fieldset disabled={action.pending}>
            <div className="appearance">
              <label>Titre du graphique<input value={draft.drawing.title} maxLength={80}
                onChange={(event) => update({ ...draft, drawing: { ...draft.drawing, title: event.target.value } })} /></label>
              <label>Couleur d’accent<input type="color" value={accentHex(draft.drawing.accent)}
                onChange={(event) => update({ ...draft, drawing: { ...draft.drawing, accent: accentChannels(event.target.value) } })} /></label>
            </div>
            <label>
              Lignes d’exemple
              <textarea className="reference" rows={8} value={draft.rows} spellCheck={false}
                aria-describedby="deneb-rows-help" aria-invalid={preview.error?.kind === "row" || preview.error?.kind === "field"}
                onChange={(event) => update({ ...draft, rows: event.target.value })} />
            </label>
            <p className="muted" id="deneb-rows-help">
              Ordre des champs par ligne : {template.roles.map((role) => role.name).join(" ; ")}. Utilise des points-virgules comme séparateurs.
            </p>
            {preview.error && <p role="alert">{preview.error.message}</p>}
          </fieldset>
        </section>
        <section className="panel result" aria-labelledby="deneb-preview">
          <div className="panel-heading">
            <div><h2 id="deneb-preview">Aperçu du graphique</h2><p className="muted">Valeurs d’exemple</p></div>
            <SurfacePicker value={draft.drawing.surface}
              onChange={(surface) => update({ ...draft, drawing: { ...draft.drawing, surface } })} />
          </div>
          <div className="artboard" data-surface={preview.value?.surface ?? surface} aria-busy={preview.pending}>
            {preview.value ? <Visual preview={{ svg: preview.value.svg, width: 520, height: 300 }}
              source={preview.value.source} alt={template.name} /> : (
              <p className="muted">{preview.error ? "Vérifie les lignes d’exemple." : "Calcul de l’aperçu…"}</p>
            )}
          </div>
          <details open>
            <summary>Champs à lier dans Deneb</summary>
            <dl className="role-list">
              {template.roles.map((role) => (
                <div key={role.name}><dt>{role.name} <small>{roleLabels[role.kind]}</small></dt><dd>{role.description}</dd></div>
              ))}
            </dl>
          </details>
        </section>
      </div>
      <ExportBar text="Importe le modèle dans Deneb puis associe les champs." action={action}>
        <button className="secondary" disabled={action.pending}
          onClick={() => action.copy(() => engine.exportDeneb(settings), "JSON copié")}>Copier le JSON</button>
        <button className="primary" disabled={action.pending}
          onClick={() => action.save(() => engine.saveDeneb(settings))}>Exporter le fichier</button>
      </ExportBar>
    </>
  );
}
