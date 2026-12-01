use super::*;

pub(super) fn trend(
    svg: &mut Svg,
    style: &Style<'_>,
    change: &Measure,
    x: &str,
    y: u32,
    size: u32,
    show_missing: bool,
) {
    let c = style.colors;
    let value = &change.dax;
    let symbols = trend_symbols(style.config.trend_icon);
    let [up, down, flat] = symbols.map(dax::text);
    let missing = if show_missing { "—" } else { "" };
    let symbol = svg.slot(
        change.sample.map_or("", |value| {
            let index = if value > 0.0 {
                0
            } else if value < 0.0 {
                1
            } else {
                2
            };
            symbols[index]
        }),
        format!(
            "SWITCH(TRUE(), ISBLANK({value}), \"\", {value} > 0, {up}, {value} < 0, {down}, {flat})"
        ),
    );
    let label = percent_label_with_blank(svg, change, true, missing);
    let favorable_op = if style.config.trend_direction == TrendDirection::HigherIsBetter {
        ">"
    } else {
        "<"
    };
    let fill = svg.slot(
        trend_color(change.sample, style.config.trend_direction, c),
        format!(
            "SWITCH(TRUE(), ISBLANK({value}) || {value} = 0, {}, {value} {favorable_op} 0, {}, {})",
            dax::text(c.label),
            dax::text(c.favorable),
            dax::text(c.unfavorable)
        ),
    );
    let align = if x == "492" { "end" } else { "start" };
    svg.label(x, y, size, 700, &fill, align, &format!("{symbol}{label}"));
}

/// The color of a value that is itself a change: ink when flat or blank.
fn signed_color(value: Option<f64>, direction: TrendDirection, c: &Colors) -> &'static str {
    match value.filter(|value| *value != 0.0) {
        None => c.ink,
        Some(_) => trend_color(value, direction, c),
    }
}

pub(super) fn metric(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let c = style.colors;
    let actual = &measures[0];
    let actual_label = svg.literal(actual);
    match style.config.template {
        Template::Metric if style.config.signed => {
            // A change: "+12,4 %" in the favorable color, "-3,0 %" in the
            // other one.
            let value = &actual.dax;
            let sign = svg.slot(
                if actual.sample.is_some_and(|value| value > 0.0) {
                    "+"
                } else {
                    ""
                },
                format!("IF({value} > 0, \"+\", \"\")"),
            );
            let favorable_op = if style.config.trend_direction == TrendDirection::HigherIsBetter {
                ">"
            } else {
                "<"
            };
            let fill = svg.slot(
                signed_color(actual.sample, style.config.trend_direction, c),
                format!(
                    "SWITCH(TRUE(), ISBLANK({value}) || {value} = 0, {}, {value} {favorable_op} 0, {}, {})",
                    dax::text(c.ink),
                    dax::text(c.favorable),
                    dax::text(c.unfavorable)
                ),
            );
            svg.label(
                "28",
                156,
                68,
                700,
                &fill,
                "start",
                &format!("{sign}{actual_label}"),
            );
            write!(
                svg.xml,
                "<path d='M28 192H88' stroke='{}' stroke-width='5' stroke-linecap='round'/>",
                style.accent
            )
            .unwrap();
        }
        Template::Metric => {
            svg.label("28", 156, 68, 700, c.ink, "start", &actual_label);
            write!(
                svg.xml,
                "<path d='M28 192H88' stroke='{}' stroke-width='5' stroke-linecap='round'/>",
                style.accent
            )
            .unwrap();
        }
        Template::Delta | Template::ChangeArrow => {
            let reference = &measures[1];
            let change = derived(
                svg,
                "__Change",
                actual
                    .sample
                    .zip(reference.sample)
                    .and_then(|(actual, reference)| {
                        (reference != 0.0).then(|| actual / reference.abs() - reference.signum())
                    }),
                format!(
                    "IF({} && {} && {r} <> 0, DIVIDE({a}, ABS({r})) - SIGN({r}))",
                    actual.present(),
                    reference.present(),
                    a = actual.dax,
                    r = reference.dax
                ),
            );
            let reference_label = svg.literal(reference);
            if style.config.template == Template::Delta {
                style.hero(svg, &actual_label);
                write!(
                    svg.xml,
                    "<rect x='28' y='150' width='464' height='55' rx='10' fill='{}'/>",
                    c.track
                )
                .unwrap();
                trend(svg, style, &change, "48", 185, 26, true);
                style.caption(svg, &format!("Précédent {reference_label}"), 185, true);
            } else {
                trend(svg, style, &change, "28", 128, 51, true);
                write!(svg.xml, "<path d='M28 156H492' stroke='{}'/>", c.track).unwrap();
                style.caption(svg, &format!("Actuel {actual_label}"), 198, false);
                style.caption(svg, &format!("Précédent {reference_label}"), 198, true);
            }
        }
        _ => unreachable!(),
    }
}

pub(super) fn status(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let c = style.colors;
    let actual = &measures[0];
    let actual_label = svg.literal(actual);
    style.hero(svg, &actual_label);
    if style.config.template == Template::Rating {
        rating(svg, style, actual);
        return;
    }

    let limit = &measures[1];
    let limit_label = svg.literal(limit);
    let present = format!("{} && {}", actual.present(), limit.present());
    let a = &actual.dax;
    let b = &limit.dax;
    let values = actual.sample.zip(limit.sample);
    let (state, expression) = match style.config.template {
        Template::Thresholds => {
            let high = &measures[2];
            let state = values.zip(high.sample).map_or(0, |((a, low), high)| {
                if high < low {
                    0
                } else if a >= high {
                    3
                } else if a >= low {
                    2
                } else {
                    1
                }
            });
            let h = &high.dax;
            let high_label = svg.literal(high);
            style.caption(svg, &format!("{limit_label} à {high_label}"), 111, true);
            (
                state,
                format!(
                    "SWITCH(TRUE(), NOT ({present} && {} && {b} <= {h}), 0, {a} >= {h}, 3, {a} >= {b}, 2, 1)",
                    high.present()
                ),
            )
        }
        Template::Status | Template::NegativeStatus => {
            let lower = style.config.template == Template::NegativeStatus
                || style.config.trend_direction == TrendDirection::LowerIsBetter;
            let op = if lower { "<=" } else { ">=" };
            let state = values.map_or(0, |(a, b)| {
                if if lower { a <= b } else { a >= b } {
                    3
                } else {
                    1
                }
            });
            let noun = if style.config.template == Template::NegativeStatus {
                "Plafond"
            } else {
                "Seuil"
            };
            style.caption(svg, &format!("{noun} {limit_label}"), 111, true);
            (state, format!("IF({present}, IF({a} {op} {b}, 3, 1), 0)"))
        }
        _ => unreachable!(),
    };
    svg.define("__State", &expression);
    let words = match style.config.template {
        Template::Thresholds => [
            "Seuils ou données invalides",
            "Sous le seuil bas",
            "Entre les seuils",
            "Seuil haut atteint",
        ],
        Template::NegativeStatus => [
            "Données manquantes",
            "Plafond dépassé",
            "",
            "Plafond respecté",
        ],
        _ => [
            "Données manquantes",
            "Seuil non atteint",
            "",
            "Seuil atteint",
        ],
    };
    let symbols = ["—", "!", "•", "✓"];
    let colors = [c.label, c.unfavorable, c.reference, c.favorable];
    let message = state_label(svg, state, words);
    let symbol = state_label(svg, state, symbols);
    let fill = state_label(svg, state, colors);
    write!(
        svg.xml,
        "<rect x='28' y='154' width='464' height='57' rx='12' fill='{}' fill-opacity='0.45'/>",
        c.track
    )
    .unwrap();
    svg.label("48", 191, 25, 700, &fill, "start", &symbol);
    svg.label("83", 191, 23, 600, c.ink, "start", &message);
}

fn state_label(svg: &mut Svg, state: usize, labels: [&str; 4]) -> String {
    let [missing, low, medium, high] = labels.map(dax::text);
    svg.slot(
        labels[state],
        format!("SWITCH(__State, 1, {low}, 2, {medium}, 3, {high}, {missing})"),
    )
}

fn rating(svg: &mut Svg, style: &Style<'_>, actual: &Measure) {
    let c = style.colors;
    let valid = actual
        .sample
        .is_some_and(|value| (0.0..=5.0).contains(&value));
    let a = &actual.dax;
    svg.define(
        "__Rating",
        &format!("IF({} && {a} >= 0 && {a} <= 5, {a})", actual.present()),
    );
    let message = svg.slot(
        if valid {
            "sur 5"
        } else {
            "Note attendue entre 0 et 5"
        },
        format!(
            "IF(ISBLANK(__Rating), {}, {})",
            dax::text("Note attendue entre 0 et 5"),
            dax::text("sur 5")
        ),
    );
    style.caption(svg, &message, 113, true);
    let star = "M22 0L28 14L44 16L32 27L35 43L22 35L9 43L12 27L0 16L16 14Z";
    for index in 0..5 {
        let offset = 28 + index * 58;
        let progress = if valid {
            (actual.value() - f64::from(index)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let width = svg.coord(
            progress * 44.0,
            format!("44 * MIN(1, MAX(0, COALESCE(__Rating, 0) - {index}))"),
        );
        write!(svg.xml, "<g transform='translate({offset} 151)'><defs><clipPath id='star{index}'><rect width='{width}' height='44'/></clipPath></defs><path d='{star}' fill='{}'/><path d='{star}' fill='{}' clip-path='url(#star{index})'/></g>", c.track, style.accent).unwrap();
    }
}
