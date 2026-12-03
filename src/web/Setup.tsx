import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import appIcon from "../../src-tauri/icons/icon.png";
import darkLogo from "./assets/najm-logo-blanc.png";
import lightLogo from "./assets/najm-logo-noir.png";
import { studioError } from "./engine";
import { isNewer } from "./update";
import { AUTHOR } from "./Credits";

export interface SetupState {
  mode: "app" | "install" | "uninstall";
  version: string;
  installedVersion?: string | null;
  folder?: string | null;
}

type Step = "choose" | "working" | "done" | "error";

const check = <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>;

/** What the first screen offers, given what is already installed. */
export function setupOffer(state: SetupState) {
  if (state.mode === "uninstall") {
    return { title: "Désinstaller NAJM Studio", action: "Désinstaller", note: "Tes fichiers exportés dans Documents restent en place." };
  }
  const installed = state.installedVersion;
  if (installed && isNewer(state.version, installed)) {
    return { title: "Mettre à jour NAJM Studio", action: "Mettre à jour", note: `Version ${installed} installée, version ${state.version} disponible.` };
  }
  if (installed) {
    return { title: "NAJM Studio est déjà installé", action: "Réinstaller", note: `Version ${installed} installée.`, open: true };
  }
  return { title: "Installer NAJM Studio", action: "Installer", note: "Visuels SVG, Deneb et périodes pour Power BI." };
}

export function Setup({ state }: { state: SetupState }) {
  const dark = matchMedia("(prefers-color-scheme: dark)").matches;
  const [step, setStep] = useState<Step>("choose");
  const [desktop, setDesktop] = useState(true);
  const [keepSettings, setKeepSettings] = useState(false);
  const [error, setError] = useState("");
  const offer = setupOffer(state);
  const uninstall = state.mode === "uninstall";

  useEffect(() => { document.documentElement.dataset.theme = dark ? "dark" : "light"; }, [dark]);

  async function run() {
    setStep("working");
    const started = performance.now();
    try {
      await (uninstall
        ? invoke("studio_setup_uninstall", { keepSettings })
        : invoke("studio_setup_install", { desktop }));
      // Keep the progress visible long enough to be read.
      await new Promise((done) => setTimeout(done, Math.max(0, 900 - (performance.now() - started))));
      setStep("done");
    } catch (failure) {
      setError(studioError(failure).message);
      setStep("error");
    }
  }
  const close = () => void getCurrentWindow().close();
  const open = () => { invoke("studio_setup_open").catch((failure) => { setError(studioError(failure).message); setStep("error"); }); };

  return (
    <div className="studio setup" data-theme={dark ? "dark" : "light"}>
      <header className="titlebar" data-tauri-drag-region="">
        <div className="tb-left" data-tauri-drag-region="">
          <img className="tb-logo" src={dark ? darkLogo : lightLogo} alt="NAJM" draggable={false} />
          <span className="tb-product" data-tauri-drag-region="">Studio</span>
          <span className="tb-fill" data-tauri-drag-region="" />
        </div>
        <div className="winbtns">
          <button type="button" className="win close" aria-label="Fermer" title="Fermer" onClick={close} disabled={step === "working"}>
            <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0.5 0.5l9 9M9.5 0.5l-9 9" stroke="currentColor" strokeWidth="1" /></svg>
          </button>
        </div>
      </header>

      <main className="setup-body" aria-live="polite">
        <img className="setup-icon" src={appIcon} alt="" draggable={false} />
        {step === "choose" && <>
          <h1 id="setup-title">{offer.title}</h1>
          <p className="setup-note">{offer.note}</p>
          <span className="setup-version">Version {state.version}</span>
          <div className="setup-options">
            {uninstall
              ? <Toggle on={!keepSettings} onChange={(on) => setKeepSettings(!on)} label="Supprimer aussi mes préférences" detail="Thème et taille de l’interface" />
              : <Toggle on={desktop} onChange={setDesktop} label="Raccourci sur le Bureau" detail="Toujours ajouté au menu Démarrer" />}
          </div>
          {!uninstall && state.folder && <p className="setup-folder" title={state.folder}>Installé pour toi seul, sans droits administrateur</p>}
        </>}
        {step === "working" && <>
          <h1>{uninstall ? "Désinstallation…" : "Installation…"}</h1>
          <p className="setup-note">{uninstall ? "Retrait de l’application et de ses raccourcis." : "Copie de l’application, raccourcis et inscription dans Windows."}</p>
          <div className="setup-progress" role="progressbar" aria-label="Progression"><span /></div>
        </>}
        {step === "done" && <>
          <h1><span className="setup-check">{check}</span>{uninstall ? "NAJM Studio est désinstallé" : "NAJM Studio est prêt"}</h1>
          <p className="setup-note">{uninstall ? "L’application et ses raccourcis ont été retirés." : "Tu le retrouves dans le menu Démarrer" + (desktop ? " et sur le Bureau." : ".")}</p>
        </>}
        {step === "error" && <>
          <h1>Une étape n’a pas abouti</h1>
          <p className="setup-error" role="alert">{error}</p>
        </>}
      </main>

      <footer className="setup-actions">
        <span className="setup-credit">Créé par {AUTHOR}</span>
        {step === "choose" && <>
          <button type="button" className="secondary" onClick={close}>Annuler</button>
          {offer.open && <button type="button" className="secondary" onClick={() => void run()}>{offer.action}</button>}
          <button type="button" className={uninstall ? "danger" : "primary"} autoFocus
            onClick={offer.open ? open : () => void run()}>{offer.open ? "Ouvrir NAJM Studio" : offer.action}</button>
        </>}
        {step === "done" && <>
          <button type="button" className={uninstall ? "primary" : "secondary"} onClick={close} autoFocus={uninstall}>Fermer</button>
          {!uninstall && <button type="button" className="primary" autoFocus onClick={open}>Ouvrir NAJM Studio</button>}
        </>}
        {step === "error" && <>
          <button type="button" className="secondary" onClick={close}>Fermer</button>
          <button type="button" className="primary" autoFocus onClick={() => setStep("choose")}>Réessayer</button>
        </>}
      </footer>
    </div>
  );
}

function Toggle({ on, onChange, label, detail }: { on: boolean; onChange: (on: boolean) => void; label: string; detail: string }) {
  return (
    <button type="button" className="setup-toggle" role="switch" aria-checked={on} onClick={() => onChange(!on)}>
      <span className="setup-switch" aria-hidden="true"><span /></span>
      <span><b>{label}</b><small>{detail}</small></span>
    </button>
  );
}
