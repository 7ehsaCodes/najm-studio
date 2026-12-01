//! Test bench: the current visual under edge cases, and checks before copy.
//!
//! The bench shows how a visual behaves with values Power BI will produce
//! sooner or later (blank, zero, negative, very large, a long title), so the
//! user can fix the design before pasting the DAX into Power BI.

use super::*;

/// A title long enough to overflow every template.
const LONG_TITLE: &str = "Chiffre d’affaires consolidé de toutes les régions, de tous les canaux et de tous les produits";

/// DAX measures longer than this risk being slow or rejected as an image URL.
const LONG_DAX: usize = 30_000;

/// The visual under one edge case.
pub struct EdgeCase {
    pub label: &'static str,
    pub config: VisualConfig,
    pub samples: Vec<Option<f64>>,
}

impl EdgeCase {
    pub fn svg(&self) -> String {
        preview(&self.config, &self.samples)
    }
}

/// Edge cases for the current design and example values.
pub fn edge_cases(config: &VisualConfig, samples: &[Option<f64>]) -> Vec<EdgeCase> {
    let base = if samples.iter().any(Option::is_some) {
        samples.to_vec()
    } else {
        default_samples(config.template)
    };
    let scaled = |factor: f64| -> Vec<Option<f64>> {
        base.iter().map(|value| value.map(|v| v * factor)).collect()
    };
    let case = |label, samples: Vec<Option<f64>>| EdgeCase {
        label,
        config: config.clone(),
        samples,
    };
    let mut long_title = config.clone();
    long_title.title = LONG_TITLE.to_owned();
    let mut cases = Vec::new();
    if config.template.is_series() {
        cases.push(case("Série vide", Vec::new()));
        cases.push(case(
            "Un seul point",
            base.iter().take(1).copied().collect(),
        ));
    } else {
        cases.push(case("Valeurs vides", vec![None; base.len()]));
        cases.push(case("Zéro", vec![Some(0.0); base.len()]));
    }
    cases.push(case("Valeurs négatives", scaled(-1.0)));
    cases.push(case("Très grandes valeurs", scaled(1.0e6)));
    cases.push(EdgeCase {
        label: "Titre long",
        config: long_title,
        samples: base,
    });
    cases
}

/// Something to look at before copying the DAX.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub message: String,
}

/// Checks the design and the export. Invalid bindings are flagged by the
/// copy action itself, so they are not repeated here.
pub fn checks(config: &VisualConfig, bindings: &[String], samples: &[Option<f64>]) -> Vec<Check> {
    let mut found = Vec::new();
    let mut add = |message: String| found.push(Check { message });

    if preview(config, samples).contains('…') {
        add("Le titre est coupé : raccourcis-le ou choisis un format plus large.".to_owned());
    }
    let card = match config.surface {
        Surface::Light => [0xFF, 0xFF, 0xFF],
        Surface::Dark => [0x15, 0x15, 0x17],
    };
    if contrast(config.accent, card) < 1.5 {
        add(
            "L’accent se distingue mal du fond de la carte : choisis une couleur plus contrastée."
                .to_owned(),
        );
    }
    if invalid_binding(config.template, bindings).is_none()
        && let Ok(dax) = export_dax(config, bindings)
        && dax.len() > LONG_DAX
    {
        add(format!(
            "Mesure DAX très longue ({} caractères) : Power BI peut l’afficher lentement.",
            dax.len()
        ));
    }
    if edge_cases(config, samples)
        .iter()
        .any(|case| has_invalid_number(&case.svg()))
    {
        add("Un cas limite produit une valeur invalide.".to_owned());
    }
    found
}

/// Whether an SVG attribute holds a number Rust printed as `NaN` or `inf`.
/// Only attribute values are read (geometry, sizes, points), never the text
/// the visual shows, so a title such as "info" is not mistaken for one.
fn has_invalid_number(svg: &str) -> bool {
    svg.split("='").skip(1).any(|rest| {
        let value = rest.split('\'').next().unwrap_or_default();
        value
            .split([' ', ','])
            .any(|token| matches!(token, "NaN" | "inf" | "-inf" | "-NaN"))
    })
}

/// WCAG contrast ratio between two sRGB colors.
fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let luminance = |[r, g, b]: [u8; 3]| {
        let channel = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.039_28 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_numbers_are_read_from_attributes_only() {
        assert!(!has_invalid_number(
            "<text x='10'>info · infini · NaN</text>"
        ));
        assert!(has_invalid_number("<rect width='NaN'/>"));
        assert!(has_invalid_number("<polyline points='1,2 inf,3'/>"));
        assert!(!has_invalid_number("<rect width='12.5' fill='#FFFFFF'/>"));
    }

    #[test]
    fn every_template_survives_its_edge_cases() {
        for template in Template::ALL {
            let config = VisualConfig::new(template);
            let cases = edge_cases(&config, &default_samples(template));
            assert_eq!(cases.len(), 5, "{}", template.name());
            for case in &cases {
                let svg = case.svg();
                assert!(
                    svg.starts_with("<svg"),
                    "{} · {}",
                    template.name(),
                    case.label
                );
                assert!(
                    !svg.contains("NaN") && !svg.contains("inf"),
                    "{} · {}",
                    template.name(),
                    case.label
                );
            }
            let title = cases
                .iter()
                .find(|case| case.label == "Titre long")
                .unwrap();
            assert!(title.svg().contains('…'), "{}", template.name());
        }
    }

    #[test]
    fn series_cases_cover_empty_and_single_point() {
        let config = VisualConfig::new(Template::Sparkline);
        let cases = edge_cases(&config, &default_samples(Template::Sparkline));
        assert!(cases[0].svg().contains("Données insuffisantes"));
        assert!(cases[1].svg().contains("Données insuffisantes"));
    }

    #[test]
    fn checks_flag_long_titles_and_weak_accents() {
        let bindings: Vec<String> = Template::Kpi
            .bindings()
            .iter()
            .map(|binding| binding.default_measure.to_owned())
            .collect();
        let samples = default_samples(Template::Kpi);
        let mut config = VisualConfig::new(Template::Kpi);
        assert!(checks(&config, &bindings, &samples).is_empty());

        config.title = LONG_TITLE.to_owned();
        config.accent = [0xF5, 0xF5, 0xF5];
        let found = checks(&config, &bindings, &samples);
        assert_eq!(found.len(), 2);
        assert!(found[0].message.contains("titre est coupé"));
        assert!(found[1].message.contains("accent"));

        config.surface = Surface::Dark;
        config.title = "Ventes".to_owned();
        assert!(checks(&config, &bindings, &samples).is_empty());
    }
}
