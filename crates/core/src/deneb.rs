//! Deneb Studio: interactive Power BI charts exported as Deneb templates.
//!
//! Deneb is a Power BI visual. The user drops existing columns and DAX
//! measures into it, and a template describes how to draw them. Every chart
//! here is declared once in `CHARTS`; one `Chart` writes both the Vega-Lite
//! template the user imports into Deneb and the SVG preview drawn from local
//! sample rows, with the same colors and mark sizes. Sample rows never leave
//! the desktop.
//!
//! Templates use Deneb's version 1 metadata (`metaVersion` 1, a `dataset`
//! array, `__0__` placeholders). Deneb 1.x imports it directly and Deneb 2.x
//! migrates it on import.

use std::fmt::Write as _;

use crate::visual::{Colors, NumberFormat, Surface, colors, format_number, xml_text};

/// What a template role expects from the semantic model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleKind {
    /// A text column that names categories.
    Category,
    /// A date column.
    Date,
    /// A numeric measure.
    Measure,
    /// A numeric column that sets the order of the rows, such as 1, 2, 3.
    Order,
}

pub struct Role {
    pub name: &'static str,
    pub description: &'static str,
    pub kind: RoleKind,
}

const fn role(name: &'static str, description: &'static str, kind: RoleKind) -> Role {
    Role {
        name,
        description,
        kind,
    }
}

/// The charts of the Deneb gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartKind {
    Dumbbell,
    TargetBars,
    Ranking,
    Trend,
    YearOverYear,
    Waterfall,
    Stacked,
    Donut,
    Heatmap,
    Scatter,
}

/// One gallery entry: everything a chart needs, declared once.
pub struct ChartDef {
    pub kind: ChartKind,
    pub name: &'static str,
    pub description: &'static str,
    pub roles: &'static [Role],
    pub default_title: &'static str,
    /// Sample rows as `value ; value ; …` lines, one value per role.
    pub sample: &'static str,
}

pub static CHARTS: [ChartDef; 10] = [
    ChartDef {
        kind: ChartKind::Dumbbell,
        name: "Haltère budget / réel",
        description: "L’écart entre budget et réel pour chaque catégorie",
        roles: &[
            role(
                "Catégorie",
                "Colonne qui nomme chaque ligne, par exemple le service",
                RoleKind::Category,
            ),
            role("Budget", "Mesure de référence", RoleKind::Measure),
            role("Réel", "Mesure réalisée", RoleKind::Measure),
        ],
        default_title: "Budget et réel par service",
        sample: "Commercial ; 120 ; 135\nMarketing ; 80 ; 72\nSupport ; 64 ; 66\nProduit ; 150 ; 128\nLogistique ; 45 ; 51",
    },
    ChartDef {
        kind: ChartKind::TargetBars,
        name: "Barres réel vs objectif",
        description: "Une barre par catégorie et un repère d’objectif",
        roles: &[
            role(
                "Catégorie",
                "Colonne qui nomme chaque barre",
                RoleKind::Category,
            ),
            role("Réel", "Mesure réalisée", RoleKind::Measure),
            role("Objectif", "Mesure cible", RoleKind::Measure),
        ],
        default_title: "Ventes et objectif par région",
        sample: "Nord ; 420 ; 400\nSud ; 310 ; 360\nEst ; 280 ; 300\nOuest ; 390 ; 350",
    },
    ChartDef {
        kind: ChartKind::Ranking,
        name: "Classement",
        description: "Les catégories triées de la plus grande à la plus petite",
        roles: &[
            role(
                "Catégorie",
                "Colonne qui nomme chaque barre",
                RoleKind::Category,
            ),
            role(
                "Valeur",
                "Mesure qui ordonne le classement",
                RoleKind::Measure,
            ),
        ],
        default_title: "Chiffre d’affaires par produit",
        sample: "Alpha ; 182\nBêta ; 96\nGamma ; 241\nDelta ; 134\nEpsilon ; 58",
    },
    ChartDef {
        kind: ChartKind::Trend,
        name: "Courbe dans le temps",
        description: "L’évolution d’une mesure sur un axe de dates",
        roles: &[
            role(
                "Date",
                "Colonne de dates, par exemple le mois",
                RoleKind::Date,
            ),
            role("Valeur", "Mesure suivie", RoleKind::Measure),
        ],
        default_title: "Ventes mensuelles",
        sample: "2026-01-01 ; 38\n2026-02-01 ; 55\n2026-03-01 ; 47\n2026-04-01 ; 72\n2026-05-01 ; 66\n2026-06-01 ; 84",
    },
    ChartDef {
        kind: ChartKind::YearOverYear,
        name: "Comparaison N / N-1",
        description: "Deux mesures sur le même axe de dates",
        roles: &[
            role(
                "Date",
                "Colonne de dates, par exemple le mois",
                RoleKind::Date,
            ),
            role(
                "Période N",
                "Mesure de la période en cours",
                RoleKind::Measure,
            ),
            role(
                "Période N-1",
                "Mesure de la période de comparaison",
                RoleKind::Measure,
            ),
        ],
        default_title: "Ventes, cette année et l’an dernier",
        sample: "2026-01-01 ; 42 ; 38\n2026-02-01 ; 51 ; 44\n2026-03-01 ; 48 ; 50\n2026-04-01 ; 63 ; 52\n2026-05-01 ; 70 ; 58\n2026-06-01 ; 78 ; 61",
    },
    ChartDef {
        kind: ChartKind::Waterfall,
        name: "Cascade d’écarts",
        description: "Comment des variations successives mènent au total",
        roles: &[
            role(
                "Étape",
                "Colonne qui nomme chaque variation",
                RoleKind::Category,
            ),
            role(
                "Variation",
                "Mesure signée de chaque étape",
                RoleKind::Measure,
            ),
            role(
                "Ordre",
                "Colonne numérique qui donne l’ordre des étapes : 1, 2, 3…",
                RoleKind::Order,
            ),
        ],
        default_title: "Du budget au réel",
        sample: "Budget ; 500 ; 1\nVolumes ; 60 ; 2\nPrix ; -25 ; 3\nMix ; 15 ; 4\nCoûts ; -40 ; 5",
    },
    ChartDef {
        kind: ChartKind::Stacked,
        name: "Barres empilées 100 %",
        description: "La part de chaque série dans chaque catégorie",
        roles: &[
            role(
                "Catégorie",
                "Colonne qui nomme chaque barre",
                RoleKind::Category,
            ),
            role(
                "Série",
                "Colonne qui découpe chaque barre",
                RoleKind::Category,
            ),
            role("Valeur", "Mesure répartie", RoleKind::Measure),
        ],
        default_title: "Répartition des ventes par canal",
        sample: "Nord ; Magasin ; 50\nNord ; Web ; 30\nNord ; Partenaires ; 20\nSud ; Magasin ; 35\nSud ; Web ; 45\nSud ; Partenaires ; 20\nEst ; Magasin ; 60\nEst ; Web ; 25\nEst ; Partenaires ; 15",
    },
    ChartDef {
        kind: ChartKind::Donut,
        name: "Anneau de répartition",
        description: "La part de chaque catégorie dans le total",
        roles: &[
            role(
                "Catégorie",
                "Colonne qui nomme chaque part",
                RoleKind::Category,
            ),
            role("Valeur", "Mesure répartie", RoleKind::Measure),
        ],
        default_title: "Ventes par canal",
        sample: "Magasin ; 48\nWeb ; 31\nPartenaires ; 14\nAutres ; 7",
    },
    ChartDef {
        kind: ChartKind::Heatmap,
        name: "Carte de chaleur",
        description: "Une mesure croisée entre deux colonnes",
        roles: &[
            role(
                "Ligne",
                "Colonne des lignes, par exemple la région",
                RoleKind::Category,
            ),
            role(
                "Colonne",
                "Colonne des colonnes, par exemple le trimestre",
                RoleKind::Category,
            ),
            role("Valeur", "Mesure de chaque case", RoleKind::Measure),
        ],
        default_title: "Ventes par région et trimestre",
        sample: "Nord ; T1 ; 42\nNord ; T2 ; 55\nNord ; T3 ; 61\nNord ; T4 ; 70\nSud ; T1 ; 30\nSud ; T2 ; 36\nSud ; T3 ; 49\nSud ; T4 ; 52\nEst ; T1 ; 22\nEst ; T2 ; 28\nEst ; T3 ; 25\nEst ; T4 ; 39\nOuest ; T1 ; 35\nOuest ; T2 ; 47\nOuest ; T3 ; 58\nOuest ; T4 ; 66",
    },
    ChartDef {
        kind: ChartKind::Scatter,
        name: "Nuage de points",
        description: "Deux mesures croisées pour chaque élément",
        roles: &[
            role(
                "Élément",
                "Colonne qui nomme chaque point",
                RoleKind::Category,
            ),
            role("Mesure X", "Mesure en abscisse", RoleKind::Measure),
            role("Mesure Y", "Mesure en ordonnée", RoleKind::Measure),
        ],
        default_title: "Marge et volume par produit",
        sample: "Alpha ; 120 ; 18\nBêta ; 80 ; 24\nGamma ; 150 ; 12\nDelta ; 60 ; 30\nEpsilon ; 100 ; 21",
    },
];

impl ChartKind {
    pub fn def(self) -> &'static ChartDef {
        CHARTS
            .iter()
            .find(|entry| entry.kind == self)
            .expect("every chart kind is registered")
    }
}

/// A sample cell: text for category and date roles, a number otherwise.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Number(Option<f64>),
}

impl Cell {
    fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Number(_) => "",
        }
    }

    fn number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => *value,
            Self::Text(_) => None,
        }
    }
}

pub type Row = Vec<Cell>;

/// Reads `value ; value ; …` lines for a chart's roles. Decimal commas are
/// accepted and an empty number means blank. Returns the first wrong line
/// number on error.
pub fn parse_rows(kind: ChartKind, text: &str) -> Result<Vec<Row>, usize> {
    let roles = kind.def().roles;
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(';').map(str::trim).collect();
        if parts.len() != roles.len() {
            return Err(index + 1);
        }
        let mut row = Vec::with_capacity(roles.len());
        for (part, role) in parts.iter().zip(roles) {
            row.push(match role.kind {
                RoleKind::Category | RoleKind::Date if part.is_empty() => return Err(index + 1),
                RoleKind::Category | RoleKind::Date => Cell::Text((*part).to_owned()),
                RoleKind::Measure | RoleKind::Order if part.is_empty() => Cell::Number(None),
                RoleKind::Measure | RoleKind::Order => {
                    match part.replace(',', ".").parse::<f64>() {
                        Ok(value) if value.is_finite() => Cell::Number(Some(value)),
                        _ => return Err(index + 1),
                    }
                }
            });
        }
        rows.push(row);
    }
    if rows.is_empty() { Err(1) } else { Ok(rows) }
}

/// A JSON string literal.
fn json(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            character if character.is_control() => {
                write!(quoted, "\\u{:04x}", u32::from(character)).unwrap();
            }
            character => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

/// Identity of an exported template.
pub struct TemplateInfo {
    pub uuid: String,
    /// ISO 8601 UTC timestamp.
    pub generated: String,
}

/// Colors and sizes shared by templates and previews.
struct Marks {
    accent: String,
    /// Second series and reference marks.
    second: &'static str,
    /// Third series and target marks.
    third: &'static str,
    unfavorable: &'static str,
    line: &'static str,
    label: &'static str,
    ink: &'static str,
    grid: &'static str,
    card: &'static str,
    /// Where the preview title ends, so the legend can avoid it.
    title_end: f64,
}

const POINT_SIZE: f64 = 110.0;
const ACCENT_POINT_SIZE: f64 = 150.0;
const LINE_WIDTH: f64 = 3.0;
/// Internal x key of the waterfall's computed total, shown as "Total". It
/// cannot collide with a source step, and Deneb leaves it alone because its
/// placeholders are `__<digits>__`.
const WATERFALL_TOTAL: &str = "__pbis_total__";
const PREVIEW_WIDTH: f64 = 520.0;
const PREVIEW_HEIGHT: f64 = 300.0;
/// Height over width of every preview.
pub const PREVIEW_ASPECT: f32 = (PREVIEW_HEIGHT / PREVIEW_WIDTH) as f32;

/// A configured Deneb chart.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    pub kind: ChartKind,
    pub title: String,
    pub accent: [u8; 3],
    pub surface: Surface,
}

impl Chart {
    pub fn new(kind: ChartKind) -> Self {
        Self {
            kind,
            title: kind.def().default_title.to_owned(),
            accent: crate::visual::GOLD,
            surface: Surface::Light,
        }
    }

    fn marks(&self, c: &Colors) -> Marks {
        let [r, g, b] = self.accent;
        Marks {
            accent: format!("#{r:02X}{g:02X}{b:02X}"),
            second: c.reference,
            third: c.marker,
            unfavorable: c.unfavorable,
            line: c.track,
            label: c.label,
            ink: c.ink,
            grid: c.edge,
            card: c.card,
            // Segoe UI semibold at 18 px averages about 9.5 px per character.
            title_end: 28.0 + self.title.chars().count() as f64 * 9.5,
        }
    }

    /// The Deneb template, ready to import.
    pub fn template_json(&self, info: &TemplateInfo) -> String {
        let colors = &colors(self.surface);
        let def = self.kind.def();
        let m = self.marks(colors);
        let dataset = def
            .roles
            .iter()
            .enumerate()
            .map(|(index, role)| {
                let (kind, field_type) = match role.kind {
                    RoleKind::Category => ("column", "text"),
                    RoleKind::Date => ("column", "dateTime"),
                    RoleKind::Measure => ("measure", "numeric"),
                    RoleKind::Order => ("column", "numeric"),
                };
                format!(
                    "      {{ \"key\": \"__{index}__\", \"name\": {}, \"description\": {}, \"type\": \"{field_type}\", \"kind\": \"{kind}\" }}",
                    json(role.name),
                    json(role.description)
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let tooltip = def
            .roles
            .iter()
            .enumerate()
            .map(|(index, role)| match role.kind {
                RoleKind::Category => format!(
                    "{{ \"field\": \"__{index}__\", \"type\": \"nominal\", \"title\": {} }}",
                    json(role.name)
                ),
                RoleKind::Date => format!(
                    "{{ \"field\": \"__{index}__\", \"type\": \"temporal\", \"title\": {}, \"format\": \"%b %Y\" }}",
                    json(role.name)
                ),
                RoleKind::Measure | RoleKind::Order => format!(
                    "{{ \"field\": \"__{index}__\", \"type\": \"quantitative\", \"title\": {}, \"format\": \",.2~f\" }}",
                    json(role.name)
                ),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let tooltip = format!("[{tooltip}]");
        let body = self.spec_body(&m, &tooltip);
        format!(
            r#"{{
  "$schema": "https://vega.github.io/schema/vega-lite/v5.json",
  "usermeta": {{
    "deneb": {{ "build": "1.6.0.0", "metaVersion": 1, "provider": "vegaLite", "providerVersion": "5.16.3" }},
    "information": {{
      "name": {name},
      "description": {description},
      "author": "Hicham Abbouz · NAJM Studio (github.com/7ehsaCodes/najm-studio)",
      "uuid": {uuid},
      "generated": {generated}
    }},
    "interactivity": {{ "tooltip": true, "contextMenu": true, "selection": true, "selectionMode": "simple", "highlight": false, "dataPointLimit": 250 }},
    "dataset": [
{dataset}
    ]
  }},
  "data": {{ "name": "dataset" }},
  "title": {{ "text": {name}, "anchor": "start", "color": "{label}", "fontSize": 14, "fontWeight": 600 }},
  "config": {{
    "font": "Segoe UI",
    "background": "transparent",
    "view": {{ "stroke": null }},
    "axis": {{ "domain": false, "ticks": false, "labelColor": "{label}", "labelFontSize": 12, "title": null, "gridColor": "{grid}" }},
    "legend": {{ "orient": "top", "labelColor": "{label}", "title": null }}
  }},
{body}
}}
"#,
            name = json(&self.title),
            description = json(&format!("{}. Créé avec Power BI Studio.", def.description)),
            uuid = json(&info.uuid),
            generated = json(&info.generated),
            label = m.label,
            grid = m.grid,
        )
    }

    /// The chart-specific part of the Vega-Lite spec.
    fn spec_body(&self, m: &Marks, tooltip: &str) -> String {
        let Marks {
            accent,
            second,
            third,
            unfavorable,
            line,
            label,
            card,
            ..
        } = m;
        match self.kind {
            ChartKind::Dumbbell => format!(
                r#"  "encoding": {{ "y": {{ "field": "__0__", "type": "nominal", "sort": null, "axis": {{ "grid": false, "labelPadding": 8 }} }} }},
  "layer": [
    {{ "mark": {{ "type": "rule", "color": "{line}", "strokeWidth": {LINE_WIDTH} }},
      "encoding": {{ "x": {{ "field": "__1__", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }}, "x2": {{ "field": "__2__" }} }} }},
    {{ "mark": {{ "type": "point", "filled": true, "size": {POINT_SIZE}, "color": "{second}", "opacity": 1 }},
      "encoding": {{ "x": {{ "field": "__1__", "type": "quantitative" }}, "tooltip": {tooltip} }} }},
    {{ "mark": {{ "type": "point", "filled": true, "size": {ACCENT_POINT_SIZE}, "color": "{accent}", "opacity": 1 }},
      "encoding": {{ "x": {{ "field": "__2__", "type": "quantitative" }}, "tooltip": {tooltip} }} }}
  ]"#
            ),
            ChartKind::TargetBars => format!(
                r#"  "encoding": {{ "y": {{ "field": "__0__", "type": "nominal", "sort": null, "axis": {{ "grid": false, "labelPadding": 8 }} }}, "tooltip": {tooltip} }},
  "layer": [
    {{ "mark": {{ "type": "bar", "color": "{accent}", "cornerRadiusEnd": 3, "height": {{ "band": 0.6 }} }},
      "encoding": {{ "x": {{ "field": "__1__", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }} }} }},
    {{ "mark": {{ "type": "tick", "color": "{third}", "thickness": 3, "size": 22 }},
      "encoding": {{ "x": {{ "field": "__2__", "type": "quantitative" }} }} }}
  ]"#
            ),
            ChartKind::Trend => format!(
                r#"  "encoding": {{
    "x": {{ "field": "__0__", "type": "temporal", "axis": {{ "format": "%b %Y", "grid": false }} }},
    "y": {{ "field": "__1__", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }},
    "tooltip": {tooltip}
  }},
  "layer": [
    {{ "mark": {{ "type": "line", "color": "{accent}", "strokeWidth": {LINE_WIDTH}, "interpolate": "monotone" }} }},
    {{ "mark": {{ "type": "point", "filled": true, "size": 60, "color": "{accent}", "opacity": 1 }} }}
  ]"#
            ),
            // The steps in the order of the Ordre column, then a total bar
            // computed from the same rows. Both layers share the Etape key
            // and the Rang sort; the total uses an internal key, shown as
            // "Total", so a source step named Total stays its own bar.
            ChartKind::Waterfall => format!(
                r#"  "encoding": {{
    "x": {{ "field": "Etape", "type": "nominal", "title": null,
      "sort": {{ "field": "Rang", "op": "min", "order": "ascending" }},
      "axis": {{ "labelAngle": 0, "labelExpr": "datum.value === '{WATERFALL_TOTAL}' ? 'Total' : datum.value" }} }}
  }},
  "layer": [
    {{
      "transform": [
        {{ "window": [{{ "op": "sum", "field": "__1__", "as": "Fin" }}], "sort": [{{ "field": "__2__", "order": "ascending" }}], "frame": [null, 0] }},
        {{ "calculate": "datum['Fin'] - datum['__1__']", "as": "Debut" }},
        {{ "calculate": "datum['__0__']", "as": "Etape" }},
        {{ "calculate": "datum['__2__']", "as": "Rang" }}
      ],
      "mark": {{ "type": "bar", "cornerRadius": 2, "width": {{ "band": 0.6 }} }},
      "encoding": {{
        "y": {{ "field": "Debut", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }},
        "y2": {{ "field": "Fin" }},
        "color": {{ "condition": {{ "test": "datum['__1__'] < 0", "value": "{unfavorable}" }}, "value": "{accent}" }},
        "tooltip": {tooltip}
      }}
    }},
    {{
      "transform": [
        {{ "aggregate": [{{ "op": "sum", "field": "__1__", "as": "Fin" }}] }},
        {{ "calculate": "'{WATERFALL_TOTAL}'", "as": "Etape" }},
        {{ "calculate": "1e15", "as": "Rang" }},
        {{ "calculate": "0", "as": "Debut" }}
      ],
      "mark": {{ "type": "bar", "cornerRadius": 2, "width": {{ "band": 0.6 }}, "color": "{second}" }},
      "encoding": {{
        "y": {{ "field": "Debut", "type": "quantitative" }},
        "y2": {{ "field": "Fin" }},
        "tooltip": [{{ "field": "Fin", "type": "quantitative", "title": "Total", "format": ",.2~f" }}]
      }}
    }}
  ]"#
            ),
            ChartKind::Ranking => format!(
                r#"  "encoding": {{
    "y": {{ "field": "__0__", "type": "nominal", "sort": "-x", "axis": {{ "grid": false, "labelPadding": 8 }} }},
    "x": {{ "field": "__1__", "type": "quantitative", "axis": null, "scale": {{ "nice": false }} }},
    "tooltip": {tooltip}
  }},
  "layer": [
    {{ "mark": {{ "type": "bar", "color": "{accent}", "cornerRadiusEnd": 3, "height": {{ "band": 0.6 }} }} }},
    {{ "mark": {{ "type": "text", "align": "left", "dx": 6, "color": "{label}", "fontSize": 12 }},
      "encoding": {{ "text": {{ "field": "__1__", "type": "quantitative", "format": "~s" }} }} }}
  ]"#
            ),
            ChartKind::YearOverYear => format!(
                r#"  "transform": [{{ "fold": ["__1__", "__2__"], "as": ["Série", "Valeur"] }}],
  "encoding": {{
    "x": {{ "field": "__0__", "type": "temporal", "axis": {{ "format": "%b", "grid": false }} }},
    "y": {{ "field": "Valeur", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }},
    "color": {{ "field": "Série", "type": "nominal", "sort": null, "scale": {{ "range": ["{accent}", "{second}"] }} }},
    "tooltip": {tooltip}
  }},
  "layer": [
    {{ "mark": {{ "type": "line", "strokeWidth": {LINE_WIDTH}, "interpolate": "monotone" }},
      "encoding": {{ "strokeDash": {{ "field": "Série", "type": "nominal", "sort": null, "scale": {{ "range": [[1, 0], [6, 4]] }}, "legend": null }} }} }},
    {{ "mark": {{ "type": "point", "filled": true, "size": 50, "opacity": 1 }} }}
  ]"#
            ),
            ChartKind::Donut => format!(
                r#"  "mark": {{ "type": "arc", "innerRadius": {{ "expr": "min(width, height) * 0.28" }}, "padAngle": 0.01, "stroke": "{card}", "strokeWidth": 2 }},
  "encoding": {{
    "theta": {{ "field": "__1__", "type": "quantitative", "stack": true }},
    "color": {{ "field": "__0__", "type": "nominal", "sort": null, "scale": {{ "range": ["{accent}", "{third}", "{second}", "{line}"] }}, "legend": {{ "orient": "right" }} }},
    "order": {{ "field": "__1__", "type": "quantitative", "sort": "descending" }},
    "tooltip": {tooltip}
  }}"#
            ),
            // Each label takes the ink that contrasts best with its cell:
            // the cell's position between the lowest and highest value
            // picks the ink of the nearer end of the color range.
            ChartKind::Heatmap => {
                let (low_ink, high_ink) = (readable_ink(line), readable_ink(accent));
                format!(
                    r#"  "transform": [
    {{ "joinaggregate": [{{ "op": "min", "field": "__2__", "as": "Min" }}, {{ "op": "max", "field": "__2__", "as": "Max" }}] }},
    {{ "calculate": "datum['Max'] > datum['Min'] ? (datum['__2__'] - datum['Min']) / (datum['Max'] - datum['Min']) : 1", "as": "Part" }}
  ],
  "encoding": {{
    "y": {{ "field": "__0__", "type": "nominal", "sort": null, "axis": {{ "labelPadding": 8 }} }},
    "x": {{ "field": "__1__", "type": "nominal", "sort": null, "axis": {{ "orient": "top", "labelAngle": 0 }} }},
    "tooltip": {tooltip}
  }},
  "layer": [
    {{ "mark": {{ "type": "rect", "cornerRadius": 4, "stroke": "{card}", "strokeWidth": 3 }},
      "encoding": {{ "color": {{ "field": "__2__", "type": "quantitative", "scale": {{ "range": ["{line}", "{accent}"] }}, "legend": null }} }} }},
    {{ "mark": {{ "type": "text", "fontSize": 12 }},
      "encoding": {{
        "text": {{ "field": "__2__", "type": "quantitative", "format": "~s" }},
        "color": {{ "condition": {{ "test": "datum['Part'] >= 0.5", "value": "{high_ink}" }}, "value": "{low_ink}" }}
      }} }}
  ]"#
                )
            }
            ChartKind::Stacked => format!(
                r#"  "mark": {{ "type": "bar", "height": {{ "band": 0.6 }} }},
  "encoding": {{
    "y": {{ "field": "__0__", "type": "nominal", "sort": null, "axis": {{ "grid": false, "labelPadding": 8 }} }},
    "x": {{ "field": "__2__", "type": "quantitative", "aggregate": "sum", "stack": "normalize", "axis": {{ "format": "%", "grid": true }} }},
    "color": {{ "field": "__1__", "type": "nominal", "scale": {{ "range": ["{accent}", "{third}", "{second}", "{line}"] }} }},
    "order": {{ "field": "__1__" }},
    "tooltip": {tooltip}
  }}"#
            ),
            ChartKind::Scatter => format!(
                r#"  "mark": {{ "type": "point", "filled": true, "size": {ACCENT_POINT_SIZE}, "color": "{accent}", "opacity": 0.9 }},
  "encoding": {{
    "x": {{ "field": "__1__", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }},
    "y": {{ "field": "__2__", "type": "quantitative", "axis": {{ "grid": true, "format": "~s" }} }},
    "tooltip": {tooltip}
  }}"#
            ),
        }
    }

    /// The preview SVG for sample rows, drawn with the template's marks.
    pub fn preview_svg(&self, rows: &[Row]) -> String {
        let colors = colors(self.surface);
        let m = self.marks(&colors);
        // Every chart shares one size, so gallery tiles line up.
        let height = PREVIEW_HEIGHT;
        let mut svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='{PREVIEW_WIDTH}' height='{height}' viewBox='0 0 {PREVIEW_WIDTH} {height}'><g font-family='Segoe UI,Arial,sans-serif'><rect x='0.5' y='0.5' width='{}' height='{}' rx='14' fill='{}' stroke='{}'/>",
            PREVIEW_WIDTH - 1.0,
            height - 1.0,
            m.card,
            m.grid
        );
        write!(
            svg,
            "<text x='28' y='40' fill='{}' font-size='18' font-weight='600'>{}</text>",
            m.label,
            xml_text(&self.title)
        )
        .unwrap();
        let plot = Plot {
            left: 140.0,
            right: 492.0,
            top: 68.0,
            bottom: PREVIEW_HEIGHT - 36.0,
            rows: category_count(rows, self.kind),
        };
        match self.kind {
            ChartKind::Dumbbell => dumbbell(&mut svg, &m, &plot, rows),
            ChartKind::TargetBars => target_bars(&mut svg, &m, &plot, rows),
            ChartKind::Trend => trend(&mut svg, &m, &plot.full_width(), rows),
            ChartKind::Waterfall => waterfall(&mut svg, &m, &plot.full_width(), rows),
            ChartKind::Stacked => stacked(&mut svg, &m, &plot, rows),
            ChartKind::Scatter => scatter(&mut svg, &m, &plot.full_width(), rows),
            ChartKind::Ranking => ranking(&mut svg, &m, &plot, rows),
            ChartKind::YearOverYear => year_over_year(&mut svg, &m, &plot.full_width(), rows),
            ChartKind::Donut => donut(&mut svg, &m, rows),
            ChartKind::Heatmap => heatmap(&mut svg, &m, rows),
        }
        svg.push_str("</g></svg>");
        svg
    }
}

fn category_count(rows: &[Row], kind: ChartKind) -> usize {
    if matches!(kind, ChartKind::Stacked | ChartKind::Heatmap) {
        distinct(rows, 0).len()
    } else {
        rows.len()
    }
}

/// The distinct texts of a column, in order of first appearance.
fn distinct(rows: &[Row], column: usize) -> Vec<&str> {
    let mut seen: Vec<&str> = Vec::new();
    for row in rows {
        if !seen.contains(&row[column].text()) {
            seen.push(row[column].text());
        }
    }
    seen
}

struct Plot {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    /// Number of category rows, for row charts.
    rows: usize,
}

impl Plot {
    /// Vertical center of a category row.
    fn row(&self, index: usize) -> f64 {
        let step = (self.bottom - self.top) / self.rows.max(1) as f64;
        self.top + step * (index as f64 + 0.5)
    }

    /// Thickness of a bar in a category row.
    fn bar(&self) -> f64 {
        ((self.bottom - self.top) / self.rows.max(1) as f64 * 0.6).min(22.0)
    }

    fn full_width(&self) -> Self {
        Self {
            left: 64.0,
            ..*self
        }
    }
}

/// Linear scale from `low..high` to `start..end`, flat ranges centered.
fn scale(low: f64, high: f64, start: f64, end: f64) -> impl Fn(f64) -> f64 {
    move |value| {
        if high > low {
            start + (end - start) * (value - low) / (high - low)
        } else {
            (start + end) / 2.0
        }
    }
}

fn range(values: impl IntoIterator<Item = f64>, with_zero: bool) -> (f64, f64) {
    let (mut low, mut high) = if with_zero {
        (0.0, 0.0)
    } else {
        (f64::INFINITY, f64::NEG_INFINITY)
    };
    for value in values {
        low = low.min(value);
        high = high.max(value);
    }
    if low.is_infinite() {
        (0.0, 0.0)
    } else {
        (low, high)
    }
}

fn label(value: f64) -> String {
    format_number(Some(value), &NumberFormat::default())
}

/// Vertical grid lines with value labels under the plot.
fn x_grid(svg: &mut String, m: &Marks, plot: &Plot, low: f64, high: f64) {
    x_grid_with(svg, m, plot, low, high, label);
}

/// Vertical grid lines with custom tick labels.
fn x_grid_with(
    svg: &mut String,
    m: &Marks,
    plot: &Plot,
    low: f64,
    high: f64,
    text: impl Fn(f64) -> String,
) {
    let x = scale(low, high, plot.left, plot.right);
    for tick in [low, (low + high) / 2.0, high] {
        let position = x(tick);
        write!(
            svg,
            "<line x1='{position:.1}' x2='{position:.1}' y1='{:.1}' y2='{:.1}' stroke='{}'/><text x='{position:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='middle'>{}</text>",
            plot.top - 8.0,
            plot.bottom,
            m.grid,
            plot.bottom + 16.0,
            m.label,
            text(tick)
        )
        .unwrap();
    }
}

/// Horizontal grid lines with value labels left of the plot.
fn y_grid(svg: &mut String, m: &Marks, plot: &Plot, low: f64, high: f64) {
    let y = scale(low, high, plot.bottom, plot.top);
    for tick in [low, (low + high) / 2.0, high] {
        let position = y(tick);
        write!(
            svg,
            "<line x1='{:.1}' x2='{:.1}' y1='{position:.1}' y2='{position:.1}' stroke='{}'/><text x='{:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='end'>{}</text>",
            plot.left,
            plot.right,
            m.grid,
            plot.left - 8.0,
            position + 4.0,
            m.label,
            label(tick)
        )
        .unwrap();
    }
}

fn row_label(svg: &mut String, m: &Marks, y: f64, text: &str) {
    write!(
        svg,
        "<text x='28' y='{:.1}' fill='{}' font-size='14'>{}</text>",
        y + 4.5,
        m.ink,
        xml_text(text)
    )
    .unwrap();
}

/// Draws the legend; returns true when it took its own line under the title.
fn legend(svg: &mut String, m: &Marks, entries: &[(&str, &str)]) -> bool {
    let widths: Vec<f64> = entries
        .iter()
        .map(|(name, _)| 18.0 + name.chars().count() as f64 * 7.0)
        .collect();
    let total: f64 = widths.iter().sum::<f64>() + 10.0 * (entries.len().saturating_sub(1)) as f64;
    // Right of the title when it fits, otherwise on its own line below it.
    let (mut x, y) = if m.title_end + 24.0 <= 492.0 - total {
        (492.0 - total, 35.0)
    } else {
        (28.0, 58.0)
    };
    for ((name, color), width) in entries.iter().zip(widths) {
        write!(
            svg,
            "<circle cx='{:.1}' cy='{y:.1}' r='5' fill='{color}'/><text x='{:.1}' y='{:.1}' fill='{}' font-size='13'>{}</text>",
            x + 5.0,
            x + 14.0,
            y + 4.5,
            m.label,
            xml_text(name)
        )
        .unwrap();
        x += width + 10.0;
    }
    y > 35.0
}

fn radius(size: f64) -> f64 {
    (size / std::f64::consts::PI).sqrt()
}

fn dumbbell(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let (low, high) = range(
        rows.iter()
            .flat_map(|row| [row[1].number(), row[2].number()])
            .flatten(),
        true,
    );
    let x = scale(low, high, plot.left, plot.right);
    legend(svg, m, &[("Budget", m.second), ("Réel", &m.accent)]);
    x_grid(svg, m, plot, low, high);
    for (index, row) in rows.iter().enumerate() {
        let y = plot.row(index);
        row_label(svg, m, y, row[0].text());
        if let (Some(budget), Some(actual)) = (row[1].number(), row[2].number()) {
            write!(svg, "<line x1='{:.1}' x2='{:.1}' y1='{y:.1}' y2='{y:.1}' stroke='{}' stroke-width='{LINE_WIDTH}'/>", x(budget), x(actual), m.line).unwrap();
        }
        for (value, size, fill) in [
            (row[1].number(), POINT_SIZE, m.second),
            (row[2].number(), ACCENT_POINT_SIZE, m.accent.as_str()),
        ] {
            if let Some(value) = value {
                write!(
                    svg,
                    "<circle cx='{:.1}' cy='{y:.1}' r='{:.1}' fill='{fill}'/>",
                    x(value),
                    radius(size)
                )
                .unwrap();
            }
        }
    }
}

fn target_bars(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let (low, high) = range(
        rows.iter()
            .flat_map(|row| [row[1].number(), row[2].number()])
            .flatten(),
        true,
    );
    let x = scale(low, high, plot.left, plot.right);
    legend(svg, m, &[("Réel", &m.accent), ("Objectif", m.third)]);
    x_grid(svg, m, plot, low, high);
    for (index, row) in rows.iter().enumerate() {
        let y = plot.row(index);
        row_label(svg, m, y, row[0].text());
        if let Some(actual) = row[1].number() {
            let (a, b) = (x(0.0_f64.max(low)), x(actual));
            write!(
                svg,
                "<rect x='{:.1}' y='{:.1}' width='{:.1}' height='{:.1}' rx='3' fill='{}'/>",
                a.min(b),
                y - plot.bar() / 2.0,
                (b - a).abs(),
                plot.bar(),
                m.accent
            )
            .unwrap();
        }
        if let Some(target) = row[2].number() {
            write!(
                svg,
                "<rect x='{:.1}' y='{:.1}' width='3' height='22' fill='{}'/>",
                x(target) - 1.5,
                y - 11.0,
                m.third
            )
            .unwrap();
        }
    }
}

fn trend(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let values: Vec<Option<f64>> = rows.iter().map(|row| row[1].number()).collect();
    let (low, high) = range(values.iter().flatten().copied(), true);
    let y = scale(low, high, plot.bottom, plot.top);
    let steps = rows.len().saturating_sub(1).max(1) as f64;
    let x = |index: usize| plot.left + (plot.right - plot.left) * index as f64 / steps;
    y_grid(svg, m, plot, low, high);
    let points: Vec<String> = values
        .iter()
        .enumerate()
        .filter_map(|(index, value)| value.map(|value| format!("{:.1},{:.1}", x(index), y(value))))
        .collect();
    write!(svg, "<polyline points='{}' fill='none' stroke='{}' stroke-width='{LINE_WIDTH}' stroke-linejoin='round'/>", points.join(" "), m.accent).unwrap();
    for (index, value) in values.iter().enumerate() {
        if let Some(value) = value {
            write!(
                svg,
                "<circle cx='{:.1}' cy='{:.1}' r='{:.1}' fill='{}'/>",
                x(index),
                y(*value),
                radius(60.0),
                m.accent
            )
            .unwrap();
        }
    }
    let last = rows.len().saturating_sub(1);
    for (index, anchor) in [(0, "start"), (last, "end")] {
        if let Some(row) = rows.get(index) {
            write!(
                svg,
                "<text x='{:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='{anchor}'>{}</text>",
                x(index),
                plot.bottom + 16.0,
                m.label,
                xml_text(&month_label(row[0].text()))
            )
            .unwrap();
        }
    }
}

/// `2026-01-01` as `janv. 2026`; other text is kept as it is.
fn month_label(text: &str) -> String {
    const MONTHS: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    let mut parts = text.split(['-', '/']);
    match (parts.next(), parts.next()) {
        (Some(year), Some(month)) if year.len() == 4 => month
            .parse::<usize>()
            .ok()
            .and_then(|month| MONTHS.get(month.wrapping_sub(1)))
            .map_or_else(|| text.to_owned(), |name| format!("{name} {year}")),
        _ => text.to_owned(),
    }
}

fn waterfall(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    // Steps follow the Ordre column, as in the template; rows without an
    // order go after the ordered ones, in their own order.
    let mut rows: Vec<&Row> = rows.iter().collect();
    rows.sort_by(|a, b| {
        let order = |row: &Row| row[2].number().unwrap_or(f64::INFINITY);
        order(a).total_cmp(&order(b))
    });
    let mut total = 0.0;
    let bars: Vec<(f64, f64, f64)> = rows
        .iter()
        .map(|row| {
            let change = row[1].number().unwrap_or_default();
            let start = total;
            total += change;
            (start, total, change)
        })
        .collect();
    let (low, high) = range(bars.iter().flat_map(|(start, end, _)| [*start, *end]), true);
    let y = scale(low, high, plot.bottom, plot.top);
    y_grid(svg, m, plot, low, high);
    // The steps, then the total from zero, as in the template.
    let steps = bars
        .iter()
        .zip(&rows)
        .map(|((start, end, change), row)| {
            let fill = if *change < 0.0 {
                m.unfavorable
            } else {
                m.accent.as_str()
            };
            (*start, *end, fill, row[0].text())
        })
        .chain(std::iter::once((0.0, total, m.second, "Total")));
    let band = (plot.right - plot.left) / (rows.len() + 1) as f64;
    for (index, (start, end, fill, name)) in steps.enumerate() {
        let left = plot.left + band * (index as f64 + 0.2);
        let (top, bottom) = (y(start.max(end)), y(start.min(end)));
        write!(
            svg,
            "<rect x='{left:.1}' y='{top:.1}' width='{:.1}' height='{:.1}' rx='2' fill='{fill}'/>",
            band * 0.6,
            (bottom - top).max(1.0)
        )
        .unwrap();
        write!(
            svg,
            "<text x='{:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='middle'>{}</text>",
            left + band * 0.3,
            plot.bottom + 16.0,
            m.label,
            xml_text(name)
        )
        .unwrap();
    }
}

fn stacked(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let palette = [m.accent.as_str(), m.third, m.second, m.line];
    let categories = distinct(rows, 0);
    let series = distinct(rows, 1);
    let entries: Vec<(&str, &str)> = series
        .iter()
        .enumerate()
        .map(|(index, name)| (*name, palette[index % palette.len()]))
        .collect();
    legend(svg, m, &entries);
    x_grid_with(svg, m, plot, 0.0, 1.0, |share| {
        format!("{:.0} %", share * 100.0)
    });
    for (index, category) in categories.iter().enumerate() {
        let y = plot.row(index);
        row_label(svg, m, y, category);
        let parts: Vec<(usize, f64)> = rows
            .iter()
            .filter(|row| row[0].text() == *category)
            .filter_map(|row| {
                let position = series.iter().position(|name| *name == row[1].text())?;
                Some((position, row[2].number().unwrap_or_default().max(0.0)))
            })
            .collect();
        let total: f64 = parts.iter().map(|(_, value)| value).sum();
        if total <= 0.0 {
            continue;
        }
        let mut left = plot.left;
        for (position, value) in parts {
            let width = (plot.right - plot.left) * value / total;
            write!(
                svg,
                "<rect x='{left:.1}' y='{:.1}' width='{width:.1}' height='{:.1}' fill='{}'/>",
                y - plot.bar() / 2.0,
                plot.bar(),
                palette[position % palette.len()]
            )
            .unwrap();
            left += width;
        }
    }
}

fn scatter(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let points: Vec<(&str, f64, f64)> = rows
        .iter()
        .filter_map(|row| Some((row[0].text(), row[1].number()?, row[2].number()?)))
        .collect();
    let (x_low, x_high) = range(points.iter().map(|point| point.1), true);
    let (y_low, y_high) = range(points.iter().map(|point| point.2), true);
    // Room on the right for the last point's label.
    let points_area = Plot {
        right: plot.right - 56.0,
        ..*plot
    };
    let x = scale(x_low, x_high, points_area.left, points_area.right);
    let y = scale(y_low, y_high, plot.bottom, plot.top);
    y_grid(svg, m, plot, y_low, y_high);
    x_grid(svg, m, &points_area, x_low, x_high);
    for (name, px, py) in points {
        write!(svg, "<circle cx='{:.1}' cy='{:.1}' r='{:.1}' fill='{}' fill-opacity='0.9'/><text x='{:.1}' y='{:.1}' fill='{}' font-size='12'>{}</text>", x(px), y(py), radius(ACCENT_POINT_SIZE), m.accent, x(px) + 10.0, y(py) + 4.0, m.label, xml_text(name)).unwrap();
    }
}

fn ranking(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let mut ranked: Vec<(&str, f64)> = rows
        .iter()
        .filter_map(|row| Some((row[0].text(), row[1].number()?)))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (low, high) = range(ranked.iter().map(|(_, value)| *value), true);
    let plot = Plot {
        rows: ranked.len(),
        ..*plot
    };
    // Room on the right for the value labels.
    let x = scale(low, high, plot.left, plot.right - 48.0);
    for (index, (name, value)) in ranked.iter().enumerate() {
        let y = plot.row(index);
        row_label(svg, m, y, name);
        let (a, b) = (x(0.0_f64.max(low)), x(*value));
        write!(
            svg,
            "<rect x='{:.1}' y='{:.1}' width='{:.1}' height='{:.1}' rx='3' fill='{}'/><text x='{:.1}' y='{:.1}' fill='{}' font-size='12'>{}</text>",
            a.min(b),
            y - plot.bar() / 2.0,
            (b - a).abs(),
            plot.bar(),
            m.accent,
            a.max(b) + 6.0,
            y + 4.0,
            m.label,
            label(*value)
        )
        .unwrap();
    }
}

fn year_over_year(svg: &mut String, m: &Marks, plot: &Plot, rows: &[Row]) {
    let (low, high) = range(
        rows.iter()
            .flat_map(|row| [row[1].number(), row[2].number()])
            .flatten(),
        true,
    );
    let below = legend(
        svg,
        m,
        &[("Période N", &m.accent), ("Période N-1", m.second)],
    );
    // A legend under the title pushes the plot down.
    let plot = &Plot {
        top: if below { plot.top + 18.0 } else { plot.top },
        ..*plot
    };
    let y = scale(low, high, plot.bottom, plot.top);
    let steps = rows.len().saturating_sub(1).max(1) as f64;
    let x = |index: usize| plot.left + (plot.right - plot.left) * index as f64 / steps;
    y_grid(svg, m, plot, low, high);
    // Previous period first, so the current one is drawn on top.
    for (column, color, dash) in [(2, m.second, "6 4"), (1, m.accent.as_str(), "none")] {
        let points: Vec<String> = rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                row[column]
                    .number()
                    .map(|value| format!("{:.1},{:.1}", x(index), y(value)))
            })
            .collect();
        write!(svg, "<polyline points='{}' fill='none' stroke='{color}' stroke-width='{LINE_WIDTH}' stroke-dasharray='{dash}' stroke-linejoin='round'/>", points.join(" ")).unwrap();
        for (index, row) in rows.iter().enumerate() {
            if let Some(value) = row[column].number() {
                write!(
                    svg,
                    "<circle cx='{:.1}' cy='{:.1}' r='{:.1}' fill='{color}'/>",
                    x(index),
                    y(value),
                    radius(50.0)
                )
                .unwrap();
            }
        }
    }
    let last = rows.len().saturating_sub(1);
    for (index, anchor) in [(0, "start"), (last, "end")] {
        if let Some(row) = rows.get(index) {
            write!(
                svg,
                "<text x='{:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='{anchor}'>{}</text>",
                x(index),
                plot.bottom + 16.0,
                m.label,
                xml_text(&month_label(row[0].text()))
            )
            .unwrap();
        }
    }
}

fn donut(svg: &mut String, m: &Marks, rows: &[Row]) {
    let palette = [m.accent.as_str(), m.third, m.second, m.line];
    let mut parts: Vec<(&str, f64)> = rows
        .iter()
        .filter_map(|row| Some((row[0].text(), row[1].number()?.max(0.0))))
        .collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    let total: f64 = parts.iter().map(|(_, value)| value).sum();
    let (cx, cy, outer, inner) = (150.0, 172.0, 96.0, 58.0);
    let point = |r: f64, angle: f64| (cx + r * angle.sin(), cy - r * angle.cos());
    let mut angle = 0.0;
    for (index, (_, value)) in parts.iter().enumerate() {
        if total <= 0.0 {
            break;
        }
        // A full circle cannot be one arc: stop just short of it.
        let sweep = (value / total * std::f64::consts::TAU).min(std::f64::consts::TAU - 1e-4);
        let end = angle + sweep;
        let large = u8::from(sweep > std::f64::consts::PI);
        let (a, b, c, d) = (
            point(outer, angle),
            point(outer, end),
            point(inner, end),
            point(inner, angle),
        );
        write!(
            svg,
            "<path d='M{:.2},{:.2} A{outer},{outer} 0 {large} 1 {:.2},{:.2} L{:.2},{:.2} A{inner},{inner} 0 {large} 0 {:.2},{:.2} Z' fill='{}' stroke='{}' stroke-width='2'/>",
            a.0,
            a.1,
            b.0,
            b.1,
            c.0,
            c.1,
            d.0,
            d.1,
            palette[index % palette.len()],
            m.card
        )
        .unwrap();
        angle = end;
    }
    // Legend on the right: name and share of the total.
    let step = (184.0 / parts.len().max(1) as f64).min(34.0);
    let top = cy - step * (parts.len() as f64 - 1.0) / 2.0;
    for (index, (name, value)) in parts.iter().enumerate() {
        let y = top + step * index as f64;
        let share = if total > 0.0 { value / total } else { 0.0 };
        write!(
            svg,
            "<circle cx='296' cy='{y:.1}' r='6' fill='{}'/><text x='310' y='{:.1}' fill='{}' font-size='14'>{}</text><text x='492' y='{:.1}' fill='{}' font-size='14' font-weight='600' text-anchor='end'>{} %</text>",
            palette[index % palette.len()],
            y + 5.0,
            m.ink,
            xml_text(name),
            y + 5.0,
            m.ink,
            (share * 100.0).round()
        )
        .unwrap();
    }
}

fn heatmap(svg: &mut String, m: &Marks, rows: &[Row]) {
    let lines = distinct(rows, 0);
    let columns = distinct(rows, 1);
    let (low, high) = range(rows.iter().filter_map(|row| row[2].number()), false);
    let (left, right, top, bottom) = (120.0, 492.0, 84.0, PREVIEW_HEIGHT - 24.0);
    let width = (right - left) / columns.len().max(1) as f64;
    let height = (bottom - top) / lines.len().max(1) as f64;
    for (index, name) in columns.iter().enumerate() {
        write!(
            svg,
            "<text x='{:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='middle'>{}</text>",
            left + width * (index as f64 + 0.5),
            top - 10.0,
            m.label,
            xml_text(name)
        )
        .unwrap();
    }
    for (line, name) in lines.iter().enumerate() {
        row_label(svg, m, top + height * (line as f64 + 0.5), name);
    }
    for row in rows {
        let (Some(line), Some(column)) = (
            lines.iter().position(|name| *name == row[0].text()),
            columns.iter().position(|name| *name == row[1].text()),
        ) else {
            continue;
        };
        let Some(value) = row[2].number() else {
            continue;
        };
        let share = if high > low {
            (value - low) / (high - low)
        } else {
            1.0
        };
        let (x, y) = (left + width * column as f64, top + height * line as f64);
        let fill = mix(m.line, &m.accent, share);
        write!(
            svg,
            "<rect x='{:.1}' y='{:.1}' width='{:.1}' height='{:.1}' rx='4' fill='{}'/><text x='{:.1}' y='{:.1}' fill='{}' font-size='12' text-anchor='middle'>{}</text>",
            x + 1.5,
            y + 1.5,
            width - 3.0,
            height - 3.0,
            fill,
            x + width / 2.0,
            y + height / 2.0 + 4.0,
            readable_ink(&fill),
            label(value)
        )
        .unwrap();
    }
}

/// Relative luminance of a `#RRGGBB` color (WCAG).
fn luminance(color: &str) -> f64 {
    let channel = |index: usize| {
        let value = u8::from_str_radix(color.get(1 + index * 2..3 + index * 2).unwrap_or("00"), 16)
            .map_or(0.0, f64::from)
            / 255.0;
        if value <= 0.039_28 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2)
}

/// Black or white, whichever contrasts more with `fill`.
fn readable_ink(fill: &str) -> &'static str {
    let fill = luminance(fill);
    let on_black = (fill + 0.05) / 0.05;
    let on_white = 1.05 / (fill + 0.05);
    if on_black >= on_white {
        "#000000"
    } else {
        "#FFFFFF"
    }
}

/// A color between two `#RRGGBB` colors, `share` of the way to `to`.
fn mix(from: &str, to: &str, share: f64) -> String {
    let channel = |color: &str, index: usize| {
        u8::from_str_radix(color.get(1 + index * 2..3 + index * 2).unwrap_or("00"), 16)
            .map_or(0.0, f64::from)
    };
    let share = share.clamp(0.0, 1.0);
    let mut color = String::from("#");
    for index in 0..3 {
        let value = channel(from, index) + (channel(to, index) - channel(from, index)) * share;
        write!(color, "{:02X}", value.round() as u8).unwrap();
    }
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> TemplateInfo {
        TemplateInfo {
            uuid: "00000000-0000-4000-8000-000000000000".to_owned(),
            generated: "2026-11-12T00:00:00.000Z".to_owned(),
        }
    }

    #[test]
    fn every_chart_exports_its_roles_and_previews_its_sample() {
        for def in &CHARTS {
            let chart = Chart::new(def.kind);
            let json = chart.template_json(&info());
            assert!(
                json.contains("\"metaVersion\": 1, \"provider\": \"vegaLite\""),
                "{}",
                def.name
            );
            for (index, role) in def.roles.iter().enumerate() {
                assert!(
                    json.contains(&format!(
                        "\"key\": \"__{index}__\", \"name\": {}",
                        json_name(role.name)
                    )),
                    "{}",
                    def.name
                );
                assert!(
                    json.contains(&format!("\"field\": \"__{index}__\"")),
                    "{} · {}",
                    def.name,
                    role.name
                );
            }
            assert_eq!(
                json.matches('{').count(),
                json.matches('}').count(),
                "{}",
                def.name
            );
            assert_eq!(
                json.matches('[').count(),
                json.matches(']').count(),
                "{}",
                def.name
            );
            let rows = parse_rows(def.kind, def.sample).unwrap();
            let svg = chart.preview_svg(&rows);
            assert!(
                svg.starts_with("<svg") && svg.ends_with("</svg>"),
                "{}",
                def.name
            );
            assert!(!svg.contains("NaN") && !svg.contains("inf"), "{}", def.name);
        }
    }

    fn json_name(name: &str) -> String {
        json(name)
    }

    #[test]
    fn titles_are_escaped_in_json_and_svg() {
        let chart = Chart {
            title: "Budget \"2026\" \\ <réel>".to_owned(),
            ..Chart::new(ChartKind::Dumbbell)
        };
        assert!(
            chart
                .template_json(&info())
                .contains("\"name\": \"Budget \\\"2026\\\" \\\\ <réel>\"")
        );
        let rows = parse_rows(ChartKind::Dumbbell, ChartKind::Dumbbell.def().sample).unwrap();
        assert!(
            chart
                .preview_svg(&rows)
                .contains("Budget \"2026\" \\ &lt;réel&gt;")
        );
    }

    #[test]
    fn rows_follow_the_roles() {
        let rows = parse_rows(ChartKind::Dumbbell, "A ; 1,5 ;\n\nB;;2").unwrap();
        assert_eq!(
            rows[0],
            vec![
                Cell::Text("A".into()),
                Cell::Number(Some(1.5)),
                Cell::Number(None)
            ]
        );
        assert_eq!(parse_rows(ChartKind::Dumbbell, "A ; x ; 1"), Err(1));
        assert_eq!(
            parse_rows(ChartKind::Dumbbell, "A ; 1 ; 2\n ; 1 ; 2"),
            Err(2)
        );
        assert_eq!(parse_rows(ChartKind::Trend, "2026-01-01 ; 4 ; 5"), Err(1));
        assert_eq!(parse_rows(ChartKind::Waterfall, ""), Err(1));
    }

    #[test]
    fn preview_and_template_share_colors() {
        for kind in [ChartKind::Dumbbell, ChartKind::Stacked] {
            let chart = Chart {
                accent: [0x26, 0x29, 0x33],
                surface: Surface::Dark,
                ..Chart::new(kind)
            };
            let json = chart.template_json(&info());
            let svg = chart.preview_svg(&parse_rows(kind, kind.def().sample).unwrap());
            for color in ["#262933", "#A7A8AD"] {
                assert!(
                    json.contains(color) && svg.contains(color),
                    "{kind:?} {color}"
                );
            }
        }
    }

    #[test]
    fn new_charts_draw_their_details() {
        let preview = |kind: ChartKind| {
            Chart::new(kind).preview_svg(&parse_rows(kind, kind.def().sample).unwrap())
        };
        assert!(preview(ChartKind::Waterfall).contains(">Total<"));
        let ranking = preview(ChartKind::Ranking);
        assert!(ranking.find(">Gamma<") < ranking.find(">Alpha<"));
        assert!(preview(ChartKind::Donut).contains(">48 %<"));
        assert!(preview(ChartKind::YearOverYear).contains("stroke-dasharray='6 4'"));
        assert_eq!(mix("#000000", "#FFFFFF", 0.5), "#808080");
        assert_eq!(mix("#000000", "#FFFFFF", 2.0), "#FFFFFF");
    }

    #[test]
    fn heatmap_labels_stay_readable_on_every_cell() {
        for surface in [Surface::Light, Surface::Dark] {
            let chart = Chart {
                surface,
                ..Chart::new(ChartKind::Heatmap)
            };
            let rows = parse_rows(ChartKind::Heatmap, ChartKind::Heatmap.def().sample).unwrap();
            let svg = chart.preview_svg(&rows);
            // The highest cell is pure gold: its label is black, never white.
            assert!(svg.contains("fill='#CCAA4B'/><text"), "{surface:?}");
            let gold_label = svg.split("fill='#CCAA4B'/>").nth(1).unwrap();
            assert!(gold_label.contains("fill='#000000'"), "{surface:?}");
            let json = chart.template_json(&info());
            assert!(json.contains(r##""test": "datum['Part'] >= 0.5", "value": "#000000""##));
        }
        assert_eq!(readable_ink("#151517"), "#FFFFFF");
        assert_eq!(readable_ink("#ECECEA"), "#000000");
    }

    #[test]
    fn waterfall_marks_negative_steps() {
        let chart = Chart::new(ChartKind::Waterfall);
        let rows = parse_rows(ChartKind::Waterfall, "A ; 10 ; 1\nB ; -4 ; 2").unwrap();
        let svg = chart.preview_svg(&rows);
        assert!(svg.contains("#B3261E"));
        assert!(chart.template_json(&info()).contains("datum['__1__'] < 0"));
    }

    #[test]
    fn waterfall_follows_the_order_column_and_keeps_a_step_named_total() {
        let chart = Chart::new(ChartKind::Waterfall);
        // Rows arrive out of order, and one source step is called Total.
        let rows = parse_rows(
            ChartKind::Waterfall,
            "Coûts ; -40 ; 3\nBudget ; 500 ; 1\nTotal ; 15 ; 2",
        )
        .unwrap();
        let svg = chart.preview_svg(&rows);
        let position = |label: &str| svg.find(&format!(">{label}<")).unwrap();
        assert!(position("Budget") < position("Coûts"));
        assert_eq!(
            svg.matches(">Total<").count(),
            2,
            "the step and the computed total"
        );
        let json = chart.template_json(&info());
        // The running sum and the axis share the declared order.
        assert!(json.contains(r#""sort": [{ "field": "__2__", "order": "ascending" }]"#));
        assert!(json.contains(r#""sort": { "field": "Rang", "op": "min", "order": "ascending" }"#));
        // The computed total has its own key, displayed as Total.
        assert!(json.contains(&format!("'{WATERFALL_TOTAL}'")));
        assert!(!json.contains(r#""calculate": "'Total'""#));
    }
}
