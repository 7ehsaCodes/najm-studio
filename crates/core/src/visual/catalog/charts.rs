use super::*;

fn fold_dax(function: &str, values: impl IntoIterator<Item = String>) -> String {
    values
        .into_iter()
        .reduce(|a, b| format!("{function}({a}, {b})"))
        .expect("at least one measure")
}

struct Scale {
    low: f64,
    span: f64,
    values: Vec<Measure>,
}

impl Scale {
    fn new(svg: &mut Svg, measures: &[Measure], include_zero: bool) -> Self {
        let magnitude = measures.iter().map(|m| m.value().abs()).fold(0.0, f64::max);
        svg.define(
            "__Scale",
            &fold_dax(
                "MAX",
                measures
                    .iter()
                    .map(|m| format!("ABS(COALESCE({}, 0))", m.dax)),
            ),
        );
        let values: Vec<_> = measures
            .iter()
            .enumerate()
            .map(|(index, measure)| {
                derived(
                    svg,
                    &format!("__Scaled{}", index + 1),
                    measure.sample.map(|value| {
                        if magnitude == 0.0 {
                            0.0
                        } else {
                            value / magnitude
                        }
                    }),
                    format!(
                        "IF({}, DIVIDE({}, __Scale, 0))",
                        measure.present(),
                        measure.dax
                    ),
                )
            })
            .collect();
        let (mut low, mut high) = if include_zero {
            (0.0, 0.0)
        } else {
            (f64::INFINITY, f64::NEG_INFINITY)
        };
        for value in values.iter().filter_map(|m| m.sample) {
            low = low.min(value);
            high = high.max(value);
        }
        if low.is_infinite() {
            (low, high) = (0.0, 0.0);
        }
        for (function, name, missing) in [("MIN", "__Low", "2"), ("MAX", "__High", "-2")] {
            let mut operands: Vec<_> = values
                .iter()
                .map(|m| format!("COALESCE({}, {missing})", m.dax))
                .collect();
            if include_zero {
                operands.push("0".to_owned());
            }
            svg.define(name, &fold_dax(function, operands));
        }
        svg.define("__Span", "MAX(0, __High - __Low)");
        Self {
            low,
            span: high - low,
            values,
        }
    }

    fn fraction(&self, value: f64, fallback: f64) -> f64 {
        if self.span > 0.0 {
            (value - self.low) / self.span
        } else {
            fallback
        }
    }

    fn position(
        &self,
        svg: &mut Svg,
        value: &Measure,
        origin: f64,
        length: f64,
        fallback: f64,
    ) -> Measure {
        derived(
            svg,
            &format!("{}Position", value.dax),
            Some(origin + length * self.fraction(value.value(), fallback)),
            format!(
                "{origin} + ({length}) * DIVIDE(COALESCE({}, 0) - __Low, __Span, {fallback})",
                value.dax
            ),
        )
    }

    fn zero(&self, svg: &mut Svg, origin: f64, length: f64) -> Measure {
        derived(
            svg,
            "__Zero",
            Some(origin + length * self.fraction(0.0, 0.0)),
            format!("{origin} + ({length}) * DIVIDE(-__Low, __Span, 0)"),
        )
    }
}

pub(super) fn shares(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let c = style.colors;
    let colors = [style.accent, c.reference, c.marker];
    let donut = style.config.template == Template::DonutShare;
    let scale = measures.iter().map(|m| m.value()).fold(0.0, f64::max);
    svg.define(
        "__PartScale",
        &fold_dax(
            "MAX",
            measures
                .iter()
                .map(|m| format!("MAX(0, COALESCE({}, 0))", m.dax)),
        ),
    );
    let parts: Vec<_> = measures
        .iter()
        .enumerate()
        .map(|(index, measure)| {
            derived(
                svg,
                &format!("__Part{}", index + 1),
                Some(if scale > 0.0 {
                    measure.value().max(0.0) / scale
                } else {
                    0.0
                }),
                format!(
                    "DIVIDE(MAX(0, COALESCE({}, 0)), __PartScale, 0)",
                    measure.dax
                ),
            )
        })
        .collect();
    let total: f64 = parts.iter().map(Measure::value).sum();
    svg.define("__PartTotal", "__Part1 + __Part2 + __Part3");
    let length = std::f64::consts::TAU * 61.0;

    if donut {
        write!(
            svg.xml,
            "<circle cx='106' cy='143' r='61' fill='none' stroke='{}' stroke-width='20'/>",
            c.track
        )
        .unwrap();
    } else {
        write!(
            svg.xml,
            "<rect x='28' y='98' width='464' height='36' rx='5' fill='{}'/>",
            c.track
        )
        .unwrap();
    }
    let mut offset = 0.0;
    let mut offset_expression = "0".to_owned();
    for (index, (part, fill)) in parts.iter().zip(colors).enumerate() {
        let fraction = derived(
            svg,
            &format!("__Share{}", index + 1),
            (total > 0.0).then(|| part.value() / total),
            format!("DIVIDE({}, __PartTotal)", part.dax),
        );
        let label = percent_label(svg, &fraction, false);
        let portion = fraction.value();
        let d = &fraction.dax;
        let key = ["A", "B", "C"][index];
        if donut {
            let dash = svg.coord(length * portion, format!("{length:.4} * COALESCE({d}, 0)"));
            let start = svg.coord(
                -length * offset,
                format!("-{length:.4} * ({offset_expression})"),
            );
            write!(svg.xml, "<circle cx='106' cy='143' r='61' transform='rotate(-90 106 143)' fill='none' stroke='{fill}' stroke-width='20' stroke-dasharray='{dash} {length:.4}' stroke-dashoffset='{start}'/>").unwrap();
            let y = 100 + index as u32 * 42;
            write!(
                svg.xml,
                "<rect x='218' y='{}' width='13' height='13' rx='2' fill='{fill}'/>",
                y - 12
            )
            .unwrap();
            svg.label("242", y, 20, 600, c.ink, "start", &format!("Part {key}"));
            svg.label("492", y, 20, 600, c.ink, "end", &label);
        } else {
            let x = svg.coord(
                LEFT + RAIL * offset,
                format!("{LEFT} + {RAIL} * ({offset_expression})"),
            );
            let width = svg.coord(RAIL * portion, format!("{RAIL} * COALESCE({d}, 0)"));
            write!(
                svg.xml,
                "<rect x='{x}' y='98' width='{width}' height='36' fill='{fill}'/>"
            )
            .unwrap();
            let column = 28 + index * 158;
            write!(
                svg.xml,
                "<rect x='{column}' y='158' width='12' height='12' rx='2' fill='{fill}'/>"
            )
            .unwrap();
            svg.label(
                &(column + 20).to_string(),
                170,
                17,
                400,
                c.label,
                "start",
                &format!("Part {key}"),
            );
            svg.label(&column.to_string(), 211, 30, 700, c.ink, "start", &label);
        }
        offset += portion;
        offset_expression = format!("{offset_expression} + COALESCE({d}, 0)");
    }
}

pub(super) fn comparison(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    use Template::*;
    match style.config.template {
        Range => range(svg, style, measures),
        Ranking => ranking(svg, style, measures),
        Comparison | Dumbbell | Variance => pair(svg, style, measures),
        _ => unreachable!(),
    }
}

fn pair(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let template = style.config.template;
    let c = style.colors;
    let accent = style.accent;
    let a = svg.literal(&measures[0]);
    let b = svg.literal(&measures[1]);

    if template == Template::Variance {
        let delta = derived(
            svg,
            "__Delta",
            measures[0]
                .sample
                .zip(measures[1].sample)
                .map(|(a, b)| a - b),
            format!(
                "IF({} && {}, {} - {})",
                measures[0].present(),
                measures[1].present(),
                measures[0].dax,
                measures[1].dax
            ),
        );
        let label = svg.literal(&delta);
        style.hero(svg, &label);
        let scale = Scale::new(svg, measures, true);
        let fraction = if delta.sample.is_none() {
            0.0
        } else {
            (scale.values[0].value() - scale.values[1].value()) / 2.0
        };
        let direction = format!(
            "IF(ISBLANK(__Delta), 0, ({} - {}) / 2)",
            scale.values[0].dax, scale.values[1].dax
        );
        let start = svg.coord(
            260.0 + 232.0 * fraction.min(0.0),
            format!("260 + 232 * MIN(0, {direction})"),
        );
        let width = svg.coord(232.0 * fraction.abs(), format!("232 * ABS({direction})"));
        let fill = svg.slot(
            if delta.value() < 0.0 {
                c.unfavorable
            } else {
                accent
            },
            format!(
                "IF(__Delta < 0, {}, {})",
                dax::text(c.unfavorable),
                dax::text(accent)
            ),
        );
        write!(svg.xml, "<rect x='28' y='151' width='464' height='16' rx='8' fill='{}'/><rect x='{start}' y='151' width='{width}' height='16' fill='{fill}'/><line x1='260' x2='260' y1='146' y2='172' stroke='{}' stroke-width='2'/>", c.track, c.marker).unwrap();
        style.caption(svg, &format!("Réel {a}"), 211, false);
        style.caption(svg, &format!("Référence {b}"), 211, true);
        return;
    }

    let dumbbell = template == Template::Dumbbell;
    let scale = Scale::new(svg, measures, !dumbbell);
    let fallback = if dumbbell { 0.5 } else { 0.0 };
    let positions = [
        scale.position(svg, &scale.values[0], LEFT, RAIL, fallback),
        scale.position(svg, &scale.values[1], LEFT, RAIL, fallback),
    ];
    if dumbbell {
        let x1 = svg.coord(positions[0].value(), &positions[0].dax);
        let x2 = svg.coord(positions[1].value(), &positions[1].dax);
        let v1 = svg.visible(measures[0].sample.is_some(), measures[0].present());
        let v2 = svg.visible(measures[1].sample.is_some(), measures[1].present());
        let edge = svg.visible(
            measures.iter().all(|m| m.sample.is_some()),
            format!("{} && {}", measures[0].present(), measures[1].present()),
        );
        write!(svg.xml, "<line x1='28' x2='492' y1='147' y2='147' stroke='{}' stroke-width='4'/><line x1='{x1}' x2='{x2}' y1='147' y2='147' stroke='{}' stroke-width='7' opacity='{edge}'/><circle cx='{x2}' cy='147' r='10' fill='{}' opacity='{v2}'/><circle cx='{x1}' cy='147' r='11' fill='{accent}' opacity='{v1}'/>", c.track, c.reference, c.marker).unwrap();
        style.caption(svg, &format!("Avant {b}"), 212, false);
        style.caption(svg, &format!("Après {a}"), 212, true);
    } else {
        let zero = scale.zero(svg, LEFT, RAIL);
        for (index, (label, value, fill)) in [("Réel", a, accent), ("Référence", b, c.reference)]
            .into_iter()
            .enumerate()
        {
            let y = 98 + index as u32 * 71;
            let rail_y = y + 12;
            style.caption(svg, label, y, false);
            svg.label("492", y, 19, 700, c.ink, "end", &value);
            let position = &positions[index];
            let start = svg.coord(
                zero.value().min(position.value()),
                format!("MIN(__Zero, {})", position.dax),
            );
            let width = svg.coord(
                (zero.value() - position.value()).abs(),
                format!("ABS(__Zero - {})", position.dax),
            );
            write!(svg.xml, "<rect x='{LEFT}' y='{rail_y}' width='{RAIL}' height='10' rx='5' fill='{}'/><rect x='{start}' y='{rail_y}' width='{width}' height='10' rx='5' fill='{fill}'/>", c.track).unwrap();
        }
        let x = svg.coord(zero.value(), &zero.dax);
        let opacity = svg.visible(scale.low < 0.0, "__Low < 0");
        write!(
            svg.xml,
            "<line x1='{x}' x2='{x}' y1='104' y2='197' stroke='{}' opacity='{opacity}'/>",
            c.label
        )
        .unwrap();
    }
}

fn range(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let c = style.colors;
    let [value, low, high] = measures else {
        unreachable!()
    };
    let label = svg.literal(value);
    let low_label = svg.literal(low);
    let high_label = svg.literal(high);
    style.hero(svg, &label);
    let bounds = low
        .sample
        .zip(high.sample)
        .filter(|(low, high)| low <= high);
    let bounds_dax = format!(
        "{} && {} && {} <= {}",
        low.present(),
        high.present(),
        low.dax,
        high.dax
    );
    svg.define("__ValidRange", &bounds_dax);
    let point = value.sample.zip(bounds);
    let fraction = point.map_or(0.5, |(value, (low, high))| {
        let scale = low.abs().max(high.abs()).max(value.abs());
        let span = high / scale - low / scale;
        if span > 0.0 {
            ((value / scale - low / scale) / span).clamp(0.0, 1.0)
        } else {
            0.5
        }
    });
    let scale = Scale::new(svg, measures, false);
    let [a, l, h] = scale.values.as_slice() else {
        unreachable!()
    };
    let position = svg.coord(
        LEFT + RAIL * fraction,
        format!(
            "{LEFT} + {RAIL} * MIN(1, MAX(0, DIVIDE({} - {}, {} - {}, 0.5)))",
            a.dax, l.dax, h.dax, l.dax
        ),
    );
    let visible = svg.visible(
        point.is_some(),
        format!("{} && __ValidRange", value.present()),
    );
    let within = point.is_some_and(|(a, (l, h))| l <= a && a <= h);
    let in_dax = format!(
        "{} >= {} && {} <= {}",
        value.dax, low.dax, value.dax, high.dax
    );
    let fill = svg.slot(
        if within { c.favorable } else { c.unfavorable },
        format!(
            "IF({in_dax}, {}, {})",
            dax::text(c.favorable),
            dax::text(c.unfavorable)
        ),
    );
    let message = svg.slot(
        if point.is_none() {
            "Plage ou données invalides"
        } else if within {
            "Dans la plage"
        } else {
            "Hors plage"
        },
        format!(
            "SWITCH(TRUE(), NOT ({} && __ValidRange), {}, {in_dax}, {}, {})",
            value.present(),
            dax::text("Plage ou données invalides"),
            dax::text("Dans la plage"),
            dax::text("Hors plage")
        ),
    );
    write!(svg.xml, "<rect x='28' y='155' width='464' height='14' rx='7' fill='{}'/><circle cx='{position}' cy='162' r='11' fill='{fill}' opacity='{visible}'/>", c.track).unwrap();
    style.caption(svg, &message, 111, true);
    style.caption(svg, &format!("Min. {low_label}"), 209, false);
    style.caption(svg, &format!("Max. {high_label}"), 209, true);
}

fn ranking(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let c = style.colors;
    let scale = Scale::new(svg, measures, true);
    let zero = scale.zero(svg, 159.0, 223.0);
    for (index, (measure, point)) in measures.iter().zip(&scale.values).enumerate() {
        let mut rank = 0;
        let mut rank_expression = "0".to_owned();
        let a = &measure.dax;
        for (other, candidate) in measures
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
        {
            let op = if other < index { ">=" } else { ">" };
            let before = match (candidate.sample, measure.sample) {
                (Some(b), Some(a)) => b > a || (b == a && other < index),
                (Some(_), None) => true,
                (None, None) => other < index,
                (None, Some(_)) => false,
            };
            rank += u8::from(before);
            let b = &candidate.dax;
            let missing_tie = if other < index { "TRUE()" } else { "FALSE()" };
            rank_expression = format!(
                "{rank_expression} + IF(IF(ISBLANK({a}), {} || {missing_tie}, {} && {b} {op} {a}), 1, 0)",
                candidate.present(),
                candidate.present()
            );
        }
        let row = 84 + u32::from(rank) * 50;
        let y = svg.coord(f64::from(row), format!("84 + 50 * ({rank_expression})"));
        let position = scale.position(svg, point, 159.0, 223.0, 0.0);
        let start = svg.coord(
            position.value().min(zero.value()),
            format!("MIN(__Zero, {})", position.dax),
        );
        let width = svg.coord(
            (position.value() - zero.value()).abs(),
            format!("ABS(__Zero - {})", position.dax),
        );
        let label = svg.literal(measure);
        let name = style.config.template.bindings()[index].label;
        write!(svg.xml, "<g transform='translate(0 {y})'><rect x='159' y='5' width='223' height='8' rx='4' fill='{}'/><rect x='{start}' y='5' width='{width}' height='8' rx='4' fill='{}'/>", c.track, style.accent).unwrap();
        svg.label("28", 15, 19, 600, c.ink, "start", name);
        svg.label("492", 15, 19, 700, c.ink, "end", &label);
        svg.xml.push_str("</g>");
    }
}
