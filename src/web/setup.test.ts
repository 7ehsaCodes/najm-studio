import { describe, expect, it } from "vitest";
import { setupOffer } from "./Setup";

describe("installer offer", () => {
  it("installs, updates or reopens depending on the installed version", () => {
    expect(setupOffer({ mode: "install", version: "0.2.0" })).toMatchObject({ action: "Installer" });
    expect(setupOffer({ mode: "install", version: "0.2.0", installedVersion: "0.1.0" })).toMatchObject({ action: "Mettre à jour" });
    expect(setupOffer({ mode: "install", version: "0.2.0", installedVersion: "0.2.0" })).toMatchObject({ open: true });
    expect(setupOffer({ mode: "install", version: "0.1.0", installedVersion: "0.2.0" })).toMatchObject({ open: true });
    expect(setupOffer({ mode: "uninstall", version: "0.2.0", installedVersion: "0.2.0" })).toMatchObject({ action: "Désinstaller" });
  });
});
