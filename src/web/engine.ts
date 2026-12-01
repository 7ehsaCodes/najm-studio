import { invoke } from "@tauri-apps/api/core";

export type Surface = "light" | "dark";

export interface Drawing {
  title?: string;
  accent?: [number, number, number];
  surface?: Surface;
}

export interface SvgSettings {
  template: string;
  drawing?: Drawing;
  width?: 320 | 400 | 520;
  trendDirection?: "higherIsBetter" | "lowerIsBetter";
  trendIcon?: "arrow" | "dot" | "none";
  number?: {
    separator: "comma" | "point";
    decimals: 0 | 1 | 2 | 3 | null;
    scaling: "compact" | "full" | "duration";
    prefix: string;
    suffix: string;
  };
  signed?: boolean;
}

export interface SvgTemplate {
  id: string;
  name: string;
  description: string;
  category: string;
  title: string;
  width: number;
  bindings: {
    label: string;
    reference: string;
    kind: "measure" | "series" | "axis";
    required: boolean;
    samplePercent: boolean;
  }[];
  samples: (number | null)[];
  trendIcon: boolean;
  trendDirection: boolean;
  signed: boolean;
}

export interface SvgPreview {
  svg: string;
  width: number;
  height: number;
}

export interface DenebTemplate {
  id: string;
  name: string;
  description: string;
  title: string;
  rows: string;
  roles: {
    name: string;
    description: string;
    kind: "category" | "date" | "measure" | "order";
  }[];
}

export interface DenebSettings {
  template: string;
  drawing?: Drawing;
}

export interface PeriodSettings {
  dateColumn: string;
  workingDayColumn: string;
  measure: string;
  days: number;
  name: string;
}

export interface Month {
  year: number;
  month: number;
}

export interface Day extends Month {
  day: number;
}

export interface Catalogue {
  version: 1;
  svg: SvgTemplate[];
  deneb: DenebTemplate[];
  periods: PeriodSettings;
  maxPeriodDays: number;
  maxSeriesPoints: number;
}

export type StudioError =
  | { kind: "field"; field: string; message: string }
  | { kind: "row"; line: number; message: string }
  | { kind: "unavailable"; message: string };

export function studioError(error: unknown): StudioError {
  if (error && typeof error === "object" && "message" in error && typeof error.message === "string"
      && "kind" in error) {
    const { kind, message } = error;
    if (kind === "field" && "field" in error && typeof error.field === "string") {
      return { kind, field: error.field, message };
    }
    if (kind === "row" && "line" in error && typeof error.line === "number") {
      return { kind, line: error.line, message };
    }
    if (kind === "unavailable") {
      return { kind, message };
    }
  }
  return { kind: "unavailable", message: "Le moteur est indisponible. Réessaie." };
}

export interface StudioEngine {
  catalogue(): Promise<Catalogue>;
  validateSvg(settings: SvgSettings, bindings: string[]): Promise<void>;
  previewSvg(settings: SvgSettings, samples: (number | null)[]): Promise<SvgPreview>;
  exportDax(settings: SvgSettings, bindings: string[]): Promise<string>;
  inspectSvg(settings: SvgSettings, bindings: string[], samples: (number | null)[], cases: boolean): Promise<{
    warnings: string[];
    cases: { label: string; preview: SvgPreview }[];
  }>;
  previewDeneb(settings: DenebSettings, rows: string): Promise<string>;
  exportDeneb(settings: DenebSettings): Promise<string>;
  saveDeneb(settings: DenebSettings): Promise<string>;
  previewPeriods(example: Month, days: number): Promise<{ current: Day[]; reference: Day[] }>;
  exportPeriods(settings: PeriodSettings): Promise<{
    names: [string, string, string];
    measures: [string, string, string];
  }>;
}

export function tauriEngine(send: typeof invoke = invoke): StudioEngine {
  const metadata = () => ({ uuid: crypto.randomUUID(), generated: new Date().toISOString() });
  return {
    async catalogue() {
      const catalogue = await send<Catalogue>("studio_catalogue");
      if (catalogue.version !== 1) {
        throw { kind: "unavailable", message: "Cette version du moteur doit être mise à jour." } satisfies StudioError;
      }
      return catalogue;
    },
    validateSvg(settings, bindings) {
      return send("studio_svg_validate", { settings, bindings });
    },
    previewSvg(settings, samples) {
      return send("studio_svg_preview", { settings, samples });
    },
    exportDax(settings, bindings) {
      return send("studio_export_dax", { settings, bindings });
    },
    inspectSvg(settings, bindings, samples, cases) {
      return send("studio_inspect_svg", { settings, bindings, samples, cases });
    },
    previewDeneb(settings, rows) {
      return send("studio_deneb_preview", { settings, rows });
    },
    exportDeneb(settings) {
      return send("studio_export_deneb", { settings, metadata: metadata() });
    },
    saveDeneb(settings) {
      return send("studio_save_deneb", { settings, metadata: metadata() });
    },
    previewPeriods(example, days) {
      return send("studio_periods_preview", { example, days });
    },
    exportPeriods(settings) {
      return send("studio_export_periods", { settings });
    },
  };
}
