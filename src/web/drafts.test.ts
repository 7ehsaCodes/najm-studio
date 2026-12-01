import { describe, expect, it } from "vitest";
import { newSvgDraft, readExamples } from "./drafts";
import type { SvgTemplate } from "./engine";

const sample: SvgTemplate = {
  id: "kpi", name: "Carte KPI", description: "", category: "KPI", title: "Échanges", width: 520,
  trendIcon: true, trendDirection: true, signed: false,
  bindings: [
    { label: "Valeur", reference: "[Échanges]", kind: "measure", required: true, samplePercent: false },
    { label: "Objectif", reference: "[Cible]", kind: "measure", required: true, samplePercent: false },
    { label: "Variation", reference: "[Écart]", kind: "measure", required: false, samplePercent: true },
  ],
  samples: [842000, 1000000, 0.124],
};

describe("Power BI draft examples", () => {
  it("round trips the default values and keeps percent entry comprehensible", () => {
    const draft = newSvgDraft(sample);
    expect(draft.bindings).toEqual(["[Échanges]", "[Cible]", "[Écart]"]);
    expect(draft.examples).toEqual(["842000", "1000000", "12,4"]);
    expect(readExamples(sample, draft.examples, 24).samples).toEqual(sample.samples);
  });

  it("distinguishes blank, zero, negatives, large numbers and invalid entries", () => {
    expect(readExamples(sample, [" ", "0", "-25,5"], 24).samples).toEqual([null, 0, -0.255]);
    expect(readExamples(sample, ["1,2e100", "0", ""], 24).samples).toEqual([1.2e100, 0, null]);
    for (const text of ["Infinity", "1e309", "0x10", "1,2,3"]) {
      expect(readExamples(sample, [text, "3", ""], 24)).toMatchObject({ samples: undefined });
    }
  });

  it("preserves the order of series and applies the motor's point limit", () => {
    const series: SvgTemplate = {
      ...sample, id: "sparkline", samples: [1, 2],
      bindings: [
        { ...sample.bindings[0], kind: "series" }, { ...sample.bindings[1], kind: "axis" },
      ],
    };
    expect(readExamples(series, ["2,1 ; ; 0 ; -3", "ignored"], 24).samples).toEqual([2.1, 0, -3]);
    expect(readExamples(series, ["3", ""], 24).samples).toBeUndefined();
    expect(readExamples(series, [Array(25).fill(2).join(";"), ""], 24).samples).toBeUndefined();
  });
});
