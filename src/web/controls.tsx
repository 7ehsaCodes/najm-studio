import { createContext, useContext, useState, type ReactNode } from "react";
import { studioError, type StudioError, type Surface, type SvgPreview } from "./engine";
import { svgUrl } from "./previews";

export const ImageScale = createContext(1);

export function SurfacePicker({ value, onChange }: { value?: Surface; onChange: (surface?: Surface) => void }) {
  return (
    <div className="segments" role="group" aria-label="Fond du visuel">
      {([[undefined, "Auto"], ["light", "Clair"], ["dark", "Sombre"]] as const).map(([surface, label]) => (
        <button key={label} type="button" aria-pressed={value === surface} onClick={() => onChange(surface)}>{label}</button>
      ))}
    </div>
  );
}

export function Visual({ preview, alt, source }: { preview: SvgPreview; alt: string; source?: string }) {
  const scale = useContext(ImageScale);
  const width = Math.max(1, Math.floor(preview.width / scale));
  const height = Math.max(1, Math.round(preview.height * width / preview.width));
  return (
    <img src={source ?? svgUrl(preview.svg)} alt={alt} width={width} height={height}
      className="visual" decoding="async" />
  );
}

export function useExportAction() {
  const [pending, setPending] = useState(false);
  const [message, setMessage] = useState("");
  const [error, setError] = useState<StudioError>();
  const [manual, setManual] = useState("");

  function reset() {
    setMessage("");
    setError(undefined);
    setManual("");
  }

  async function run(work: () => Promise<void>) {
    reset();
    setPending(true);
    try {
      await work();
    } catch (failure) {
      setError(studioError(failure));
    } finally {
      setPending(false);
    }
  }

  return {
    pending, message, error, manual, reset,
    copy: (generate: () => Promise<string>, label: string) => run(async () => {
      const text = await generate();
      try {
        await navigator.clipboard.writeText(text);
        setMessage(label);
      } catch {
        setManual(text);
      }
    }),
    save: (generate: () => Promise<string>) => run(async () => {
      setMessage(`Fichier enregistré · ${await generate()}`);
    }),
  };
}

export function ExportFeedback({ action }: { action: ReturnType<typeof useExportAction> }) {
  return (
    <>
      {action.error && <p role="alert">{action.error.kind === "field" && `${action.error.field} · `}{action.error.message}</p>}
      {action.message && <p className="copy-status" role="status">{action.message}</p>}
      {action.manual && (
        <label className="manual-copy">
          Le presse-papiers est indisponible. Sélectionne le code et copie-le.
          <textarea className="reference" readOnly rows={5} value={action.manual}
            onFocus={(event) => event.currentTarget.select()} />
        </label>
      )}
    </>
  );
}

export function EditorHeading({ title, back }: { title: string; back: () => void }) {
  return (
    <div className="editor-heading">
      <button type="button" className="back" onClick={back}><span aria-hidden="true">‹</span> Galerie</button>
      <h1 id="working-heading" tabIndex={-1}>{title}</h1>
    </div>
  );
}

export function ExportBar({ text, action, children }: {
  text: string; action: ReturnType<typeof useExportAction>; children: ReactNode;
}) {
  return (
    <div className="export-bar">
      <small>{text}</small>
      <div className="actions">{children}</div>
      {(action.error || action.message || action.manual) && <div className="export-feedback"><ExportFeedback action={action} /></div>}
    </div>
  );
}
