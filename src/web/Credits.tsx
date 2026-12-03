import { invoke } from "@tauri-apps/api/core";

export const AUTHOR = "Hicham Abbouz";

const links = [
  ["github", "GitHub", <path key="g" d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.3-3.4-1.3-.5-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.4 1.1 3 .8.1-.6.3-1.1.6-1.3-2.2-.3-4.6-1.1-4.6-5 0-1.1.4-2 1-2.7-.1-.3-.4-1.3.1-2.7 0 0 .8-.3 2.8 1a9.6 9.6 0 0 1 5 0c1.9-1.3 2.8-1 2.8-1 .5 1.4.2 2.4.1 2.7.6.7 1 1.6 1 2.7 0 3.9-2.4 4.7-4.6 5 .4.3.7.9.7 1.8v2.7c0 .3.2.6.7.5A10 10 0 0 0 12 2Z" />],
  ["linkedin", "LinkedIn", <path key="l" d="M4.5 3.5a2 2 0 1 1 0 4 2 2 0 0 1 0-4ZM3 9h3v12H3V9Zm5 0h2.9v1.6c.4-.8 1.4-1.8 3.1-1.8 3.3 0 3.9 2.2 3.9 5V21h-3v-6.2c0-1.5 0-3.4-2.1-3.4s-2.4 1.6-2.4 3.3V21H8V9Z" />],
  ["instagram", "Instagram", <g key="i"><rect x="3.5" y="3.5" width="17" height="17" rx="5" fill="none" stroke="currentColor" strokeWidth="2" /><circle cx="12" cy="12" r="3.8" fill="none" stroke="currentColor" strokeWidth="2" /><circle cx="17.2" cy="6.8" r="1.2" /></g>],
] as const;

/** Settings tile: who made Studio and where to find them. */
export function AboutTile({ version }: { version: string }) {
  return (
    <div className="cc-tile">
      <div className="cc-row"><span className="cc-label">À propos</span>{version && <span className="cc-value">NAJM Studio {version}</span>}</div>
      <div className="cc-row">
        <span className="cc-author">Créé par <b>{AUTHOR}</b></span>
        <div className="cc-links">
          {links.map(([id, label, icon]) => (
            <button key={id} type="button" className="cc-link" aria-label={label} title={label}
              onClick={() => { invoke("studio_open_link", { link: id }).catch(() => {}); }}>
              <svg viewBox="0 0 24 24" aria-hidden="true">{icon}</svg>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
