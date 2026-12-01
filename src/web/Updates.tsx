import { useCallback, useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { inDesktop } from "./Titlebar";
import { checkRelease, releaseRepository, type ReleaseCheck, type Update } from "./update";

export type UpdateState = {
  version: string;
  status: "idle" | "checking" | ReleaseCheck["kind"];
  update?: Update;
  dismissed: boolean;
  check: () => void;
  dismiss: () => void;
  download: () => void;
  error: string;
};

/** Checks once, a few seconds after launch, then on demand from the settings. */
export function useUpdates(): UpdateState {
  const [version, setVersion] = useState("");
  const [status, setStatus] = useState<UpdateState["status"]>("idle");
  const [update, setUpdate] = useState<Update>();
  const [dismissed, setDismissed] = useState(false);
  const [error, setError] = useState("");

  const run = useCallback(async (current: string) => {
    setStatus("checking");
    const result = await checkRelease(current);
    setStatus(result.kind);
    if (result.kind === "update") {
      setUpdate(result.update);
      setDismissed(false);
    }
  }, []);

  useEffect(() => {
    if (!inDesktop) return;
    let alive = true;
    let timer: number | undefined;
    getVersion().then((current) => {
      if (!alive) return;
      setVersion(current);
      if (releaseRepository) timer = window.setTimeout(() => { void run(current); }, 3000);
    }).catch(() => {});
    return () => { alive = false; window.clearTimeout(timer); };
  }, [run]);

  return {
    version, status, update, dismissed, error,
    check: () => { if (version && status !== "checking") void run(version); },
    dismiss: () => setDismissed(true),
    download: () => {
      if (!update) return;
      setError("");
      invoke("studio_open_release", { url: update.download }).catch(() => {
        setError("Le téléchargement ne s’ouvre pas. Ouvre la page des versions de Studio sur GitHub.");
      });
    },
  };
}

export function updateLabel(state: UpdateState) {
  if (!releaseRepository) return "Dépôt de publication à configurer";
  switch (state.status) {
    case "checking": return "Recherche en cours…";
    case "update": return `Version ${state.update?.version} disponible`;
    case "current": return "Studio est à jour";
    case "offline": return "Hors connexion";
    case "unavailable": return "Vérification impossible pour le moment";
    default: return "Pas encore vérifié";
  }
}

export function UpdateTile({ state }: { state: UpdateState }) {
  return (
    <div className="cc-tile">
      <div className="cc-row"><span className="cc-label">Mises à jour</span>{state.version && <span className="cc-value">Version {state.version}</span>}</div>
      <div className="cc-row">
        <span className="cc-status" role="status">{updateLabel(state)}</span>
        {state.update
          ? <button type="button" className="cc-action" onClick={state.download}>Télécharger</button>
          : <button type="button" className="cc-action" disabled={!releaseRepository || !state.version || state.status === "checking"}
            onClick={state.check}>Rechercher</button>}
      </div>
    </div>
  );
}

export function UpdateNotice({ state }: { state: UpdateState }) {
  if (!state.update || state.dismissed) return null;
  return (
    <aside className="update-notice" role="status" aria-live="polite" aria-label="Mise à jour disponible">
      <span className="update-dot" aria-hidden="true" />
      <div className="update-text">
        <b>Nouvelle version {state.update.version}</b>
        <span>Télécharge l’installateur, puis lance-le pour mettre Studio à jour.</span>
        {state.error && <span role="alert">{state.error}</span>}
      </div>
      <div className="update-actions">
        <button type="button" className="primary" onClick={state.download}>Télécharger</button>
        <button type="button" className="secondary" onClick={state.dismiss}>Plus tard</button>
      </div>
    </aside>
  );
}
