//! The template registry: every template is declared once, here.
//!
//! To add a template, add a `Template` variant and one `TemplateDef` entry at
//! the same position in `REGISTRY`. The name, description, gallery category,
//! bindings, default title and renderer all come from that entry.

use super::*;

/// Gallery filter a template belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Category {
    Kpi,
    Goal,
    Comparison,
    Trend,
    Status,
}

impl Category {
    pub const ALL: [Self; 5] = [
        Self::Kpi,
        Self::Goal,
        Self::Comparison,
        Self::Trend,
        Self::Status,
    ];

    /// Plural label of the gallery filter.
    pub fn label(self) -> &'static str {
        match self {
            Self::Kpi => "KPI",
            Self::Goal => "Objectifs",
            Self::Comparison => "Comparaisons",
            Self::Trend => "Tendances",
            Self::Status => "Statuts",
        }
    }
}

/// Drawing family that renders a template.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Renderer {
    /// Value against a target on a horizontal track.
    Linear,
    /// Value against a target on a ring or gauge.
    Circular,
    /// Parts of a whole.
    Shares,
    /// Two or three values on a common scale.
    Comparison,
    /// One measure along a date or number axis.
    Series,
    /// A value judged against thresholds.
    Status,
    /// A headline number with an optional change.
    Metric,
}

pub struct TemplateDef {
    pub template: Template,
    pub name: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub bindings: &'static [BindingSpec],
    /// Title of a new draft.
    pub default_title: &'static str,
    pub(crate) renderer: Renderer,
}

const KPI_BINDINGS: &[BindingSpec] = &[VALUE, TARGET, TREND];
const PROJECT_BINDINGS: &[BindingSpec] = &[
    binding("Réalisé", "[Projets livrés]", 37.0),
    binding("Objectif", "[Projets prévus]", 48.0),
];
const BUDGET_BINDINGS: &[BindingSpec] = &[
    binding("Réel", "[Dépenses]", 68_000.0),
    binding("Référence", "[Budget]", 80_000.0),
];
const PERIOD_BINDINGS: &[BindingSpec] = &[
    binding("Actuel", "[Ventes actuelles]", 842_000.0),
    binding("Précédent", "[Ventes précédentes]", 749_000.0),
];
const SALES_SERIES: &[BindingSpec] = &[
    series_value("[Ventes]", &[38.0, 55.0, 47.0, 72.0, 66.0, 84.0]),
    AXIS,
];
const MARGIN_SERIES: &[BindingSpec] = &[
    series_value("[Marge]", &[-12.0, 8.0, 0.0, 18.0, -5.0, 11.0]),
    AXIS,
];
const SHARE_BINDINGS: &[BindingSpec] = &[
    binding("Part A", "[Part A]", 48.0),
    binding("Part B", "[Part B]", 32.0),
    binding("Part C", "[Part C]", 20.0),
];

const fn def(
    template: Template,
    name: &'static str,
    description: &'static str,
    category: Category,
    bindings: &'static [BindingSpec],
    default_title: &'static str,
    renderer: Renderer,
) -> TemplateDef {
    TemplateDef {
        template,
        name,
        description,
        category,
        bindings,
        default_title,
        renderer,
    }
}

use Category as C;
use Renderer as R;
use Template as T;

/// All templates, in gallery order. Entry `i` describes `Template::ALL[i]`.
pub static REGISTRY: [TemplateDef; 30] = [
    def(
        T::Kpi,
        "Carte KPI signature",
        "Valeur, objectif et variation signée",
        C::Kpi,
        KPI_BINDINGS,
        "Chiffre d’affaires",
        R::Linear,
    ),
    def(
        T::Ring,
        "Anneau de progression",
        "Une valeur et sa progression vers un objectif",
        C::Goal,
        &[
            binding("Terminé", "[Tickets résolus]", 72.0),
            binding("Total", "[Tickets ouverts]", 100.0),
        ],
        "Tickets résolus",
        R::Circular,
    ),
    def(
        T::Comparison,
        "Barres comparatives",
        "Deux mesures comparées sur une même échelle",
        C::Comparison,
        BUDGET_BINDINGS,
        "Budget et dépenses",
        R::Comparison,
    ),
    def(
        T::Progress,
        "Barre de progression",
        "Avancement vers un objectif",
        C::Goal,
        PROJECT_BINDINGS,
        "Projets livrés",
        R::Linear,
    ),
    def(
        T::Sparkline,
        "Mini-tendance",
        "Évolution d’une mesure sur un axe de dates",
        C::Trend,
        SALES_SERIES,
        "Ventes par période",
        R::Series,
    ),
    def(
        T::Status,
        "Indicateur de statut",
        "Valeur évaluée par rapport à un seuil",
        C::Status,
        &[
            binding("Valeur", "[Qualité]", 96.0),
            binding("Seuil", "[Seuil qualité]", 95.0),
        ],
        "Qualité de service",
        R::Status,
    ),
    def(
        T::Delta,
        "Variation entre périodes",
        "Valeur actuelle et variation relative",
        C::Kpi,
        PERIOD_BINDINGS,
        "Chiffre d’affaires",
        R::Metric,
    ),
    def(
        T::Bullet,
        "Barre à deux repères",
        "Valeur, seuil et objectif sur une barre",
        C::Goal,
        &[
            binding("Réalisé", "[Commandes]", 82.0),
            binding("Objectif", "[Objectif commandes]", 100.0),
            binding("Seuil", "[Seuil commandes]", 70.0),
        ],
        "Commandes traitées",
        R::Linear,
    ),
    def(
        T::Gauge,
        "Jauge semi-circulaire",
        "Progression sur un demi-cercle",
        C::Goal,
        &[
            binding("Réalisé", "[Appels traités]", 86.0),
            binding("Objectif", "[Objectif appels]", 100.0),
        ],
        "Appels traités",
        R::Circular,
    ),
    def(
        T::Share,
        "Répartition en trois parts",
        "Contribution de chaque part au total",
        C::Comparison,
        SHARE_BINDINGS,
        "Répartition des ventes",
        R::Shares,
    ),
    def(
        T::Variance,
        "Écart centré",
        "Écart positif ou négatif autour de zéro",
        C::Comparison,
        BUDGET_BINDINGS,
        "Écart au budget",
        R::Comparison,
    ),
    def(
        T::Columns,
        "Colonnes par période",
        "Une colonne par période sur une échelle commune",
        C::Trend,
        SALES_SERIES,
        "Ventes par période",
        R::Series,
    ),
    def(
        T::Dumbbell,
        "Avant / après",
        "Deux valeurs reliées sur une même échelle",
        C::Comparison,
        PERIOD_BINDINGS,
        "Ventes avant / après",
        R::Comparison,
    ),
    def(
        T::Range,
        "Plage de tolérance",
        "Valeur située entre une borne basse et haute",
        C::Status,
        &[
            binding("Valeur", "[Délai moyen]", 32.0),
            binding("Minimum", "[Délai minimum]", 20.0),
            binding("Maximum", "[Délai maximum]", 45.0),
        ],
        "Délai moyen",
        R::Comparison,
    ),
    def(
        T::Ranking,
        "Classement à trois valeurs",
        "Trois mesures ordonnées par valeur",
        C::Comparison,
        &[
            binding("Canal A", "[Canal A]", 82.0),
            binding("Canal B", "[Canal B]", 64.0),
            binding("Canal C", "[Canal C]", 71.0),
        ],
        "Classement des canaux",
        R::Comparison,
    ),
    def(
        T::Rating,
        "Note sur cinq",
        "Cinq étoiles avec une note fractionnaire",
        C::Status,
        &[binding("Note", "[Satisfaction sur 5]", 4.2)],
        "Satisfaction",
        R::Status,
    ),
    def(
        T::Metric,
        "Chiffre clé",
        "Une seule mesure mise en avant",
        C::Kpi,
        &[VALUE],
        "Chiffre d’affaires",
        R::Metric,
    ),
    def(
        T::TargetValue,
        "Carte valeur et objectif",
        "Valeur principale et repère d’objectif",
        C::Goal,
        PROJECT_BINDINGS,
        "Projets livrés",
        R::Linear,
    ),
    def(
        T::Area,
        "Mini-tendance en aire",
        "Évolution avec aire sur un axe de dates",
        C::Trend,
        SALES_SERIES,
        "Ventes par période",
        R::Series,
    ),
    def(
        T::WinLoss,
        "Périodes positives et négatives",
        "Signe de chaque période autour de zéro",
        C::Trend,
        MARGIN_SERIES,
        "Marge par période",
        R::Series,
    ),
    def(
        T::DotTrend,
        "Points par période",
        "Valeurs ponctuelles par période, sans interpolation",
        C::Trend,
        SALES_SERIES,
        "Ventes par période",
        R::Series,
    ),
    def(
        T::Lollipop,
        "Tiges par période",
        "Valeurs signées par période, avec tige et point",
        C::Trend,
        SALES_SERIES,
        "Ventes par période",
        R::Series,
    ),
    def(
        T::DonutShare,
        "Anneau de répartition",
        "Trois contributions disposées en anneau",
        C::Comparison,
        SHARE_BINDINGS,
        "Répartition des ventes",
        R::Shares,
    ),
    def(
        T::Waffle,
        "Grille de progression",
        "Vingt cases représentant l’avancement",
        C::Goal,
        PROJECT_BINDINGS,
        "Projets livrés",
        R::Linear,
    ),
    def(
        T::StepProgress,
        "Progression par segments",
        "Dix segments remplis selon l’avancement",
        C::Goal,
        PROJECT_BINDINGS,
        "Projets livrés",
        R::Linear,
    ),
    def(
        T::Thresholds,
        "Statut à trois niveaux",
        "Deux seuils pour trois états explicites",
        C::Status,
        &[
            binding("Valeur", "[Qualité]", 91.0),
            binding("Seuil bas", "[Seuil bas]", 85.0),
            binding("Seuil haut", "[Seuil haut]", 95.0),
        ],
        "Qualité de service",
        R::Status,
    ),
    def(
        T::NegativeStatus,
        "Statut sous un plafond",
        "Indique si la valeur respecte une limite haute",
        C::Status,
        &[
            binding("Valeur", "[Délai moyen]", 32.0),
            binding("Plafond", "[Délai maximum]", 45.0),
        ],
        "Délai moyen",
        R::Status,
    ),
    def(
        T::Ratio,
        "Réalisé sur total",
        "Deux nombres lus comme un réalisé sur total",
        C::Goal,
        PROJECT_BINDINGS,
        "Projets livrés",
        R::Linear,
    ),
    def(
        T::HeatTiles,
        "Intensité par période",
        "Intensité relative de chaque période",
        C::Trend,
        SALES_SERIES,
        "Ventes par période",
        R::Series,
    ),
    def(
        T::ChangeArrow,
        "Flèche de variation",
        "Variation relative avec flèche et référence",
        C::Kpi,
        PERIOD_BINDINGS,
        "Variation du chiffre d’affaires",
        R::Metric,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_has_exactly_one_entry_at_its_position() {
        for (index, template) in Template::ALL.into_iter().enumerate() {
            assert_eq!(REGISTRY[index].template, template);
            assert_eq!(template as usize, index);
        }
    }

    #[test]
    fn series_templates_bind_a_series_value_and_an_axis() {
        for entry in &REGISTRY {
            let kinds: Vec<_> = entry.bindings.iter().map(|binding| binding.kind).collect();
            if entry.renderer == Renderer::Series {
                assert_eq!(
                    kinds,
                    [BindingKind::Series, BindingKind::Axis],
                    "{}",
                    entry.name
                );
                assert_eq!(entry.category, Category::Trend, "{}", entry.name);
            } else {
                assert!(
                    kinds.iter().all(|kind| *kind == BindingKind::Measure),
                    "{}",
                    entry.name
                );
            }
        }
    }

    #[test]
    fn every_category_has_templates() {
        for category in Category::ALL {
            assert!(REGISTRY.iter().any(|entry| entry.category == category));
        }
    }
}
