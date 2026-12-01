import { describe, expect, it, vi } from "vitest";
import { studioError, tauriEngine, type SvgSettings } from "./engine";

describe("Tauri host adapter", () => {
  it("checks the wire version before exposing the catalogue", async () => {
    const send = vi.fn().mockResolvedValueOnce({ version: 1, svg: [] }).mockResolvedValueOnce({ version: 2 });
    const engine = tauriEngine(send);
    await expect(engine.catalogue()).resolves.toMatchObject({ version: 1, svg: [] });
    await expect(engine.catalogue()).rejects.toMatchObject({ kind: "unavailable" });
    expect(send).toHaveBeenNthCalledWith(1, "studio_catalogue");
  });

  it("keeps example values separate from Power BI bindings", async () => {
    const send = vi.fn().mockResolvedValue(undefined);
    const engine = tauriEngine(send);
    const settings: SvgSettings = { template: "kpi", drawing: { title: "Équipe & qualité" } };
    const samples = [null, 0, -1.25];
    const bindings = ["'Équipe'[Cumul]", "[Cible]", ""];
    await engine.previewSvg(settings, samples);
    await engine.validateSvg(settings, bindings);
    await engine.exportDax(settings, bindings);
    await engine.inspectSvg(settings, bindings, samples, true);
    expect(send.mock.calls).toEqual([
      ["studio_svg_preview", { settings, samples }],
      ["studio_svg_validate", { settings, bindings }],
      ["studio_export_dax", { settings, bindings }],
      ["studio_inspect_svg", { settings, bindings, samples, cases: true }],
    ]);
  });

  it("routes Deneb and period examples independently of their exports", async () => {
    const send = vi.fn().mockResolvedValue(undefined);
    const engine = tauriEngine(send);
    const settings = { template: "ranking" };
    const month = { year: 2026, month: 1 };
    const period = {
      dateColumn: "Date[Date]", workingDayColumn: "Date[Jour ouvré]",
      measure: "[Échanges]", days: 10, name: "Traitements",
    };
    await engine.previewDeneb(settings, "Équipe ; 42,5");
    await engine.exportDeneb(settings);
    await engine.saveDeneb(settings);
    await engine.previewPeriods(month, period.days);
    await engine.exportPeriods(period);
    expect(send.mock.calls).toEqual([
      ["studio_deneb_preview", { settings, rows: "Équipe ; 42,5" }],
      ["studio_export_deneb", { settings, metadata: {
        uuid: expect.stringMatching(/^[a-f0-9-]{36}$/),
        generated: expect.stringMatching(/^\d{4}-\d{2}-\d{2}T.*Z$/),
      } }],
      ["studio_save_deneb", { settings, metadata: {
        uuid: expect.stringMatching(/^[a-f0-9-]{36}$/),
        generated: expect.stringMatching(/^\d{4}-\d{2}-\d{2}T.*Z$/),
      } }],
      ["studio_periods_preview", { example: month, days: 10 }],
      ["studio_export_periods", { settings: period }],
    ]);
  });

  it("preserves typed errors and offers a recoverable fallback", () => {
    expect(studioError({ kind: "row", line: 2, message: "Vérifie la ligne 2." }))
      .toEqual({ kind: "row", line: 2, message: "Vérifie la ligne 2." });
    expect(studioError({ kind: "field", field: "Valeur", message: "Référence invalide." }))
      .toEqual({ kind: "field", field: "Valeur", message: "Référence invalide." });
    expect(studioError("IPC connection lost")).toMatchObject({ kind: "unavailable" });
  });
});
