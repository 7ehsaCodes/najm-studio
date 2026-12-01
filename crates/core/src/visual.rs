use std::fmt::Write as _;

pub mod bench;
mod catalog;
mod registry;

use registry::Renderer;
pub use registry::{Category, REGISTRY, TemplateDef};

const DAX_MEASURE_NAME: &str = "Visuel SVG";
const WIDTH: u32 = 520;
const HEIGHT: u32 = 246;
pub const ASPECT_HEIGHT: f32 = HEIGHT as f32 / WIDTH as f32;
const LEFT: f64 = 28.0;
const RAIL: f64 = 464.0;
const TARGET_POSITION: f64 = 0.8;
const RING_RADIUS: f64 = 64.0;
const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;
/// The card shared by every template: a plain rounded rectangle with a
/// half-pixel inset for the edge stroke. No decoration; the data leads.
const CARD: &str = "x='0.5' y='0.5' width='519' height='245' rx='16'";
/// Default accent: the gold of the "Ardoise et Or" palette.
pub const GOLD: [u8; 3] = [0xCC, 0xAA, 0x4B];

/// The Power BI background a visual is designed for. Each matches one theme of
/// the application and uses only the shared palette.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Surface {
    #[default]
    Light,
    Dark,
}

pub(crate) struct Colors {
    pub(crate) card: &'static str,
    pub(crate) edge: &'static str,
    pub(crate) label: &'static str,
    pub(crate) ink: &'static str,
    pub(crate) track: &'static str,
    pub(crate) favorable: &'static str,
    pub(crate) unfavorable: &'static str,
    pub(crate) marker: &'static str,
    pub(crate) reference: &'static str,
}

pub(crate) fn colors(surface: Surface) -> Colors {
    match surface {
        Surface::Light => Colors {
            card: "#FFFFFF",
            edge: "#E6E6E4",
            label: "#585858",
            ink: "#000000",
            track: "#ECECEA",
            favorable: "#7D6219",
            unfavorable: "#B3261E",
            marker: "#262933",
            reference: "#585858",
        },
        Surface::Dark => Colors {
            card: "#151517",
            edge: "#242427",
            label: "#9A9AA0",
            ink: "#FFFFFF",
            track: "#2B2B2F",
            favorable: "#CCAA4B",
            unfavorable: "#F2B8B5",
            marker: "#FFFFFF",
            reference: "#A7A8AD",
        },
    }
}

fn card(svg: &mut String, c: &Colors) {
    let _ = write!(svg, "<rect {CARD} fill='{}' stroke='{}'/>", c.card, c.edge);
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Template {
    #[default]
    Kpi,
    Ring,
    Comparison,
    Progress,
    Sparkline,
    Status,
    Delta,
    Bullet,
    Gauge,
    Share,
    Variance,
    Columns,
    Dumbbell,
    Range,
    Ranking,
    Rating,
    Metric,
    TargetValue,
    Area,
    WinLoss,
    DotTrend,
    Lollipop,
    DonutShare,
    Waffle,
    StepProgress,
    Thresholds,
    NegativeStatus,
    Ratio,
    HeatTiles,
    ChangeArrow,
}

/// What a binding refers to in the semantic model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingKind {
    /// A measure evaluated once in the visual's filter context.
    Measure,
    /// A measure evaluated for every value of the series axis.
    Series,
    /// A date or number column that orders a series.
    Axis,
}

pub struct BindingSpec {
    pub label: &'static str,
    pub default_measure: &'static str,
    pub default_sample: Option<f64>,
    /// Preview-only points for a `Series` binding, oldest first.
    pub default_series: &'static [f64],
    pub kind: BindingKind,
    pub required: bool,
}

const VALUE: BindingSpec = binding("Valeur", "[Ventes]", 842_000.0);
const TARGET: BindingSpec = binding("Objectif", "[Objectif de ventes]", 1_000_000.0);
const TREND: BindingSpec = BindingSpec {
    required: false,
    ..binding("Variation", "[Variation annuelle]", 0.124)
};

impl Template {
    pub const ALL: [Self; 30] = [
        Self::Kpi,
        Self::Ring,
        Self::Comparison,
        Self::Progress,
        Self::Sparkline,
        Self::Status,
        Self::Delta,
        Self::Bullet,
        Self::Gauge,
        Self::Share,
        Self::Variance,
        Self::Columns,
        Self::Dumbbell,
        Self::Range,
        Self::Ranking,
        Self::Rating,
        Self::Metric,
        Self::TargetValue,
        Self::Area,
        Self::WinLoss,
        Self::DotTrend,
        Self::Lollipop,
        Self::DonutShare,
        Self::Waffle,
        Self::StepProgress,
        Self::Thresholds,
        Self::NegativeStatus,
        Self::Ratio,
        Self::HeatTiles,
        Self::ChangeArrow,
    ];

    /// The registry entry that declares this template.
    pub fn def(self) -> &'static TemplateDef {
        &REGISTRY[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn description(self) -> &'static str {
        self.def().description
    }

    pub fn category(self) -> Category {
        self.def().category
    }

    /// Templates that draw one measure along a date or number axis.
    pub fn is_series(self) -> bool {
        self.def().renderer == Renderer::Series
    }

    pub fn bindings(self) -> &'static [BindingSpec] {
        self.def().bindings
    }
}

const fn binding(label: &'static str, measure: &'static str, sample: f64) -> BindingSpec {
    BindingSpec {
        label,
        default_measure: measure,
        default_sample: Some(sample),
        default_series: &[],
        kind: BindingKind::Measure,
        required: true,
    }
}

const fn series_value(measure: &'static str, series: &'static [f64]) -> BindingSpec {
    BindingSpec {
        label: "Valeur",
        default_measure: measure,
        default_sample: None,
        default_series: series,
        kind: BindingKind::Series,
        required: true,
    }
}

/// The series axis: a date or number column, so that points sort in order.
const AXIS: BindingSpec = BindingSpec {
    label: "Axe",
    default_measure: "'Date'[Mois]",
    default_sample: None,
    default_series: &[],
    kind: BindingKind::Axis,
    required: true,
};

/// Most recent points a series visual draws, to bound the Image URL length.
pub const SERIES_MAX_POINTS: usize = 24;

/// Preview samples for a template's default example values. A series
/// template receives its points; other templates one value per binding.
pub fn default_samples(template: Template) -> Vec<Option<f64>> {
    if template.is_series() {
        template
            .bindings()
            .iter()
            .flat_map(|binding| binding.default_series.iter().copied().map(Some))
            .collect()
    } else {
        template
            .bindings()
            .iter()
            .map(|binding| binding.default_sample)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TrendDirection {
    #[default]
    HigherIsBetter,
    LowerIsBetter,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TrendIcon {
    #[default]
    Arrow,
    Dot,
    None,
}

/// Decimal mark of displayed numbers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DecimalSeparator {
    /// `842,5` (French).
    #[default]
    Comma,
    /// `842.5`.
    Point,
}

/// Number of decimals of displayed numbers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Decimals {
    /// One decimal with a unit (`842,0 k`), two for fractional values, none
    /// for integers.
    #[default]
    Auto,
    Fixed(u8),
}

/// How large numbers are shortened.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Scaling {
    /// `k`, `M` and `Md` from a thousand.
    #[default]
    Compact,
    /// The full number with thin spaces between thousands: `842 000`.
    Full,
    /// A number of seconds as a duration: `48 s`, `4 min 48`, `1 h 12`,
    /// `2,5 j`.
    Duration,
}

/// How a visual displays the values of its measures. The preview and the
/// exported DAX apply the same rules.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NumberFormat {
    pub separator: DecimalSeparator,
    pub decimals: Decimals,
    pub scaling: Scaling,
    /// Text before the number, such as `$`.
    pub prefix: String,
    /// Text after the number and its unit, such as ` €`.
    pub suffix: String,
}

/// Largest fixed number of decimals.
pub const MAX_DECIMALS: u8 = 3;
/// Thousands separator: a narrow no-break space, as in French typography.
const THOUSANDS: char = '\u{202F}';

#[derive(Clone, Debug)]
pub struct VisualConfig {
    pub template: Template,
    pub title: String,
    pub accent: [u8; 3],
    pub width: u32,
    pub trend_direction: TrendDirection,
    pub trend_icon: TrendIcon,
    pub surface: Surface,
    pub number: NumberFormat,
    /// The value is itself a change (a growth, a variation): the Metric
    /// card shows its sign and colors it by `trend_direction`.
    pub signed: bool,
}

impl VisualConfig {
    pub fn new(template: Template) -> Self {
        let title = template.def().default_title;
        Self {
            template,
            title: title.to_owned(),
            accent: GOLD,
            width: WIDTH,
            trend_direction: TrendDirection::default(),
            trend_icon: TrendIcon::default(),
            surface: Surface::default(),
            number: NumberFormat::default(),
            signed: false,
        }
    }

    pub fn height(&self) -> u32 {
        ((u64::from(self.width.max(1)) * u64::from(HEIGHT) + u64::from(WIDTH / 2))
            / u64::from(WIDTH))
        .max(1) as u32
    }
}

pub(crate) fn xml_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\u{fffe}' | '\u{ffff}' => escaped.push(' '),
            character if character.is_control() => escaped.push(' '),
            character => escaped.push(character),
        }
    }
    escaped
}

fn fit_title(text: &str, width: f64, font_size: f64) -> String {
    // A conservative Segoe UI advance estimate keeps fallback fonts inside the
    // card as well. Export embeds the same fitted title as the native preview.
    fn advance(character: char) -> f64 {
        match character {
            'W' | 'M' | 'w' | 'm' | '@' => 1.05,
            'I' | 'i' | 'l' | ' ' | '.' | ',' | '\'' => 0.45,
            'A'..='Z' => 0.90,
            character if character.is_ascii() => 0.78,
            _ => 1.25,
        }
    }

    let text = text.trim();
    let capacity = width / font_size;
    if text.chars().map(advance).sum::<f64>() <= capacity {
        return xml_text(text);
    }

    let mut remaining = capacity - advance('…');
    let mut result: String = text
        .chars()
        .take_while(|character| {
            remaining -= advance(*character);
            remaining >= 0.0
        })
        .collect();
    result.push('…');
    xml_text(&result)
}

fn sample(samples: &[Option<f64>], index: usize) -> Option<f64> {
    samples
        .get(index)
        .copied()
        .flatten()
        .filter(|number| number.is_finite())
}

fn attainment(value: Option<f64>, target: Option<f64>) -> Option<f64> {
    let target = target.filter(|target| *target > 0.0)?;
    let ratio = value? / target;
    ratio.is_finite().then_some(ratio)
}

/// Units of the compact scaling, largest first.
const UNITS: [(f64, &str); 3] = [(1.0e9, " Md"), (1.0e6, " M"), (1.0e3, " k")];

/// A measure value as SVG text: `—` when blank, otherwise the number with its
/// unit, decimals, decimal mark, prefix and suffix. `dax::number` writes the
/// same rules in DAX.
pub(crate) fn format_number(value: Option<f64>, format: &NumberFormat) -> String {
    let Some(value) = value else {
        return "—".to_owned();
    };
    let fixed = match format.decimals {
        Decimals::Auto => None,
        Decimals::Fixed(count) => Some(usize::from(count.min(MAX_DECIMALS))),
    };
    if format.scaling == Scaling::Duration {
        return format!(
            "{}{}{}",
            xml_text(&format.prefix),
            duration_text(value, format.separator),
            xml_text(&format.suffix)
        );
    }
    let magnitude = value.abs();
    let body = if magnitude >= 1.0e12 {
        format!("{value:.2E}")
    } else if let Some((divisor, unit)) = UNITS
        .into_iter()
        .find(|(divisor, _)| format.scaling == Scaling::Compact && magnitude >= *divisor)
    {
        format!(
            "{}{unit}",
            fixed_decimals(value / divisor, fixed.unwrap_or(1))
        )
    } else {
        let decimals = fixed.unwrap_or(if value.fract() != 0.0 { 2 } else { 0 });
        let text = fixed_decimals(value, decimals);
        if format.scaling == Scaling::Full {
            group_thousands(&text)
        } else {
            text
        }
    };
    format!(
        "{}{}{}",
        xml_text(&format.prefix),
        with_separator(&body, format.separator),
        xml_text(&format.suffix)
    )
}

/// A number of seconds as a duration, the largest unit first: `48 s`,
/// `4 min 48`, `1 h 12`, then days with one decimal. `dax::number` writes
/// the same rules in DAX.
fn duration_text(seconds: f64, separator: DecimalSeparator) -> String {
    let rounded = seconds.round();
    let total = rounded.abs();
    let sign = if rounded < 0.0 { "-" } else { "" };
    if total < 60.0 {
        format!("{sign}{total:.0} s")
    } else if total < 3600.0 {
        format!(
            "{sign}{:.0} min {:02.0}",
            (total / 60.0).floor(),
            total % 60.0
        )
    } else if total < 86_400.0 {
        format!(
            "{sign}{:.0} h {:02.0}",
            (total / 3600.0).floor(),
            ((total % 3600.0) / 60.0).floor()
        )
    } else {
        with_separator(
            &format!("{sign}{} j", fixed_decimals(total / 86_400.0, 1)),
            separator,
        )
    }
}

/// Rounds half away from zero, like DAX `FORMAT`, then writes `decimals`
/// digits. Rust's own formatting rounds 1.25 to 1.2, DAX to 1.3.
fn fixed_decimals(value: f64, decimals: usize) -> String {
    let factor = 10_f64.powi(i32::try_from(decimals).unwrap_or(0));
    let rounded = (value * factor).round() / factor;
    let rounded = if rounded.is_finite() { rounded } else { value };
    let text = format!("{rounded:.decimals$}");
    // Avoid "-0" and "-0.0" for values that round to zero.
    if rounded == 0.0 {
        text.trim_start_matches('-').to_owned()
    } else {
        text
    }
}

/// Inserts the thousands separator into a plain `-1234567.89` number.
fn group_thousands(text: &str) -> String {
    let (sign, digits) = text
        .strip_prefix('-')
        .map_or(("", text), |digits| ("-", digits));
    let (integer, fraction) = digits
        .split_once('.')
        .map_or((digits, None), |(integer, fraction)| {
            (integer, Some(fraction))
        });
    let mut grouped = String::from(sign);
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            grouped.push(THOUSANDS);
        }
        grouped.push(digit);
    }
    if let Some(fraction) = fraction {
        grouped.push('.');
        grouped.push_str(fraction);
    }
    grouped
}

fn with_separator(text: &str, separator: DecimalSeparator) -> String {
    match separator {
        DecimalSeparator::Comma => text.replace('.', ","),
        DecimalSeparator::Point => text.to_owned(),
    }
}

fn percent(value: f64, signed: bool, separator: DecimalSeparator) -> String {
    let display = value * 100.0;
    let sign = if signed && value > 0.0 { "+" } else { "" };
    let text = if value.abs() > 1.0e306 {
        format!("{sign}{value:.2E} ×")
    } else if display.abs() >= 1.0e6 {
        format!("{sign}{display:.2E} %")
    } else if signed {
        format!("{sign}{} %", fixed_decimals(display, 1))
    } else {
        format!("{} %", fixed_decimals(display, 0))
    };
    with_separator(&text, separator)
}

fn trend_symbols(icon: TrendIcon) -> [&'static str; 3] {
    match icon {
        TrendIcon::Arrow => ["↑ ", "↓ ", "→ "],
        TrendIcon::Dot => ["● ", "● ", "● "],
        TrendIcon::None => ["", "", ""],
    }
}

fn trend_color(value: Option<f64>, direction: TrendDirection, c: &Colors) -> &'static str {
    let Some(value) = value.filter(|value| *value != 0.0) else {
        return c.label;
    };
    if (value > 0.0) == (direction == TrendDirection::HigherIsBetter) {
        c.favorable
    } else {
        c.unfavorable
    }
}

pub fn preview(config: &VisualConfig, samples: &[Option<f64>]) -> String {
    catalog::render(config, samples, None, &colors(config.surface))
}

pub fn invalid_binding(template: Template, bindings: &[String]) -> Option<&'static str> {
    template
        .bindings()
        .iter()
        .enumerate()
        .find_map(|(index, spec)| {
            let binding = bindings.get(index).map_or("", |binding| binding.trim());
            let valid = if binding.is_empty() {
                !spec.required
            } else if spec.kind == BindingKind::Axis {
                column_reference(binding)
            } else {
                measure_reference(binding)
            };
            (!valid).then_some(spec.label)
        })
}

pub fn export_dax(config: &VisualConfig, bindings: &[String]) -> Result<String, &'static str> {
    if let Some(label) = invalid_binding(config.template, bindings) {
        return Err(label);
    }
    Ok(catalog::render(
        config,
        &[],
        Some(bindings),
        &colors(config.surface),
    ))
}

pub(crate) fn measure_reference(reference: &str) -> bool {
    parse_reference(reference)
        .is_some_and(|(_, name)| !name.trim().eq_ignore_ascii_case(DAX_MEASURE_NAME))
}

/// A series axis must name its table, `'Date'[Mois]` or `Date[Mois]`, so that
/// `ALLSELECTED` receives a column rather than a measure.
pub(crate) fn column_reference(reference: &str) -> bool {
    parse_reference(reference).is_some_and(|(qualified, _)| qualified)
}

/// Parses `[Name]`, `Table[Name]` or `'Table'[Name]`. Returns whether a table
/// is named, and the unescaped name.
fn parse_reference(reference: &str) -> Option<(bool, String)> {
    if reference.chars().any(char::is_control) {
        return None;
    }
    let qualified = !reference.starts_with('[');
    let mut chars = reference.chars().peekable();
    match chars.next() {
        Some('[') => {}
        Some('\'') => {
            let mut table_has_text = false;
            loop {
                match chars.next() {
                    Some('\'') if chars.peek() == Some(&'\'') => {
                        chars.next();
                        table_has_text = true;
                    }
                    Some('\'') if table_has_text && chars.next() == Some('[') => break,
                    Some('\'') | None => return None,
                    Some(character) => table_has_text |= !character.is_whitespace(),
                }
            }
        }
        Some(first) if first.is_alphabetic() || first == '_' => loop {
            match chars.next() {
                Some('[') => break,
                Some(character) if character.is_alphanumeric() || character == '_' => {}
                _ => return None,
            }
        },
        _ => return None,
    }
    let mut name = String::new();
    loop {
        match chars.next() {
            Some(']') if chars.peek() == Some(&']') => {
                chars.next();
                name.push(']');
            }
            Some(']') => {
                return (chars.next().is_none() && !name.trim().is_empty())
                    .then_some((qualified, name));
            }
            Some('[') | None => return None,
            Some(character) => name.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_thirty_distinct_designs_with_live_previews_and_exports() {
        use std::collections::HashSet;

        let mut names = HashSet::new();
        let mut designs = HashSet::new();
        for template in Template::ALL {
            assert!(names.insert(template.name()));
            let mut config = VisualConfig::new(template);
            config.title = "Équipe <A> & 50%".to_owned();
            let bindings: Vec<_> = template
                .bindings()
                .iter()
                .enumerate()
                .map(|(index, _)| format!("'Rapport d''essai'[Liaison {}]", index + 1))
                .collect();
            let first = preview(&config, &[Some(4.2), Some(3.0), Some(2.0), Some(1.0)]);
            let second = preview(&config, &[Some(1.0), Some(2.0), Some(3.0), Some(4.0)]);
            assert_ne!(first, second, "{}", template.name());
            assert!(designs.insert(first), "{}", template.name());

            let dax = export_dax(&config, &bindings).unwrap();
            assert!(dax.contains("RETURN\n    \"data:image/svg+xml,\""));
            assert!(dax.contains("%C3%89quipe%20%26lt%3BA%26gt%3B%20%26amp%3B%2050%25"));
            assert!(dax.ends_with("%3C/g%3E%3C/svg%3E\"\n"));
            assert!(!dax.contains(['\u{1}', '\u{2}']));
            if template.is_series() {
                let (value, axis) = (&bindings[0], &bindings[1]);
                assert!(dax.starts_with("Visuel SVG =\nVAR __Points = TOPN(24, "));
                assert!(dax.contains(&format!("ALLSELECTED({axis}), \"@v\", {value})")));
                assert!(dax.contains("CONCATENATEX(__Indexed, "));
                assert!(!dax.contains("__Measure"));
            } else {
                assert!(dax.starts_with("Visuel SVG =\nVAR __Measure1"));
                for (index, reference) in bindings.iter().enumerate() {
                    assert!(dax.contains(&format!("VAR __Measure{} = {reference}\n", index + 1)));
                }
            }
            for spec in template.bindings() {
                assert!(!dax.contains(spec.default_measure));
            }
        }
        assert_eq!(names.len(), 30);
    }

    #[test]
    fn exported_dax_has_no_long_float_constants() {
        // Readable DAX: numbers written by the generator keep at most four
        // decimals, so binary float artifacts such as 371.20000000000005 never
        // reach the user.
        for template in Template::ALL {
            let config = VisualConfig::new(template);
            let bindings: Vec<_> = template
                .bindings()
                .iter()
                .map(|binding| binding.default_measure.to_owned())
                .collect();
            let dax = export_dax(&config, &bindings).unwrap();
            let mut decimals = None;
            for character in dax.chars() {
                decimals = match (character, decimals) {
                    ('.', _) => Some(0),
                    ('0'..='9', Some(count)) => Some(count + 1),
                    _ => None,
                };
                assert!(
                    decimals.is_none_or(|count| count <= 4),
                    "{}: long constant in DAX",
                    template.name()
                );
            }
        }
    }

    #[test]
    fn export_accepts_measure_references_and_an_empty_optional_trend() {
        let config = VisualConfig::new(Template::Kpi);
        let mut bindings = [
            "  'Table d''exemple'[Valeur]] nette]  ".to_owned(),
            "Objectifs[Total]".to_owned(),
            String::new(),
        ];
        let dax = export_dax(&config, &bindings).unwrap();
        assert!(dax.contains("VAR __Measure1 = 'Table d''exemple'[Valeur]] nette]\n"));
        assert!(dax.contains("VAR __Measure3 = BLANK()\n"));
        for invalid in [
            "",
            "[]",
            "[ ]",
            "Valeur",
            "[a] + [b]",
            "[a]\nVAR __X = 0",
            "[Visuel SVG]",
            "'t'[visuel svg]",
            "Unclosed[x",
            "'a'[]",
            "[x]]",
        ] {
            bindings[0] = invalid.to_owned();
            assert_eq!(export_dax(&config, &bindings), Err("Valeur"), "{invalid}");
        }
        bindings[0] = "[Valeur]".to_owned();
        bindings[2] = "SUM([a])".to_owned();
        assert_eq!(invalid_binding(Template::Kpi, &bindings), Some("Variation"));
    }

    #[test]
    fn compact_previews_escape_text_and_keep_their_view_box() {
        for template in Template::ALL {
            let mut config = VisualConfig::new(template);
            config.width = 320;
            config.title = "Équipe <A> & B".to_owned();
            let svg = preview(&config, &[]);
            assert!(svg.contains("width='320' height='151' viewBox='0 0 520 246'"));
            assert!(svg.contains("Équipe &lt;A&gt; &amp; B"));
        }
    }

    #[test]
    fn kpi_distinguishes_missing_target_and_over_target_values() {
        let config = VisualConfig::new(Template::Kpi);
        let missing = preview(&config, &[Some(50.0), Some(0.0), None]);
        assert!(missing.contains("Objectif —"));
        assert!(missing.contains("stroke-width='2' opacity='0'"));
        let above = preview(&config, &[Some(150.0), Some(100.0), Some(-0.124)]);
        assert!(above.contains("150 %"));
        assert!(above.contains("width='464.00' height='8'"));
        assert!(above.contains("↓ -12,4 %"));
    }

    #[test]
    fn ring_labels_extreme_ratios_without_overflow() {
        let config = VisualConfig::new(Template::Ring);
        assert!(preview(&config, &[Some(1.0e308), Some(1.0)]).contains("1,00E308 ×"));
    }

    #[test]
    fn progress_distinguishes_unavailable_targets_and_caps_the_track() {
        let config = VisualConfig::new(Template::Progress);
        let missing = preview(&config, &[Some(37.0), Some(0.0)]);
        assert!(missing.contains("Objectif —"));
        assert!(missing.contains("width='0.00' height='18'"));
        let above = preview(&config, &[Some(60.0), Some(48.0)]);
        assert!(above.contains("125 %"));
        assert!(above.contains("width='464.00' height='18'"));
    }

    #[test]
    fn number_format_controls_units_decimals_marks_and_affixes() {
        let mut format = NumberFormat::default();
        // French default: comma, compact units, automatic decimals.
        assert_eq!(format_number(Some(842_000.0), &format), "842,0 k");
        assert_eq!(format_number(Some(1_250_000.0), &format), "1,3 M");
        assert_eq!(format_number(Some(12.5), &format), "12,50");
        assert_eq!(format_number(Some(48.0), &format), "48");
        assert_eq!(format_number(None, &format), "—");
        // Full numbers group thousands with a narrow no-break space.
        format.scaling = Scaling::Full;
        assert_eq!(
            format_number(Some(-1_234_567.0), &format),
            "-1\u{202F}234\u{202F}567"
        );
        format.decimals = Decimals::Fixed(1);
        assert_eq!(format_number(Some(842_000.25), &format), "842\u{202F}000,3");
        // Point separator, compact units with fixed decimals, prefix and suffix.
        format = NumberFormat {
            separator: DecimalSeparator::Point,
            decimals: Decimals::Fixed(2),
            scaling: Scaling::Compact,
            prefix: "$".to_owned(),
            suffix: " <HT>".to_owned(),
        };
        assert_eq!(
            format_number(Some(842_000.0), &format),
            "$842.00 k &lt;HT&gt;"
        );
        assert_eq!(format_number(None, &format), "—");
        assert_eq!(percent(0.124, true, DecimalSeparator::Comma), "+12,4 %");
    }

    #[test]
    fn signed_metrics_show_and_color_the_sign_of_a_change() {
        let mut config = VisualConfig::new(Template::Metric);
        config.signed = true;
        config.number.suffix = " %".to_owned();
        let colors = colors(Surface::Light);
        let rise = preview(&config, &[Some(12.4)]);
        assert!(rise.contains("+12,40 %"), "{rise}");
        assert!(rise.contains(&format!("fill='{}' font-size='68'", colors.favorable)));
        let fall = preview(&config, &[Some(-3.0)]);
        assert!(fall.contains(&format!("fill='{}' font-size='68'", colors.unfavorable)));
        config.trend_direction = TrendDirection::LowerIsBetter;
        let rise = preview(&config, &[Some(12.4)]);
        assert!(rise.contains(&format!("fill='{}' font-size='68'", colors.unfavorable)));
        let dax = export_dax(&config, &["[Croissance]".to_owned()]).unwrap();
        assert!(dax.contains("__Measure1 > 0, \"+\""), "{dax}");
        // Unsigned metrics keep the ink.
        config.signed = false;
        assert!(
            preview(&config, &[Some(12.4)])
                .contains(&format!("fill='{}' font-size='68'", colors.ink))
        );
    }

    #[test]
    fn exported_numbers_follow_the_same_format() {
        let mut config = VisualConfig::new(Template::Metric);
        config.number = NumberFormat {
            separator: DecimalSeparator::Comma,
            decimals: Decimals::Fixed(1),
            scaling: Scaling::Full,
            prefix: String::new(),
            suffix: " €".to_owned(),
        };
        let dax = export_dax(&config, &["[Ventes]".to_owned()]).unwrap();
        // Grouping commas become narrow spaces, then the point becomes a comma.
        assert!(dax.contains(
            "SUBSTITUTE(SUBSTITUTE(FORMAT(__Measure1, \"#,0.0\", \"en-US\"), \",\", \"%E2%80%AF\"), \".\", \",\") & \"%20%E2%82%AC\""
        ));
        assert!(!dax.contains("\"%20k\""));
        let preview = preview(&config, &[Some(842_000.0)]);
        assert!(preview.contains("842\u{202F}000,0 €"));
    }

    #[test]
    fn durations_show_in_the_largest_readable_unit() {
        let format = NumberFormat {
            scaling: Scaling::Duration,
            ..NumberFormat::default()
        };
        let show = |seconds: f64| format_number(Some(seconds), &format);
        assert_eq!(show(48.2), "48 s");
        assert_eq!(show(288.0), "4 min 48");
        assert_eq!(show(4320.0), "1 h 12");
        assert_eq!(show(216_000.0), "2,5 j");
        assert_eq!(format_number(None, &format), "—");
        let mut config = VisualConfig::new(Template::Metric);
        config.number = format;
        let dax = export_dax(&config, &["[DMT]".to_owned()]).unwrap();
        assert!(dax.contains("ROUND(__Measure1, 0)"), "{dax}");
        assert!(dax.contains("\"%20min%20\""));
        assert!(dax.contains("\"%20h%20\""));
        assert!(preview(&config, &[Some(288.0)]).contains("4 min 48"));
    }

    #[test]
    fn sparkline_skips_blank_points_and_scales_large_signed_samples() {
        let config = VisualConfig::new(Template::Sparkline);
        let svg = preview(&config, &[Some(-1.0e308), None, Some(0.0), Some(1.0e308)]);
        // Three points remain: first at x 35, middle at 260, last at 485, from
        // the lowest y (193) to the highest (130).
        assert!(svg.contains("points='35.00,193.00 260.00,161.50 485.00,130.00'"));
        assert!(svg.contains("1,00E308"));
        assert!(svg.contains("3 périodes"));
        assert!(!svg.contains("NaN") && !svg.contains("inf"));
    }

    #[test]
    fn series_previews_handle_flat_short_and_long_series() {
        let config = VisualConfig::new(Template::Sparkline);
        // A flat series sits halfway instead of dividing by zero.
        let flat = preview(&config, &[Some(5.0), Some(5.0)]);
        assert!(flat.contains("points='35.00,161.50 485.00,161.50'"));
        // One point cannot show a trend.
        let short = preview(&config, &[Some(5.0)]);
        assert!(short.contains("Données insuffisantes"));
        assert!(!short.contains("<polyline"));
        // Only the most recent points are drawn.
        let long: Vec<_> = (0..30).map(|value| Some(f64::from(value))).collect();
        assert!(preview(&config, &long).contains(&format!("{SERIES_MAX_POINTS} périodes")));
    }

    #[test]
    fn columns_start_from_a_zero_baseline_with_negative_values() {
        let config = VisualConfig::new(Template::Columns);
        let svg = preview(&config, &[Some(-10.0), Some(30.0)]);
        // Zero sits a quarter of the way up the 70-point range: 198 - 17.5.
        assert!(svg.contains("y1='180.50' y2='180.50'"));
        // The negative column hangs below zero, the positive one rises above.
        assert!(svg.contains("y='180.50' width='42.00' height='17.50'"));
        assert!(svg.contains("y='128.00' width='42.00' height='52.50'"));
    }

    #[test]
    fn series_axis_must_be_a_qualified_column() {
        let template = Template::Sparkline;
        for valid in [
            "'Date'[Mois]",
            "Date[Mois]",
            "'Calendrier fiscal'[Fin de mois]",
        ] {
            let bindings = ["[Ventes]".to_owned(), valid.to_owned()];
            assert_eq!(invalid_binding(template, &bindings), None, "{valid}");
        }
        for invalid in ["[Mois]", "SUM(x)", "'Date'", "", "Date[Mois] + 1"] {
            let bindings = ["[Ventes]".to_owned(), invalid.to_owned()];
            assert_eq!(
                invalid_binding(template, &bindings),
                Some("Axe"),
                "{invalid}"
            );
        }
        let bindings = ["SUM(x)".to_owned(), "'Date'[Mois]".to_owned()];
        assert_eq!(invalid_binding(template, &bindings), Some("Valeur"));
    }

    #[test]
    fn series_export_follows_the_axis_and_keeps_the_measure_inline() {
        let config = VisualConfig::new(Template::Columns);
        let dax = export_dax(&config, &["[Ventes]".to_owned(), "'Date'[Mois]".to_owned()]).unwrap();
        assert!(dax.contains(
            "VAR __Points = TOPN(24, FILTER(ADDCOLUMNS(ALLSELECTED('Date'[Mois]), \"@v\", [Ventes]), NOT(ISBLANK([@v]))), 'Date'[Mois], DESC)"
        ));
        assert!(dax.contains("VAR __Low = MIN(0, MINX(__Points, [@v]))"));
        assert!(dax.contains("IF(__Count < 2, "));
        assert!(dax.contains("[@i], ASC)"));
    }

    #[test]
    fn status_respects_threshold_direction_and_missing_data() {
        let mut config = VisualConfig::new(Template::Status);
        let samples = [Some(96.0), Some(95.0)];
        assert!(preview(&config, &samples).contains("Seuil atteint"));
        config.trend_direction = TrendDirection::LowerIsBetter;
        assert!(preview(&config, &samples).contains("Seuil non atteint"));
        assert!(preview(&config, &[]).contains("Données manquantes"));
    }
}
