use super::*;

pub(super) fn linear(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    use Template::*;

    let template = style.config.template;
    let c = style.colors;
    let accent = style.accent;
    let [actual, target, ..] = measures else {
        unreachable!()
    };
    let ratio = ratio(svg, actual, target);
    let percent = percent_label(svg, &ratio, false);
    let actual_label = svg.literal(actual);
    let target = derived(
        svg,
        "__PositiveTarget",
        target.sample.filter(|value| *value > 0.0),
        format!("IF({0} > 0, {0})", target.dax),
    );
    let target_label = svg.literal(&target);
    let raw = ratio.value();
    let clipped = bounded(&ratio, 1.0);

    match template {
        Progress | Waffle | StepProgress => style.hero(svg, &percent),
        Ratio => {
            style.hero(svg, &actual_label);
            svg.label(
                "492",
                113,
                36,
                600,
                c.label,
                "end",
                &format!("/ {target_label}"),
            );
        }
        Kpi => svg.label("28", 121, 62, 700, c.ink, "start", &actual_label),
        _ => style.hero(svg, &actual_label),
    }

    if template == Kpi {
        indicators::trend(svg, style, &measures[2], "492", 143, 21, false);
    }

    match template {
        Waffle | StepProgress => {
            let count = if template == Waffle { 20 } else { 10 };
            let (step, width, height) = if template == Waffle {
                (47, 41, 15)
            } else {
                (47, 41, 24)
            };
            for index in 0..count {
                let x = 28 + (index % 10) * step;
                let y = 139 + (index / 10) * 22;
                let fill =
                    ((raw.clamp(0.0, 1.0) * f64::from(count)) - f64::from(index)).clamp(0.0, 1.0);
                let width_filled = svg.coord(
                    fill * f64::from(width),
                    format!("{width} * MIN(1, MAX(0, {clipped} * {count} - {index}))"),
                );
                write!(svg.xml, "<rect x='{x}' y='{y}' width='{width}' height='{height}' rx='4' fill='{}'/><rect x='{x}' y='{y}' width='{width_filled}' height='{height}' rx='4' fill='{accent}'/>", c.track).unwrap();
            }
        }
        _ => {
            let (y, height, radius) = match template {
                Kpi => (158, 8, 4),
                TargetValue | Bullet => (153, 12, 6),
                Ratio => (160, 4, 2),
                _ => (153, 18, 9),
            };
            let target_position = if matches!(template, Kpi | TargetValue | Bullet) {
                TARGET_POSITION
            } else {
                1.0
            };
            let width = svg.coord(
                (raw.clamp(0.0, 1.0 / target_position) * (RAIL * target_position)).min(RAIL),
                // One decimal keeps the exported DAX readable (371.2, not
                // the binary float 371.20000000000005).
                format!(
                    "{:.1} * {}",
                    RAIL * target_position,
                    bounded(&ratio, 1.0 / target_position)
                ),
            );
            write!(svg.xml, "<rect x='{LEFT}' y='{y}' width='{RAIL}' height='{height}' rx='{radius}' fill='{}'/><rect x='{LEFT}' y='{y}' width='{width}' height='{height}' rx='{radius}' fill='{accent}'/>", c.track).unwrap();
            if target_position < 1.0 {
                let x = LEFT + RAIL * target_position;
                let opacity = svg.visible(target.sample.is_some(), target.present());
                write!(svg.xml, "<line x1='{x:.2}' y1='146' x2='{x:.2}' y2='172' stroke='{}' stroke-width='2' opacity='{opacity}'/>", c.marker).unwrap();
            }
            if template == Bullet {
                let threshold = &measures[2];
                let value = attainment(threshold.sample, target.sample);
                let x = svg.coord(
                    LEFT + RAIL
                        * target_position
                        * value.unwrap_or_default().clamp(0.0, 1.0 / target_position),
                    format!(
                        "{LEFT} + MIN({RAIL}, MAX(0, DIVIDE({}, {}, 0)) * {:.1})",
                        threshold.dax,
                        target.dax,
                        RAIL * target_position
                    ),
                );
                let opacity = svg.visible(
                    value.is_some(),
                    format!("{} && {}", threshold.present(), target.present()),
                );
                let threshold_label = svg.literal(threshold);
                write!(svg.xml, "<line x1='{x}' y1='147' x2='{x}' y2='172' stroke='{}' stroke-width='2' stroke-dasharray='3 2' opacity='{opacity}'/>", c.reference).unwrap();
                style.caption(svg, &format!("Seuil {threshold_label}"), 212, false);
            }
        }
    }
    if template != Bullet {
        let caption = match template {
            Progress | Waffle | StepProgress => format!("{actual_label} réalisés"),
            _ => format!("{percent} atteint"),
        };
        style.caption(svg, &caption, 212, false);
    }
    if template != Ratio {
        style.caption(svg, &format!("Objectif {target_label}"), 212, true);
    }
}

pub(super) fn circular(svg: &mut Svg, style: &Style<'_>, measures: &[Measure]) {
    let [actual, target] = measures else {
        unreachable!()
    };
    let c = style.colors;
    let accent = style.accent;
    let ratio = ratio(svg, actual, target);
    let attained = percent_label(svg, &ratio, false);
    let actual_label = svg.literal(actual);
    let target = derived(
        svg,
        "__PositiveTarget",
        target.sample.filter(|value| *value > 0.0),
        format!("IF({0} > 0, {0})", target.dax),
    );
    let target_label = svg.literal(&target);
    let ring = style.config.template == Template::Ring;
    let length = if ring {
        RING_LENGTH
    } else {
        std::f64::consts::PI * 76.0
    };
    let arc = svg.coord(
        ratio.value().clamp(0.0, 1.0) * length,
        format!("{length:.4} * {}", bounded(&ratio, 1.0)),
    );
    let visible = svg.visible(ratio.value() > 0.0, format!("{} > 0", ratio.dax));

    if ring {
        write!(svg.xml, "<circle cx='116' cy='123' r='{RING_RADIUS}' fill='none' stroke='{}' stroke-width='11'/><circle cx='116' cy='123' r='{RING_RADIUS}' transform='rotate(-90 116 123)' fill='none' stroke='{accent}' stroke-width='11' stroke-linecap='round' stroke-dasharray='{arc} {length:.4}' opacity='{visible}'/>", c.track).unwrap();
        let size = svg.slot(
            if ratio.value().abs() >= 10_000.0 {
                "17"
            } else {
                "26"
            },
            format!(r#"IF(ABS({}) >= 10000, "17", "26")"#, ratio.dax),
        );
        write!(svg.xml, "<text x='116' y='133' text-anchor='middle' fill='{}' font-size='{size}' font-weight='700'>{attained}</text>", c.ink).unwrap();
        let title = fit_title(&style.config.title, 240.0, 19.0);
        svg.label("221", 88, 19, 600, c.label, "start", &title);
        svg.label("221", 140, 39, 700, c.ink, "start", &actual_label);
        svg.label(
            "221",
            174,
            18,
            400,
            c.label,
            "start",
            &format!("Objectif {target_label}"),
        );
    } else {
        let path = "M56 174 A76 76 0 0 1 208 174";
        write!(svg.xml, "<path d='{path}' fill='none' stroke='{}' stroke-width='14' stroke-linecap='round'/><path d='{path}' fill='none' stroke='{accent}' stroke-width='14' stroke-linecap='round' stroke-dasharray='{arc} {length:.4}' opacity='{visible}'/>", c.track).unwrap();
        svg.label("132", 170, 24, 700, c.ink, "middle", &attained);
        svg.label("270", 143, 42, 700, c.ink, "start", &actual_label);
        svg.label(
            "270",
            179,
            18,
            400,
            c.label,
            "start",
            &format!("Objectif {target_label}"),
        );
    }
}
