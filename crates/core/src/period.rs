//! Business period comparison.
//!
//! The first rule compares the first N working days of the month being
//! viewed with the first N working days of the previous month. Both sides
//! use the same number of days: N, or fewer when one month has fewer
//! eligible days. Working days come from a flag column of the model's date
//! table, so its holidays apply. The tool writes three measures: the current
//! period, the reference period and the change in percent.

use std::fmt::Write as _;

use crate::visual::{column_reference, measure_reference};

/// Largest number of working days a rule may compare.
pub const MAX_DAYS: u8 = 23;

/// Inputs of the comparison, as DAX references to the semantic model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodComparison {
    /// Date column of the date table, such as `'DimDate'[Date]`.
    pub date_column: String,
    /// Working-day flag of the same table, true or 1 on working days.
    pub working_day_column: String,
    /// Measure to compare, such as `[Ventes]`.
    pub measure: String,
    /// Number of working days from the start of each month.
    pub days: u8,
    /// Short name that prefixes the three measure names.
    pub name: String,
}

impl Default for PeriodComparison {
    fn default() -> Self {
        Self {
            date_column: "'DimDate'[Date]".to_owned(),
            working_day_column: "'DimDate'[Jour ouvré]".to_owned(),
            measure: "[Ventes]".to_owned(),
            days: 10,
            name: "Ventes".to_owned(),
        }
    }
}

/// The three copy-ready measures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodMeasures {
    pub current: String,
    pub reference: String,
    pub change: String,
}

/// The first field that needs fixing, as its label.
pub fn invalid_field(comparison: &PeriodComparison) -> Option<&'static str> {
    let date_table = table_of(comparison.date_column.trim());
    if !column_reference(comparison.date_column.trim()) {
        Some("Colonne de dates")
    } else if !column_reference(comparison.working_day_column.trim())
        || table_of(comparison.working_day_column.trim()) != date_table
    {
        Some("Jour ouvré")
    } else if !measure_reference(comparison.measure.trim()) {
        Some("Mesure")
    } else if !(1..=MAX_DAYS).contains(&comparison.days) {
        Some("Jours ouvrés")
    } else if measure_name(&comparison.name).is_empty() {
        Some("Nom")
    } else {
        None
    }
}

/// Table part of a qualified column reference, unquoted and lower-cased so
/// `'DimDate'[Date]` and `DimDate[Date]` match.
fn table_of(reference: &str) -> String {
    let table = reference.split('[').next().unwrap_or_default();
    table.trim_matches('\'').replace("''", "'").to_lowercase()
}

/// The table reference to clear, quoted the way the user wrote it.
fn table_reference(column: &str) -> &str {
    column.split('[').next().unwrap_or_default()
}

/// A measure name without characters DAX does not allow in names.
fn measure_name(name: &str) -> String {
    name.chars()
        .filter(|character| !matches!(character, '[' | ']' | '\'' | '"') && !character.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}

impl PeriodComparison {
    pub fn names(&self) -> [String; 3] {
        let name = measure_name(&self.name);
        let days = self.days;
        [
            format!("{name} · {days} j. ouvrés"),
            format!("{name} · {days} j. ouvrés M-1"),
            format!("{name} · écart {days} j. ouvrés %"),
        ]
    }

    /// The three measures, or the label of the field to fix.
    pub fn measures(&self) -> Result<PeriodMeasures, &'static str> {
        if let Some(field) = invalid_field(self) {
            return Err(field);
        }
        let date = self.date_column.trim();
        let flag = self.working_day_column.trim();
        let measure = self.measure.trim();
        let table = table_reference(date);
        let days = self.days;
        let [current_name, reference_name, change_name] = self.names();

        // Both measures share the day selection; only the side changes.
        let side = |name: &str, use_current: bool| {
            let mut dax = format!("{name} =\n");
            writeln!(
                dax,
                "-- Les {days} premiers jours ouvrés du mois affiché et du mois précédent."
            )
            .unwrap();
            writeln!(dax, "-- Les deux côtés comptent le même nombre de jours ; les autres filtres sont conservés.").unwrap();
            writeln!(dax, "-- Les listes de jours ignorent les filtres de la table de dates (segment de mois compris).").unwrap();
            writeln!(dax, "VAR __Fin = MAX({date})").unwrap();
            writeln!(dax, "VAR __DebutMois = DATE(YEAR(__Fin), MONTH(__Fin), 1)").unwrap();
            writeln!(dax, "VAR __DebutPrecedent = EDATE(__DebutMois, -1)").unwrap();
            writeln!(dax, "VAR __FinPrecedent = EOMONTH(__DebutPrecedent, 0)").unwrap();
            writeln!(
                dax,
                "VAR __JoursMois = CALCULATETABLE(FILTER(ALL({date}, {flag}), {date} >= __DebutMois && {date} <= __Fin && {flag}), REMOVEFILTERS({table}))"
            )
            .unwrap();
            writeln!(
                dax,
                "VAR __JoursPrecedent = CALCULATETABLE(FILTER(ALL({date}, {flag}), {date} >= __DebutPrecedent && {date} <= __FinPrecedent && {flag}), REMOVEFILTERS({table}))"
            )
            .unwrap();
            writeln!(
                dax,
                "VAR __Nombre = MIN({days}, MIN(COUNTROWS(__JoursMois), COUNTROWS(__JoursPrecedent)))"
            )
            .unwrap();
            let days_table = if use_current {
                "__JoursMois"
            } else {
                "__JoursPrecedent"
            };
            writeln!(
                dax,
                "VAR __Jours = TOPN(__Nombre, {days_table}, {date}, ASC)"
            )
            .unwrap();
            writeln!(dax, "RETURN").unwrap();
            writeln!(
                dax,
                "    IF(__Nombre > 0, CALCULATE({measure}, REMOVEFILTERS({table}), __Jours))"
            )
            .unwrap();
            dax
        };
        let change = format!(
            "{change_name} =\n-- Vide quand la période de référence est vide ou nulle.\nVAR __Actuel = [{current_name}]\nVAR __Reference = [{reference_name}]\nRETURN\n    IF(NOT(ISBLANK(__Reference)) && __Reference <> 0, DIVIDE(__Actuel - __Reference, __Reference))\n"
        );
        Ok(PeriodMeasures {
            current: side(&current_name, true),
            reference: side(&reference_name, false),
            change,
        })
    }
}

/// A calendar date for the preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Day {
    /// Monday = 0 … Sunday = 6.
    pub fn weekday(self) -> u32 {
        // Sakamoto's method, shifted so that Monday is 0.
        const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut year = self.year;
        if self.month < 3 {
            year -= 1;
        }
        let sunday_first = (year + year / 4 - year / 100
            + year / 400
            + OFFSETS[(self.month - 1) as usize]
            + self.day as i32)
            .rem_euclid(7);
        ((sunday_first + 6) % 7) as u32
    }

    /// `jj/mm` for the preview list.
    pub fn short(self) -> String {
        format!("{:02}/{:02}", self.day, self.month)
    }
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

/// Easter Sunday (anonymous Gregorian algorithm).
fn easter(year: i32) -> Day {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    Day {
        year,
        month: month as u32,
        day: day as u32,
    }
}

fn add_days(day: Day, count: u32) -> Day {
    let mut result = day;
    for _ in 0..count {
        if result.day < days_in_month(result.year, result.month) {
            result.day += 1;
        } else if result.month < 12 {
            result = Day {
                year: result.year,
                month: result.month + 1,
                day: 1,
            };
        } else {
            result = Day {
                year: result.year + 1,
                month: 1,
                day: 1,
            };
        }
    }
    result
}

/// French public holidays, for the example calendar only. The exported
/// measures use the model's working-day flag.
fn french_holiday(day: Day) -> bool {
    let fixed = [
        (1, 1),
        (5, 1),
        (5, 8),
        (7, 14),
        (8, 15),
        (11, 1),
        (11, 11),
        (12, 25),
    ];
    if fixed.contains(&(day.month, day.day)) {
        return true;
    }
    let sunday = easter(day.year);
    [1, 39, 50]
        .into_iter()
        .any(|offset| add_days(sunday, offset) == day)
}

/// Working days of a month in the example calendar: Monday to Friday,
/// French public holidays excluded.
fn example_working_days(year: i32, month: u32) -> Vec<Day> {
    (1..=days_in_month(year, month))
        .map(|day| Day { year, month, day })
        .filter(|day| day.weekday() < 5 && !french_holiday(*day))
        .collect()
}

/// The days each side compares for a month in the example calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExampleDays {
    pub current: Vec<Day>,
    pub reference: Vec<Day>,
}

/// Mirrors the measures on the example calendar: the first `days` working
/// days of the month and of the previous month, capped to the same count.
pub fn example_days(year: i32, month: u32, days: u8) -> ExampleDays {
    let (previous_year, previous_month) = if month == 1 {
        (year - 1, 12)
    } else {
        (year, month - 1)
    };
    let current = example_working_days(year, month);
    let reference = example_working_days(previous_year, previous_month);
    let count = usize::from(days).min(current.len()).min(reference.len());
    ExampleDays {
        current: current[..count].to_vec(),
        reference: reference[..count].to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_share_the_day_rule_and_keep_other_filters() {
        let comparison = PeriodComparison::default();
        let measures = comparison.measures().unwrap();
        assert!(measures.current.starts_with("Ventes · 10 j. ouvrés =\n"));
        assert!(
            measures
                .reference
                .starts_with("Ventes · 10 j. ouvrés M-1 =\n")
        );
        for side in [&measures.current, &measures.reference] {
            assert!(side.contains("VAR __Fin = MAX('DimDate'[Date])"));
            assert!(side.contains("FILTER(ALL('DimDate'[Date], 'DimDate'[Jour ouvré]),"));
            // A month slicer on the date table must not empty the day lists.
            assert_eq!(side.matches("), REMOVEFILTERS('DimDate'))").count(), 2);
            assert!(side.contains(
                "VAR __Nombre = MIN(10, MIN(COUNTROWS(__JoursMois), COUNTROWS(__JoursPrecedent)))"
            ));
            assert!(side.contains("CALCULATE([Ventes], REMOVEFILTERS('DimDate'), __Jours)"));
        }
        assert!(
            measures
                .current
                .contains("TOPN(__Nombre, __JoursMois, 'DimDate'[Date], ASC)")
        );
        assert!(
            measures
                .reference
                .contains("TOPN(__Nombre, __JoursPrecedent, 'DimDate'[Date], ASC)")
        );
        assert!(
            measures
                .change
                .contains("VAR __Actuel = [Ventes · 10 j. ouvrés]")
        );
        assert!(
            measures
                .change
                .contains("VAR __Reference = [Ventes · 10 j. ouvrés M-1]")
        );
        assert!(measures.change.contains("__Reference <> 0"));
    }

    #[test]
    fn invalid_fields_are_named() {
        let valid = PeriodComparison::default();
        let check = |change: fn(&mut PeriodComparison)| {
            let mut comparison = valid.clone();
            change(&mut comparison);
            invalid_field(&comparison)
        };
        assert_eq!(invalid_field(&valid), None);
        assert_eq!(
            check(|c| c.date_column = "[Date]".into()),
            Some("Colonne de dates")
        );
        assert_eq!(
            check(|c| c.working_day_column = "Autre[Ouvré]".into()),
            Some("Jour ouvré")
        );
        assert_eq!(
            check(|c| c.working_day_column = "DimDate[Ouvré]".into()),
            None
        );
        assert_eq!(check(|c| c.measure = "SUM(x)".into()), Some("Mesure"));
        assert_eq!(check(|c| c.days = 0), Some("Jours ouvrés"));
        assert_eq!(check(|c| c.days = MAX_DAYS + 1), Some("Jours ouvrés"));
        assert_eq!(check(|c| c.name = " [] ".into()), Some("Nom"));
        let mut quoted = valid.clone();
        quoted.name = "Ventes \"nettes\"".into();
        assert!(
            quoted
                .measures()
                .unwrap()
                .current
                .starts_with("Ventes nettes · 10 j. ouvrés =")
        );
    }

    #[test]
    fn example_calendar_skips_weekends_and_french_holidays() {
        // 2026-05-01 (Friday) and 2026-05-08 (Friday) are holidays; Ascension
        // is Thursday 2026-05-14 and Whit Monday 2026-05-25.
        let may = example_working_days(2026, 5);
        assert_eq!(may.first().unwrap().short(), "04/05");
        assert!(!may.iter().any(|day| [8, 14, 25].contains(&day.day)));
        assert_eq!(may.len(), 17);
        assert_eq!(
            easter(2026),
            Day {
                year: 2026,
                month: 4,
                day: 5
            }
        );
        assert_eq!(
            Day {
                year: 2026,
                month: 11,
                day: 12
            }
            .weekday(),
            3
        );
    }

    #[test]
    fn both_sides_use_the_same_number_of_days() {
        // May 2026 has 17 example working days, April 2026 has 21.
        let days = example_days(2026, 5, 20);
        assert_eq!(days.current.len(), 17);
        assert_eq!(days.reference.len(), 17);
        assert_eq!(days.reference.first().unwrap().short(), "01/04");
        let january = example_days(2027, 1, 5);
        assert_eq!(january.reference.first().unwrap().short(), "01/12");
        assert_eq!(january.current.first().unwrap().short(), "04/01");
    }
}
