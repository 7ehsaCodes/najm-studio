import type { DenebTemplate, Drawing, SvgSettings, SvgTemplate } from "./engine";

export const DRAWING_ACCENT: [number, number, number] = [204, 170, 75];

export interface SvgDraft {
  settings: SvgSettings;
  bindings: string[];
  examples: string[];
}

export interface DenebDraft {
  drawing: Drawing;
  rows: string;
}

function exampleText(value: number | null | undefined, percent = false) {
  if (value == null) return "";
  return String(percent ? Number((value * 100).toPrecision(12)) : value).replace(".", ",");
}

export function newSvgDraft(template: SvgTemplate): SvgDraft {
  return {
    settings: {
      template: template.id,
      drawing: { title: template.title, accent: DRAWING_ACCENT },
      width: 520,
      trendIcon: "arrow",
      trendDirection: "higherIsBetter",
      signed: false,
      number: { scaling: "compact", separator: "comma", decimals: null, prefix: "", suffix: "" },
    },
    bindings: template.bindings.map((binding) => binding.reference),
    examples: template.bindings.map((binding, index) => {
      if (binding.kind === "series") return template.samples.map((sample) => exampleText(sample)).join(" ; ");
      if (binding.kind === "axis") return "";
      return exampleText(template.samples[index], binding.samplePercent);
    }),
  };
}

export function newDenebDraft(template: DenebTemplate): DenebDraft {
  return { drawing: { title: template.title, accent: DRAWING_ACCENT }, rows: template.rows };
}

function readNumber(input: string): number | null {
  const value = input.trim().replace(",", ".");
  if (!value) return null;
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(value)) return NaN;
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : NaN;
}

export function readExamples(template: SvgTemplate, examples: string[], max: number) {
  const errors: string[] = [];
  let series: number[] | undefined;
  const values = template.bindings.map((binding, index) => {
    const input = examples[index];
    if (binding.kind === "axis") return null;
    if (binding.kind === "series") {
      series = input.split(";").map(readNumber).filter((value) => value !== null);
      if (series.length < 2 || series.length > max || series.some(Number.isNaN)) {
        errors[index] = `Saisis de 2 à ${max} nombres séparés par des points-virgules.`;
      }
      return null;
    }
    const value = readNumber(input);
    if (Number.isNaN(value)) errors[index] = "Saisis un nombre ou laisse le champ vide.";
    return value !== null && binding.samplePercent ? value / 100 : value;
  });
  return { samples: errors.length ? undefined : series ?? values, errors };
}

export function accentHex(accent = DRAWING_ACCENT) {
  return "#" + accent.map((channel) => channel.toString(16).padStart(2, "0")).join("");
}

export function accentChannels(hex: string): [number, number, number] {
  return [1, 3, 5].map((offset) => parseInt(hex.slice(offset, offset + 2), 16)) as [number, number, number];
}
