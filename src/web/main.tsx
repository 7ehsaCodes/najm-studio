import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { App } from "./App";
import { tauriEngine } from "./engine";
import { Setup, type SetupState } from "./Setup";
import { inDesktop, readSettings } from "./Titlebar";
import "./styles.css";

// Saved theme applied before the first paint, without a flash.
document.documentElement.dataset.theme = readSettings(globalThis.localStorage).theme;
const root = createRoot(document.getElementById("root")!);
const app = () => root.render(<App engine={tauriEngine()} />);

// The same executable installs, runs and uninstalls Studio.
if (inDesktop) {
  invoke<SetupState>("studio_setup_state").then(
    (state) => state.mode === "app" ? app() : root.render(<Setup state={state} />),
    app,
  );
} else {
  app();
}
