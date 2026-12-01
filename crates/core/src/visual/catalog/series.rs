//! Series templates: one measure drawn along a date or number axis.
//!
//! The export iterates the axis with `ALLSELECTED`, so the visual follows the
//! active filters and slicers. The preview draws the example series with the
//! same geometry: every coordinate is written once as a Rust value for the
//! preview and as the matching DAX row expression for the export.

use super::*;

const INSUFFICIENT: &str = "Données insuffisantes";

/// One piece of SVG markup, as preview text and as a DAX string expression.
enum Part {
    Literal(String),
    /// A coordinate: two decimals in both forms.
    Number(f64, String),
    /// Already formatted preview text and a DAX expression returning text.
    Text(String, String),
}

fn literal(text: impl Into<String>) -> Part {
    Part::Literal(text.into())
}

fn number(value: f64, dax: impl Into<String>) -> Part {
    Part::Number(value, dax.into())
}

fn preview_text(parts: &[Part]) -> String {
    let mut text = String::new();
    for part in parts {
        match part {
            Part::Literal(literal) => text.push_str(literal),
            Part::Number(value, _) => write!(text, "{value:.2}").unwrap(),
            Part::Text(preview, _) => text.push_str(preview),
        }
    }
    text
}

fn dax_text_expression(parts: &[Part]) -> String {
    let pieces: Vec<String> = parts
        .iter()
        .map(|part| match part {
            Part::Literal(literal) => dax::text(literal),
            Part::Number(_, dax) => dax::format(dax, "0.00"),
            Part::Text(_, dax) => dax.clone(),
        })
        .collect();
    if pieces.is_empty() {
        "\"\"".to_owned()
    } else {
        pieces.join(" & ")
    }
}

/// One point of the example series, or the symbolic row of the export.
struct Point {
    index: f64,
    value: f64,
}

/// Value range of the example series. The DAX side reads `__Low`, `__Span`
/// and `__Peak`, defined from the same rules.
struct Geometry {
    count: usize,
    /// Range bounds and span, in units of `peak`.
    low: f64,
    span: f64,
    peak: f64,
}

impl Geometry {
    fn new(points: &[f64], with_zero: bool) -> Self {
        // The preview works on values divided by the largest magnitude so
        // that extreme samples cannot overflow the range. The ratios, and so
        // the coordinates, equal those of the unscaled DAX.
        let peak = points.iter().map(|value| value.abs()).fold(0.0, f64::max);
        let unit = if peak > 0.0 { peak } else { 1.0 };
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for &value in points {
            low = low.min(value / unit);
            high = high.max(value / unit);
        }
        if low.is_infinite() {
            (low, high) = (0.0, 0.0);
        }
        if with_zero {
            low = low.min(0.0);
            high = high.max(0.0);
        }
        Self {
            count: points.len(),
            low,
            span: high - low,
            peak,
        }
    }

    fn unit(&self) -> f64 {
        if self.peak > 0.0 { self.peak } else { 1.0 }
    }

    /// `DIVIDE(value - __Low, __Span, fallback)`.
    fn fraction(&self, value: f64, fallback: f64) -> f64 {
        if self.span > 0.0 {
            (value / self.unit() - self.low) / self.span
        } else {
            fallback
        }
    }

    fn count(&self) -> f64 {
        self.count as f64
    }

    /// Lines and dots spread from x 35 to 485.
    fn line_x(&self, point: &Point) -> Part {
        let steps = (self.count() - 1.0).max(0.0);
        let value = if steps > 0.0 {
            35.0 + 450.0 * point.index / steps
        } else {
            35.0
        };
        number(value, "35 + 450 * DIVIDE([@i], __Count - 1, 0)")
    }

    /// Lines use y 130 (high) to 193 (low); a flat series sits halfway.
    fn line_y(&self, point: &Point) -> Part {
        number(
            193.0 - 63.0 * self.fraction(point.value, 0.5),
            "193 - 63 * DIVIDE([@v] - __Low, __Span, 0.5)",
        )
    }

    fn band(&self) -> f64 {
        RAIL / self.count().max(1.0)
    }

    fn band_center(&self, point: &Point) -> f64 {
        LEFT + self.band() * (point.index + 0.5)
    }

    /// Left edge of a bar of `width` centered in its band.
    fn bar_left(&self, point: &Point, width: (f64, &str)) -> Part {
        number(
            self.band_center(point) - width.0 / 2.0,
            format!("28 + 464 / __Count * ([@i] + 0.5) - {} / 2", width.1),
        )
    }

    fn center(&self, point: &Point) -> Part {
        number(self.band_center(point), "28 + 464 / __Count * ([@i] + 0.5)")
    }

    /// Bars use y 128 (high) to 198 (low) on a scale that includes zero.
    fn bar_y(&self, value: f64) -> f64 {
        198.0 - 70.0 * self.fraction(value, 0.0)
    }

    fn zero(&self) -> Part {
        number(self.bar_y(0.0), "198 - 70 * DIVIDE(0 - __Low, __Span, 0)")
    }

    fn column_width(&self) -> (f64, &'static str) {
        (
            (self.band() * 0.6).min(42.0),
            "MIN(42, 464 / __Count * 0.6)",
        )
    }
}

/// Repeats `element` for every point, in axis order.
fn each(points: &[Point], separator: &str, element: impl Fn(&Point) -> Vec<Part>) -> Part {
    let preview = points
        .iter()
        .map(|point| preview_text(&element(point)))
        .collect::<Vec<_>>()
        .join(separator);
    let row = element(&Point {
        index: 0.0,
        value: 0.0,
    });
    let dax = format!(
        "CONCATENATEX(__Indexed, {}, {}, [@i], ASC)",
        dax_text_expression(&row),
        dax::text(separator)
    );
    Part::Text(preview, dax)
}

pub(super) fn render(
    svg: &mut Svg,
    style: &Style<'_>,
    measures: &[Measure],
    samples: &[Option<f64>],
) {
    use Template::*;

    let template = style.config.template;
    let c = style.colors;
    let accent = style.accent;
    let [value, axis] = measures else {
        unreachable!("series templates bind a value and an axis")
    };

    let points: Vec<f64> = {
        let present: Vec<f64> = samples
            .iter()
            .flatten()
            .copied()
            .filter(|value| value.is_finite())
            .collect();
        let skip = present.len().saturating_sub(SERIES_MAX_POINTS);
        present[skip..].to_vec()
    };
    let with_zero = matches!(template, Columns | Lollipop);
    let geometry = Geometry::new(&points, with_zero);

    let (measure, axis) = (&value.dax, &axis.dax);
    svg.define(
        "__Points",
        &format!(
            "TOPN({SERIES_MAX_POINTS}, FILTER(ADDCOLUMNS(ALLSELECTED({axis}), \"@v\", {measure}), NOT(ISBLANK([@v]))), {axis}, DESC)"
        ),
    );
    svg.define(
        "__Indexed",
        &format!(
            "ADDCOLUMNS(__Points, \"@i\", VAR __Here = {axis} RETURN COUNTROWS(FILTER(__Points, {axis} < __Here)))"
        ),
    );
    svg.define("__Count", "COUNTROWS(__Points)");
    svg.define(
        "__Last",
        &format!("MAXX(TOPN(1, __Points, {axis}, DESC), [@v])"),
    );
    if with_zero {
        svg.define("__Low", "MIN(0, MINX(__Points, [@v]))");
        svg.define("__High", "MAX(0, MAXX(__Points, [@v]))");
    } else {
        svg.define("__Low", "MINX(__Points, [@v])");
        svg.define("__High", "MAXX(__Points, [@v])");
    }
    svg.define("__Span", "__High - __Low");
    if template == HeatTiles {
        svg.define("__Peak", "MAXX(__Points, ABS([@v]))");
    }

    let last = Measure {
        sample: points.last().copied(),
        dax: "__Last".to_owned(),
    };
    let current = svg.literal(&last);
    svg.label("28", 108, 48, 700, c.ink, "start", &current);

    // The axis is a set of rows in the export; the preview numbers them.
    let rows: Vec<Point> = points
        .iter()
        .enumerate()
        .map(|(index, &value)| Point {
            index: index as f64,
            value,
        })
        .collect();
    let g = &geometry;
    let track = c.track;
    let mut body = Vec::new();
    match template {
        Sparkline | Area | DotTrend => {
            body.push(literal(format!(
                "<line x1='28' x2='492' y1='206' y2='206' stroke='{track}'/>"
            )));
            if template == Area {
                body.push(literal("<path d='M35 206L"));
                body.push(each(&rows, "L", |p| {
                    vec![g.line_x(p), literal(" "), g.line_y(p)]
                }));
                body.push(literal(format!(
                    "L485 206Z' fill='{accent}' fill-opacity='0.24'/>"
                )));
            }
            if template != DotTrend {
                body.push(literal("<polyline points='"));
                body.push(each(&rows, " ", |p| {
                    vec![g.line_x(p), literal(","), g.line_y(p)]
                }));
                body.push(literal(format!(
                    "' fill='none' stroke='{accent}' stroke-width='4' stroke-linejoin='round' stroke-linecap='round'/>"
                )));
            }
            let radius = if template == DotTrend { 8 } else { 4 };
            body.push(each(&rows, "", |p| {
                vec![
                    literal("<circle cx='"),
                    g.line_x(p),
                    literal("' cy='"),
                    g.line_y(p),
                    literal(format!("' r='{radius}' fill='{accent}'/>")),
                ]
            }));
        }
        Columns | Lollipop => {
            body.push(literal("<line x1='28' x2='492' y1='"));
            body.push(g.zero());
            body.push(literal("' y2='"));
            body.push(g.zero());
            body.push(literal(format!("' stroke='{track}'/>")));
            if template == Columns {
                let width = g.column_width();
                body.push(each(&rows, "", |p| {
                    let y = g.bar_y(p.value);
                    let zero = g.bar_y(0.0);
                    vec![
                        literal("<rect x='"),
                        g.bar_left(p, width),
                        literal("' y='"),
                        number(
                            y.min(zero),
                            "MIN(198 - 70 * DIVIDE([@v] - __Low, __Span, 0), 198 - 70 * DIVIDE(0 - __Low, __Span, 0))",
                        ),
                        literal("' width='"),
                        number(width.0, width.1),
                        literal("' height='"),
                        number(
                            (y - zero).abs(),
                            "ABS(70 * DIVIDE([@v], __Span, 0))",
                        ),
                        literal(format!("' rx='2' fill='{accent}'/>")),
                    ]
                }));
            } else {
                body.push(each(&rows, "", |p| {
                    let x = g.center(p);
                    let x_again = g.center(p);
                    vec![
                        literal("<line x1='"),
                        x,
                        literal("' x2='"),
                        x_again,
                        literal("' y1='"),
                        g.zero(),
                        literal("' y2='"),
                        number(
                            g.bar_y(p.value),
                            "198 - 70 * DIVIDE([@v] - __Low, __Span, 0)",
                        ),
                        literal(format!("' stroke='{accent}' stroke-width='3'/>")),
                    ]
                }));
                body.push(each(&rows, "", |p| {
                    vec![
                        literal("<circle cx='"),
                        g.center(p),
                        literal("' cy='"),
                        number(
                            g.bar_y(p.value),
                            "198 - 70 * DIVIDE([@v] - __Low, __Span, 0)",
                        ),
                        literal(format!("' r='7' fill='{accent}'/>")),
                    ]
                }));
            }
        }
        WinLoss => {
            body.push(literal(format!(
                "<line x1='28' x2='492' y1='163' y2='163' stroke='{track}'/>"
            )));
            let width = ((g.band() * 0.7).min(40.0), "MIN(40, 464 / __Count * 0.7)");
            let (unfavorable, reference) = (c.unfavorable, c.reference);
            body.push(each(&rows, "", |p| {
                let v = p.value;
                let fill = if v < 0.0 {
                    unfavorable
                } else if v == 0.0 {
                    reference
                } else {
                    accent
                };
                vec![
                    literal("<rect x='"),
                    g.bar_left(p, width),
                    literal("' y='"),
                    number(
                        if v > 0.0 {
                            130.0
                        } else if v < 0.0 {
                            163.0
                        } else {
                            161.0
                        },
                        "SWITCH(TRUE(), [@v] > 0, 130, [@v] < 0, 163, 161)",
                    ),
                    literal("' width='"),
                    number(width.0, width.1),
                    literal("' height='"),
                    number(if v == 0.0 { 4.0 } else { 33.0 }, "IF([@v] = 0, 4, 33)"),
                    literal("' rx='3' fill='"),
                    Part::Text(
                        fill.to_owned(),
                        format!(
                            "SWITCH(TRUE(), [@v] < 0, {}, [@v] = 0, {}, {})",
                            dax::text(unfavorable),
                            dax::text(reference),
                            dax::text(accent)
                        ),
                    ),
                    literal("'/>"),
                ]
            }));
        }
        HeatTiles => {
            let width = (
                (g.band() - 8.0).clamp(4.0, 98.0),
                "MAX(4, MIN(98, 464 / __Count - 8))",
            );
            body.push(each(&rows, "", |p| {
                let strength = if g.peak > 0.0 {
                    0.15 + 0.85 * p.value.abs() / g.peak
                } else {
                    0.15
                };
                vec![
                    literal("<rect x='"),
                    g.bar_left(p, width),
                    literal("' y='134' width='"),
                    number(width.0, width.1),
                    literal(format!(
                        "' height='30' rx='7' fill='{accent}' fill-opacity='"
                    )),
                    number(strength, "0.15 + 0.85 * DIVIDE(ABS([@v]), __Peak, 0)"),
                    literal("'/>"),
                ]
            }));
            // Values fit under the tiles up to six periods.
            let labels = each(&rows, "", |p| {
                vec![
                    literal("<text x='"),
                    g.center(p),
                    literal(format!(
                        "' y='190' fill='{}' font-size='16' font-weight='700' text-anchor='middle'>",
                        c.ink
                    )),
                    Part::Text(
                        format_number(Some(p.value), &style.config.number),
                        dax::number("[@v]", &style.config.number),
                    ),
                    literal("</text>"),
                ]
            });
            if let Part::Text(preview, dax) = labels {
                body.push(Part::Text(
                    if g.count <= 6 { preview } else { String::new() },
                    format!("IF(__Count <= 6, {dax}, \"\")"),
                ));
            }
        }
        _ => unreachable!("not a series template"),
    }

    // Fewer than two points cannot show a trend: say so instead of drawing
    // a broken chart.
    let message = format!(
        "<text x='28' y='170' fill='{}' font-size='18' font-weight='400' text-anchor='start'>{INSUFFICIENT}</text>",
        c.label
    );
    let chart_preview = if points.len() >= 2 {
        preview_text(&body)
    } else {
        message.clone()
    };
    let chart = svg.slot(
        chart_preview,
        format!(
            "IF(__Count < 2, {}, {})",
            dax::text(&message),
            dax_text_expression(&body)
        ),
    );
    svg.xml.push_str(&chart);

    let periods = if points.len() >= 2 {
        format!("{} périodes", points.len())
    } else {
        String::new()
    };
    let periods = svg.slot(
        periods,
        format!(
            "IF(__Count >= 2, __Count & {}, \"\")",
            dax::text(" périodes")
        ),
    );
    svg.label("28", 228, 16, 400, c.label, "start", &periods);
}
