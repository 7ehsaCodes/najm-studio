use pbis_core::{deneb, period, visual};
use serde::{Deserialize, Serialize};
use visual::{BindingKind, Template};

const MAX_LABEL: usize = 1024;
const MAX_ROWS: usize = 500;
const MAX_ROWS_BYTES: usize = 64 * 1024;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StudioError {
    Field { field: String, message: String },
    Row { line: usize, message: String },
    Unavailable { message: String },
}

fn invalid(field: &str, message: &str) -> StudioError {
    StudioError::Field {
        field: field.into(),
        message: message.into(),
    }
}

fn bounded(field: &str, text: &str) -> Result<(), StudioError> {
    if text.len() > MAX_LABEL {
        return Err(invalid(field, "Le texte est trop long."));
    }
    if text.chars().any(char::is_control) {
        return Err(invalid(
            field,
            "Le texte contient un caractère de contrôle.",
        ));
    }
    Ok(())
}

fn svg_id(template: Template) -> &'static str {
    match template {
        Template::Kpi => "kpi",
        Template::Ring => "ring",
        Template::Comparison => "comparison",
        Template::Progress => "progress",
        Template::Sparkline => "sparkline",
        Template::Status => "status",
        Template::Delta => "delta",
        Template::Bullet => "bullet",
        Template::Gauge => "gauge",
        Template::Share => "share",
        Template::Variance => "variance",
        Template::Columns => "columns",
        Template::Dumbbell => "dumbbell",
        Template::Range => "range",
        Template::Ranking => "ranking",
        Template::Rating => "rating",
        Template::Metric => "metric",
        Template::TargetValue => "target-value",
        Template::Area => "area",
        Template::WinLoss => "win-loss",
        Template::DotTrend => "dot-trend",
        Template::Lollipop => "lollipop",
        Template::DonutShare => "donut-share",
        Template::Waffle => "waffle",
        Template::StepProgress => "step-progress",
        Template::Thresholds => "thresholds",
        Template::NegativeStatus => "negative-status",
        Template::Ratio => "ratio",
        Template::HeatTiles => "heat-tiles",
        Template::ChangeArrow => "change-arrow",
    }
}

fn deneb_id(kind: deneb::ChartKind) -> &'static str {
    use deneb::ChartKind::*;
    match kind {
        Dumbbell => "dumbbell",
        TargetBars => "target-bars",
        Ranking => "ranking",
        Trend => "trend",
        YearOverYear => "year-over-year",
        Waterfall => "waterfall",
        Stacked => "stacked",
        Donut => "donut",
        Heatmap => "heatmap",
        Scatter => "scatter",
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    label: &'static str,
    reference: &'static str,
    kind: &'static str,
    required: bool,
    sample_percent: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SvgTemplate {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: &'static str,
    title: &'static str,
    width: u32,
    bindings: Vec<Binding>,
    samples: Vec<Option<f64>>,
    trend_icon: bool,
    trend_direction: bool,
    signed: bool,
}

#[derive(Serialize)]
pub struct DenebRole {
    name: &'static str,
    description: &'static str,
    kind: &'static str,
}

#[derive(Serialize)]
pub struct DenebTemplate {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    title: &'static str,
    rows: &'static str,
    roles: Vec<DenebRole>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalogue {
    version: u8,
    svg: Vec<SvgTemplate>,
    deneb: Vec<DenebTemplate>,
    periods: PeriodSettings,
    max_period_days: u8,
    max_series_points: usize,
}

pub fn catalogue() -> Catalogue {
    Catalogue {
        version: 1,
        svg: visual::REGISTRY
            .iter()
            .map(|entry| SvgTemplate {
                id: svg_id(entry.template),
                name: entry.name,
                description: entry.description,
                category: entry.category.label(),
                title: entry.default_title,
                width: visual::VisualConfig::new(entry.template).width,
                bindings: entry
                    .bindings
                    .iter()
                    .enumerate()
                    .map(|(index, spec)| Binding {
                        label: spec.label,
                        reference: spec.default_measure,
                        kind: match spec.kind {
                            BindingKind::Measure => "measure",
                            BindingKind::Series => "series",
                            BindingKind::Axis => "axis",
                        },
                        required: spec.required,
                        sample_percent: entry.template == Template::Kpi && index == 2,
                    })
                    .collect(),
                samples: visual::default_samples(entry.template),
                trend_icon: matches!(
                    entry.template,
                    Template::Kpi | Template::Delta | Template::ChangeArrow
                ),
                trend_direction: matches!(
                    entry.template,
                    Template::Kpi
                        | Template::Delta
                        | Template::ChangeArrow
                        | Template::Status
                        | Template::Metric
                ),
                signed: entry.template == Template::Metric,
            })
            .collect(),
        deneb: deneb::CHARTS
            .iter()
            .map(|entry| DenebTemplate {
                id: deneb_id(entry.kind),
                name: entry.name,
                description: entry.description,
                title: entry.default_title,
                rows: entry.sample,
                roles: entry
                    .roles
                    .iter()
                    .map(|role| DenebRole {
                        name: role.name,
                        description: role.description,
                        kind: match role.kind {
                            deneb::RoleKind::Category => "category",
                            deneb::RoleKind::Date => "date",
                            deneb::RoleKind::Measure => "measure",
                            deneb::RoleKind::Order => "order",
                        },
                    })
                    .collect(),
            })
            .collect(),
        periods: period::PeriodComparison::default().into(),
        max_period_days: period::MAX_DAYS,
        max_series_points: visual::SERIES_MAX_POINTS,
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Surface {
    Light,
    Dark,
}

impl From<Surface> for visual::Surface {
    fn from(surface: Surface) -> Self {
        match surface {
            Surface::Light => Self::Light,
            Surface::Dark => Self::Dark,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum TrendIcon {
    Arrow,
    Dot,
    None,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum TrendDirection {
    HigherIsBetter,
    LowerIsBetter,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Separator {
    Comma,
    Point,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Scaling {
    Compact,
    Full,
    Duration,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NumberSettings {
    separator: Separator,
    decimals: Option<u8>,
    scaling: Scaling,
    prefix: String,
    suffix: String,
}

impl TryFrom<NumberSettings> for visual::NumberFormat {
    type Error = StudioError;

    fn try_from(settings: NumberSettings) -> Result<Self, Self::Error> {
        bounded("prefix", &settings.prefix)?;
        bounded("suffix", &settings.suffix)?;
        let decimals = match settings.decimals {
            None => visual::Decimals::Auto,
            Some(count) if count <= visual::MAX_DECIMALS => visual::Decimals::Fixed(count),
            _ => return Err(invalid("decimals", "Choisis de 0 à 3 décimales.")),
        };
        Ok(Self {
            separator: match settings.separator {
                Separator::Comma => visual::DecimalSeparator::Comma,
                Separator::Point => visual::DecimalSeparator::Point,
            },
            scaling: match settings.scaling {
                Scaling::Compact => visual::Scaling::Compact,
                Scaling::Full => visual::Scaling::Full,
                Scaling::Duration => visual::Scaling::Duration,
            },
            decimals,
            prefix: settings.prefix,
            suffix: settings.suffix,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Drawing {
    title: Option<String>,
    accent: Option<[u8; 3]>,
    surface: Option<Surface>,
}

impl Drawing {
    fn apply(
        self,
        title: &mut String,
        accent: &mut [u8; 3],
        surface: &mut visual::Surface,
    ) -> Result<(), StudioError> {
        if let Some(value) = self.title {
            bounded("title", &value)?;
            *title = value;
        }
        if let Some(value) = self.accent {
            *accent = value;
        }
        if let Some(value) = self.surface {
            *surface = value.into();
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SvgSettings {
    template: String,
    drawing: Option<Drawing>,
    width: Option<u32>,
    trend_direction: Option<TrendDirection>,
    trend_icon: Option<TrendIcon>,
    number: Option<NumberSettings>,
    signed: Option<bool>,
}

impl TryFrom<SvgSettings> for visual::VisualConfig {
    type Error = StudioError;

    fn try_from(settings: SvgSettings) -> Result<Self, Self::Error> {
        let template = Template::ALL
            .into_iter()
            .find(|&template| svg_id(template) == settings.template)
            .ok_or_else(|| invalid("template", "Ce modèle SVG n’existe pas."))?;
        let mut config = Self::new(template);
        if let Some(drawing) = settings.drawing {
            drawing.apply(&mut config.title, &mut config.accent, &mut config.surface)?;
        }
        if let Some(width) = settings.width {
            if ![320, 400, 520].contains(&width) {
                return Err(invalid(
                    "width",
                    "Choisis une largeur de 320, 400 ou 520 px.",
                ));
            }
            config.width = width;
        }
        if let Some(direction) = settings.trend_direction {
            config.trend_direction = match direction {
                TrendDirection::HigherIsBetter => visual::TrendDirection::HigherIsBetter,
                TrendDirection::LowerIsBetter => visual::TrendDirection::LowerIsBetter,
            };
        }
        if let Some(icon) = settings.trend_icon {
            config.trend_icon = match icon {
                TrendIcon::Arrow => visual::TrendIcon::Arrow,
                TrendIcon::Dot => visual::TrendIcon::Dot,
                TrendIcon::None => visual::TrendIcon::None,
            };
        }
        if let Some(number) = settings.number {
            config.number = number.try_into()?;
        }
        config.signed = settings.signed.unwrap_or(false);
        Ok(config)
    }
}

#[derive(Serialize)]
pub struct SvgPreview {
    svg: String,
    width: u32,
    height: u32,
}

pub fn svg_preview(
    settings: SvgSettings,
    samples: Vec<Option<f64>>,
) -> Result<SvgPreview, StudioError> {
    let config = visual::VisualConfig::try_from(settings)?;
    validate_samples(config.template, &samples)?;
    Ok(SvgPreview {
        svg: visual::preview(&config, &samples),
        width: config.width,
        height: config.height(),
    })
}

fn validate_samples(template: Template, samples: &[Option<f64>]) -> Result<(), StudioError> {
    let valid_length = if template.is_series() {
        (2..=visual::SERIES_MAX_POINTS).contains(&samples.len())
    } else {
        samples.len() == template.bindings().len()
    };
    if !valid_length || samples.iter().flatten().any(|value| !value.is_finite()) {
        return Err(invalid(
            "samples",
            "Vérifie les valeurs d’exemple et leur nombre.",
        ));
    }
    Ok(())
}

#[derive(Serialize)]
pub struct SvgCase {
    label: &'static str,
    preview: SvgPreview,
}

#[derive(Serialize)]
pub struct SvgInspection {
    warnings: Vec<String>,
    cases: Vec<SvgCase>,
}

pub fn inspect_svg(
    settings: SvgSettings,
    bindings: Vec<String>,
    samples: Vec<Option<f64>>,
    cases: bool,
) -> Result<SvgInspection, StudioError> {
    let config = visual::VisualConfig::try_from(settings)?;
    validate_samples(config.template, &samples)?;
    check_binding_inputs(config.template, &bindings)?;
    let warnings = visual::bench::checks(&config, &bindings, &samples)
        .into_iter()
        .map(|check| check.message)
        .collect();
    let cases = if cases {
        visual::bench::edge_cases(&config, &samples)
            .into_iter()
            .map(|case| SvgCase {
                label: case.label,
                preview: SvgPreview {
                    svg: case.svg(),
                    width: case.config.width,
                    height: case.config.height(),
                },
            })
            .collect()
    } else {
        Vec::new()
    };
    Ok(SvgInspection { warnings, cases })
}

fn check_binding_inputs(template: Template, bindings: &[String]) -> Result<(), StudioError> {
    if bindings.len() != template.bindings().len() {
        return Err(invalid("bindings", "Vérifie le nombre de liaisons."));
    }
    for (binding, spec) in bindings.iter().zip(template.bindings()) {
        bounded(spec.label, binding)?;
    }
    Ok(())
}

fn validate_bindings(template: Template, bindings: &[String]) -> Result<(), StudioError> {
    check_binding_inputs(template, bindings)?;
    if let Some(field) = visual::invalid_binding(template, bindings) {
        return Err(invalid(
            field,
            "Saisis une référence DAX valide pour ce rôle.",
        ));
    }
    Ok(())
}

pub fn svg_validate(settings: SvgSettings, bindings: Vec<String>) -> Result<(), StudioError> {
    let config = visual::VisualConfig::try_from(settings)?;
    validate_bindings(config.template, &bindings)
}

/// The author's mark, kept in every measure a user pastes into Power BI.
pub const SIGNATURE: &str =
    "// Made with NAJM Studio by Hicham Abbouz · github.com/7ehsaCodes/najm-studio";

/// Puts the signature on the line after `Name =`, where a DAX comment is valid.
pub fn signed(measure: String) -> String {
    match measure.split_once('\n') {
        Some((head, rest)) => format!("{head}\n{SIGNATURE}\n{rest}"),
        None => format!("{SIGNATURE}\n{measure}"),
    }
}

pub fn export_dax(settings: SvgSettings, bindings: Vec<String>) -> Result<String, StudioError> {
    let config = visual::VisualConfig::try_from(settings)?;
    validate_bindings(config.template, &bindings)?;
    visual::export_dax(&config, &bindings)
        .map(signed)
        .map_err(|field| invalid(field, "Saisis une référence DAX valide pour ce rôle."))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DenebSettings {
    template: String,
    drawing: Option<Drawing>,
}

impl TryFrom<DenebSettings> for deneb::Chart {
    type Error = StudioError;

    fn try_from(settings: DenebSettings) -> Result<Self, Self::Error> {
        let kind = deneb::CHARTS
            .iter()
            .map(|entry| entry.kind)
            .find(|&kind| deneb_id(kind) == settings.template)
            .ok_or_else(|| invalid("template", "Ce modèle Deneb n’existe pas."))?;
        let mut chart = Self::new(kind);
        if let Some(drawing) = settings.drawing {
            drawing.apply(&mut chart.title, &mut chart.accent, &mut chart.surface)?;
        }
        Ok(chart)
    }
}

pub fn deneb_preview(settings: DenebSettings, rows: String) -> Result<String, StudioError> {
    let chart = deneb::Chart::try_from(settings)?;
    if rows.len() > MAX_ROWS_BYTES || rows.lines().count() > MAX_ROWS {
        return Err(invalid(
            "rows",
            "Limite de l’aperçu : 500 lignes et 64 Kio.",
        ));
    }
    let rows = deneb::parse_rows(chart.kind, &rows).map_err(|line| StudioError::Row {
        line,
        message: format!("Vérifie les exemples à la ligne {line}."),
    })?;
    Ok(chart.preview_svg(&rows))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DenebMetadata {
    uuid: String,
    generated: String,
}

pub fn export_deneb(
    settings: DenebSettings,
    metadata: DenebMetadata,
) -> Result<String, StudioError> {
    let chart = deneb::Chart::try_from(settings)?;
    deneb_json(&chart, metadata)
}

pub fn deneb_json(chart: &deneb::Chart, metadata: DenebMetadata) -> Result<String, StudioError> {
    let uuid = metadata.uuid.as_bytes();
    if uuid.len() != 36
        || !uuid.iter().enumerate().all(|(index, byte)| {
            if [8, 13, 18, 23].contains(&index) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
    {
        return Err(invalid(
            "uuid",
            "L’identifiant du modèle Deneb est invalide.",
        ));
    }
    let timestamp = metadata.generated.as_bytes();
    let format = b"0000-00-00T00:00:00.000Z";
    if timestamp.len() != format.len()
        || !timestamp.iter().zip(format).all(|(byte, token)| {
            if *token == b'0' {
                byte.is_ascii_digit()
            } else {
                byte == token
            }
        })
    {
        return Err(invalid(
            "generated",
            "La date d’export du modèle Deneb est invalide.",
        ));
    }
    Ok(chart.template_json(&deneb::TemplateInfo {
        uuid: metadata.uuid,
        generated: metadata.generated,
    }))
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PeriodSettings {
    date_column: String,
    working_day_column: String,
    measure: String,
    days: u8,
    name: String,
}

impl From<period::PeriodComparison> for PeriodSettings {
    fn from(settings: period::PeriodComparison) -> Self {
        Self {
            date_column: settings.date_column,
            working_day_column: settings.working_day_column,
            measure: settings.measure,
            days: settings.days,
            name: settings.name,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExampleMonth {
    year: i32,
    month: u32,
}

#[derive(Serialize)]
pub struct ExampleDay {
    year: i32,
    month: u32,
    day: u32,
}

impl From<period::Day> for ExampleDay {
    fn from(day: period::Day) -> Self {
        Self {
            year: day.year,
            month: day.month,
            day: day.day,
        }
    }
}

#[derive(Serialize)]
pub struct PeriodExamples {
    current: Vec<ExampleDay>,
    reference: Vec<ExampleDay>,
}

#[derive(Serialize)]
pub struct PeriodExport {
    names: [String; 3],
    measures: [String; 3],
}

pub fn periods_preview(example: ExampleMonth, days: u8) -> Result<PeriodExamples, StudioError> {
    if !(1..=12).contains(&example.month) || !(1900..=2100).contains(&example.year) {
        return Err(invalid("month", "Choisis un mois entre 1900 et 2100."));
    }
    if !(1..=period::MAX_DAYS).contains(&days) {
        return Err(invalid("Jours ouvrés", "Choisis de 1 à 23 jours ouvrés."));
    }
    let dates = period::example_days(example.year, example.month, days);
    Ok(PeriodExamples {
        current: dates.current.into_iter().map(ExampleDay::from).collect(),
        reference: dates.reference.into_iter().map(ExampleDay::from).collect(),
    })
}

pub fn export_periods(settings: PeriodSettings) -> Result<PeriodExport, StudioError> {
    for (field, value) in [
        ("Colonne de dates", &settings.date_column),
        ("Jour ouvré", &settings.working_day_column),
        ("Mesure", &settings.measure),
        ("Nom", &settings.name),
    ] {
        bounded(field, value)?;
    }
    let comparison = period::PeriodComparison {
        date_column: settings.date_column,
        working_day_column: settings.working_day_column,
        measure: settings.measure,
        days: settings.days,
        name: settings.name,
    };
    let measures = comparison
        .measures()
        .map_err(|field| invalid(field, "Vérifie la valeur de ce champ."))?;
    Ok(PeriodExport {
        names: comparison.names(),
        measures: [
            signed(measures.current),
            signed(measures.reference),
            signed(measures.change),
        ],
    })
}
