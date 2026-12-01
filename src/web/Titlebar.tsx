import { useEffect, useState, type ReactNode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import darkLogo from "./assets/najm-logo-blanc.png";
import lightLogo from "./assets/najm-logo-noir.png";
import type { Surface } from "./engine";

export const inDesktop = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const zooms = [80, 90, 100, 110, 125] as const;
export type Settings = { theme: Surface; zoom: string };
const key = "najm-studio.settings";

export function readSettings(storage: Pick<Storage, "getItem"> | undefined): Settings {
  const fallback: Settings = {
    theme: matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light",
    zoom: "100",
  };
  try {
    const saved = JSON.parse(storage?.getItem(key) ?? "{}") as Partial<Settings>;
    return {
      theme: saved.theme === "dark" || saved.theme === "light" ? saved.theme : fallback.theme,
      zoom: zooms.some((value) => String(value) === saved.zoom) ? saved.zoom! : fallback.zoom,
    };
  } catch {
    return fallback;
  }
}

export function writeSettings(storage: Pick<Storage, "setItem"> | undefined, settings: Settings) {
  try { storage?.setItem(key, JSON.stringify(settings)); } catch { /* private mode */ }
}

function WindowButtons() {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    const win = getCurrentWindow();
    let stop: (() => void) | undefined;
    let alive = true;
    const read = () => { win.isMaximized().then((value) => { if (alive) setMaximized(value); }).catch(() => {}); };
    read();
    win.onResized(read).then((unlisten) => { if (alive) stop = unlisten; else unlisten(); }).catch(() => {});
    return () => { alive = false; stop?.(); };
  }, []);
  const win = () => getCurrentWindow();
  const restore = maximized ? "Restaurer" : "Agrandir";
  return (
    <div className="winbtns">
      <button type="button" className="win" aria-label="Réduire" title="Réduire" onClick={() => void win().minimize()}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5.5h10" stroke="currentColor" strokeWidth="1" /></svg>
      </button>
      <button type="button" className="win" aria-label={restore} title={restore} onClick={() => void win().toggleMaximize()}>
        {maximized
          ? <svg viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="2.5" width="7" height="7" rx="1.2" fill="none" stroke="currentColor" strokeWidth="1" /><path d="M2.5 2.5V1.7A1.2 1.2 0 0 1 3.7.5h4.6a1.2 1.2 0 0 1 1.2 1.2v4.6a1.2 1.2 0 0 1-1.2 1.2H7.5" fill="none" stroke="currentColor" strokeWidth="1" /></svg>
          : <svg viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="0.5" width="9" height="9" rx="1.5" fill="none" stroke="currentColor" strokeWidth="1" /></svg>}
      </button>
      <button type="button" className="win close" aria-label="Fermer" title="Fermer" onClick={() => void win().close()}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0.5 0.5l9 9M9.5 0.5l-9 9" stroke="currentColor" strokeWidth="1" /></svg>
      </button>
    </div>
  );
}

const sun = <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4" /><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" /></svg>;
const moon = <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z" /></svg>;
const gear = <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z" /></svg>;

function SettingsPanel({ settings, onChange, onClose, extra }: {
  settings: Settings; onChange: (next: Settings) => void; onClose: () => void; extra?: ReactNode }) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);
  return (
    <>
      <button type="button" className="cc-scrim" aria-label="Fermer les paramètres" tabIndex={-1} onClick={onClose} />
      <div role="dialog" aria-label="Paramètres" className="cc">
        <div className="cc-head"><b>Paramètres</b><span>Pour tout Studio</span></div>
        <div className="cc-tile">
          <span className="cc-label">Thème</span>
          <div role="group" aria-label="Thème" className="cc-themes">
            {([["light", "Clair", sun], ["dark", "Sombre", moon]] as const).map(([value, label, icon]) => (
              <button key={value} type="button" className="cc-theme" data-theme-choice={value} aria-pressed={settings.theme === value}
                onClick={() => onChange({ ...settings, theme: value })}>
                <span className="cc-round">{icon}</span>{label}
              </button>
            ))}
          </div>
        </div>
        <div className="cc-tile">
          <div className="cc-row"><span className="cc-label">Taille de l’interface</span><span className="cc-value">{settings.zoom} %</span></div>
          <div role="group" aria-label="Taille de l’interface" className="cc-zooms">
            {zooms.map((value, index) => (
              <button key={value} type="button" className="cc-zoom" aria-pressed={settings.zoom === String(value)} aria-label={`${value} %`}
                style={{ fontSize: 11 + index * 2 }} onClick={() => onChange({ ...settings, zoom: String(value) })}>A</button>
            ))}
          </div>
        </div>
        {extra}
      </div>
    </>
  );
}

export function Titlebar({ theme, settings, onSettings, children, settingsExtra }: {
  theme: Surface; settings: Settings; onSettings: (next: Settings) => void; children: ReactNode; settingsExtra?: ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <header className="titlebar" data-tauri-drag-region="">
      <div className="tb-left" data-tauri-drag-region="">
        <img className="tb-logo" src={theme === "dark" ? darkLogo : lightLogo} alt="NAJM" draggable={false} />
        <span className="tb-product" data-tauri-drag-region="">Studio</span>
        <span className="tb-fill" data-tauri-drag-region="" />
      </div>
      <div className="tb-right">
        {children}
        <div className="tb-tools">
          <button type="button" className={`ic gear${open ? " on" : ""}`} aria-label="Paramètres" title="Paramètres"
            aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>{gear}</button>
          {open && <SettingsPanel settings={settings} onChange={onSettings} onClose={() => setOpen(false)} extra={settingsExtra} />}
        </div>
        {inDesktop && <><span className="tb-sep" aria-hidden="true" /><WindowButtons /></>}
      </div>
    </header>
  );
}
