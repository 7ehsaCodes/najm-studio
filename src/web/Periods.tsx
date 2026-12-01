import { useCallback, useMemo } from "react";
import { ExportFeedback, useExportAction } from "./controls";
import type { Day, Month, PeriodSettings, StudioEngine } from "./engine";
import { usePreview } from "./previews";

const monthName = new Intl.DateTimeFormat("fr-FR", { month: "long", timeZone: "UTC" });
const monthYear = new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric", timeZone: "UTC" });
const weekdays = ["Lun.", "Mar.", "Mer.", "Jeu.", "Ven.", "Sam.", "Dim."];

export function newPeriodDraft(settings: PeriodSettings) {
  const today = new Date();
  return { ...settings, days: String(settings.days), month: today.getMonth() + 1, year: String(today.getFullYear()) };
}

function Calendar({ date, days, current = false }: { date: Month; days: Day[]; current?: boolean }) {
  const selected = new Set(days.map((day) => day.day));
  const start = (new Date(Date.UTC(date.year, date.month - 1, 1)).getUTCDay() + 6) % 7;
  const count = new Date(Date.UTC(date.year, date.month, 0)).getUTCDate();
  const title = monthYear.format(Date.UTC(date.year, date.month - 1, 1));
  return (
    <section className="calendar" data-current={current} aria-label={title}>
      <h3>{title}</h3>
      <div className="calendar-days">
        {weekdays.map((day) => <span className="weekday" key={day}>{day}</span>)}
        {Array.from({ length: start }, (_, index) => <span key={`blank-${index}`} />)}
        {Array.from({ length: count }, (_, index) => index + 1).map((day) => (
          <span key={day} className={selected.has(day) ? "chosen-day" : undefined}>
            {day}{selected.has(day) && <span className="sr-only">, jour comparé</span>}
          </span>
        ))}
      </div>
    </section>
  );
}

const fieldLabels = {
  dateColumn: "Colonne de dates", workingDayColumn: "Jour ouvré", measure: "Mesure", name: "Nom",
} as const;

export function Periods({ draft, onDraft, engine, maxDays }: {
  draft: ReturnType<typeof newPeriodDraft>;
  onDraft: (draft: ReturnType<typeof newPeriodDraft>) => void;
  engine: StudioEngine;
  maxDays: number;
}) {
  const action = useExportAction();
  const { dateColumn, workingDayColumn, measure, name, month } = draft;
  const year = Number(draft.year);
  const days = Number(draft.days);
  const validDays = Number.isInteger(days) && days >= 1 && days <= maxDays;
  const validYear = Number.isInteger(year) && year >= 1900 && year <= 2100;
  const settings = useMemo(() => ({
    dateColumn, workingDayColumn, measure, name, days,
  }), [dateColumn, workingDayColumn, measure, name, days]);
  const loadExample = useCallback(() => engine.previewPeriods({ month, year }, days), [engine, month, year, days]);
  const loadMeasures = useCallback(() => engine.exportPeriods(settings), [engine, settings]);
  const example = usePreview(validDays && validYear ? loadExample : undefined);
  const measures = usePreview(validDays ? loadMeasures : undefined);
  const previous = month === 1 ? { month: 12, year: year - 1 } : { month: month - 1, year };
  const exampleReady = validDays && validYear && !example.pending && example.value;
  const measuresReady = validDays && !measures.pending && measures.value;

  function change(patch: Partial<typeof draft>) {
    action.reset();
    onDraft({ ...draft, ...patch });
  }

  return (
    <>
      <div className="page-heading">
        <h1 id="working-heading" tabIndex={-1}>Comparaison de périodes</h1>
        <p>Compare les premiers jours ouvrés du mois affiché à ceux du mois précédent.</p>
      </div>
      <div className="editor periods">
        <section className="panel controls" aria-labelledby="period-settings">
          <h2 id="period-settings">Liaisons Power BI</h2>
          <fieldset disabled={action.pending}>
            {Object.entries(fieldLabels).map(([key, label]) => (
              <label key={key}>{label}
                <input className="reference" value={draft[key as keyof typeof fieldLabels]} spellCheck={false}
                  maxLength={key === "name" ? 60 : 256}
                  aria-invalid={measures.error?.kind === "field" && measures.error.field === label}
                  onChange={(event) => change({ [key]: event.target.value })} />
              </label>
            ))}
            <p className="muted">La colonne Jour ouvré vaut vrai ou 1 les jours travaillés et appartient à la table de dates.</p>
            <label>Jours ouvrés<input type="number" min={1} max={maxDays} value={draft.days}
              aria-invalid={!validDays} onChange={(event) => change({ days: event.target.value })} /></label>
            {!validDays && <p role="alert">Saisis un nombre entier entre 1 et {maxDays}.</p>}
            <div className="appearance">
              <label>Mois d’exemple<select value={month} onChange={(event) => change({ month: Number(event.target.value) })}>
                {Array.from({ length: 12 }, (_, index) => (
                  <option key={index} value={index + 1}>{monthName.format(Date.UTC(2026, index, 1))}</option>
                ))}
              </select></label>
              <label>Année<input type="number" min={1900} max={2100} value={draft.year}
                aria-invalid={!validYear} onChange={(event) => change({ year: event.target.value })} /></label>
            </div>
            {!validYear && <p role="alert">Saisis une année entre 1900 et 2100.</p>}
          </fieldset>
        </section>
        <section className="panel result" aria-labelledby="period-preview">
          <h2 id="period-preview">Jours comparés</h2>
          {example.error && <p role="alert">{example.error.message}</p>}
          {exampleReady ? (
            <div className="calendars">
              <Calendar date={previous} days={exampleReady.reference} />
              <Calendar date={{ year, month }} days={exampleReady.current} current />
            </div>
          ) : example.pending && <p role="status">Calcul du calendrier…</p>}
          <p className="muted">{exampleReady && `${exampleReady.current.length} jours de chaque côté. `}
            Exemple du lundi au vendredi, hors jours fériés français.</p>
          <div className="period-output">
            <h2>Mesures DAX</h2>
            {measures.error && <p role="alert">{measures.error.kind === "field" && `${measures.error.field} · `}{measures.error.message}</p>}
            {measuresReady && measuresReady.names.map((title, index) => (
              <div className="measure" key={index}>
                <span>{title}</span>
                <button className="secondary" aria-label={`Copier ${title}`} disabled={action.pending}
                  onClick={() => action.copy(async () => measuresReady.measures[index], "Mesure copiée")}>Copier</button>
              </div>
            ))}
            <ExportFeedback action={action} />
          </div>
        </section>
      </div>
    </>
  );
}
