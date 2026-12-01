use super::*;

mod charts;
mod dax;
mod goals;
mod indicators;
mod series;

struct Measure {
    sample: Option<f64>,
    dax: String,
}

impl Measure {
    fn value(&self) -> f64 {
        self.sample.unwrap_or_default()
    }

    fn present(&self) -> String {
        dax::not_blank(&self.dax)
    }
}

struct Export {
    variables: Vec<(String, String)>,
    slots: Vec<String>,
}

struct Svg {
    xml: String,
    export: Option<Export>,
    number: NumberFormat,
}

impl Svg {
    fn new(export: bool, number: NumberFormat) -> Self {
        Self {
            xml: String::new(),
            export: export.then(|| Export {
                variables: Vec::new(),
                slots: Vec::new(),
            }),
            number,
        }
    }

    fn define(&mut self, name: &str, expression: &str) {
        if let Some(export) = &mut self.export {
            debug_assert!(
                export.variables.iter().all(|(defined, _)| defined != name),
                "{name} defined twice"
            );
            export
                .variables
                .push((name.to_owned(), expression.to_owned()));
        }
    }

    fn slot(&mut self, preview: impl ToString, expression: String) -> String {
        if let Some(export) = &mut self.export {
            let index = export.slots.len();
            export.slots.push(expression);
            dax::slot_marker(index)
        } else {
            preview.to_string()
        }
    }

    fn literal(&mut self, measure: &Measure) -> String {
        self.slot(
            format_number(measure.sample, &self.number),
            dax::number(&measure.dax, &self.number),
        )
    }

    fn coord(&mut self, preview: f64, expression: impl AsRef<str>) -> String {
        self.slot(
            format!("{preview:.2}"),
            dax::format(expression.as_ref(), "0.00"),
        )
    }

    fn visible(&mut self, preview: bool, condition: impl AsRef<str>) -> String {
        self.slot(u8::from(preview), dax::visible(condition.as_ref()))
    }

    #[expect(clippy::too_many_arguments, reason = "mirrors the SVG text attributes")]
    fn label(
        &mut self,
        x: &str,
        y: u32,
        size: u32,
        weight: u32,
        fill: &str,
        align: &str,
        text: &str,
    ) {
        write!(
            self.xml,
            "<text x='{x}' y='{y}' fill='{fill}' font-size='{size}' font-weight='{weight}' text-anchor='{align}'>{text}</text>"
        )
        .unwrap();
    }

    fn dax(mut self) -> String {
        let export = self.export.take().expect("export mode");
        dax::measure(
            DAX_MEASURE_NAME,
            &export.variables,
            &export.slots,
            &self.xml,
        )
    }
}

fn percent_label(svg: &mut Svg, measure: &Measure, signed: bool) -> String {
    percent_label_with_blank(svg, measure, signed, "—")
}

fn percent_label_with_blank(svg: &mut Svg, measure: &Measure, signed: bool, blank: &str) -> String {
    svg.slot(
        measure.sample.map_or_else(
            || blank.to_owned(),
            |v| percent(v, signed, svg.number.separator),
        ),
        dax::percent(&measure.dax, signed, blank, svg.number.separator),
    )
}
fn derived(svg: &mut Svg, name: &str, sample: Option<f64>, expression: String) -> Measure {
    svg.define(name, &expression);
    Measure {
        sample: sample.filter(|value| value.is_finite()),
        dax: name.to_owned(),
    }
}

fn ratio(svg: &mut Svg, actual: &Measure, target: &Measure) -> Measure {
    derived(
        svg,
        "__Ratio",
        attainment(actual.sample, target.sample),
        format!(
            "IF({} > 0, DIVIDE({}, {}))",
            target.dax, actual.dax, target.dax
        ),
    )
}

fn bounded(value: &Measure, max: f64) -> String {
    format!("MIN({max}, MAX(0, COALESCE({}, 0)))", value.dax)
}

struct Style<'a> {
    colors: &'a Colors,
    accent: &'a str,
    config: &'a VisualConfig,
}

impl Style<'_> {
    fn title(&self, svg: &mut Svg) {
        let title = fit_title(&self.config.title, 438.0, 19.0);
        svg.label("28", 44, 19, 600, self.colors.label, "start", &title);
    }

    fn hero(&self, svg: &mut Svg, value: &str) {
        svg.label("28", 119, 58, 700, self.colors.ink, "start", value);
    }

    fn caption(&self, svg: &mut Svg, value: &str, y: u32, right: bool) {
        let (x, align) = if right {
            ("492", "end")
        } else {
            ("28", "start")
        };
        svg.label(x, y, 18, 400, self.colors.label, align, value);
    }
}

pub(super) fn render(
    config: &VisualConfig,
    samples: &[Option<f64>],
    bindings: Option<&[String]>,
    colors: &Colors,
) -> String {
    use Template::*;

    let mut svg = Svg::new(bindings.is_some(), config.number.clone());
    let series = config.template.is_series();
    let measures: Vec<_> = config
        .template
        .bindings()
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let mut dax = format!("__Measure{}", index + 1);
            if let Some(bindings) = bindings {
                let binding = bindings[index].trim();
                if series {
                    // A series evaluates its measure once per axis value, so
                    // the reference stays inline instead of becoming a VAR
                    // computed once in the outer filter context.
                    dax = binding.to_owned();
                } else {
                    svg.define(
                        &dax,
                        if binding.is_empty() {
                            "BLANK()"
                        } else {
                            binding
                        },
                    );
                }
            }
            Measure {
                sample: sample(samples, index),
                dax,
            }
        })
        .collect();
    let [r, g, b] = config.accent;
    let accent = format!("#{r:02x}{g:02x}{b:02x}");
    let style = Style {
        colors,
        accent: &accent,
        config,
    };
    let width = config.width.max(1);
    let height = config.height();
    write!(svg.xml, "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}' viewBox='0 0 {WIDTH} {HEIGHT}'><g font-family='Segoe UI,Arial,sans-serif'>").unwrap();
    card(&mut svg.xml, colors);
    if config.template != Ring {
        style.title(&mut svg);
    }

    match config.template.def().renderer {
        Renderer::Linear => goals::linear(&mut svg, &style, &measures),
        Renderer::Circular => goals::circular(&mut svg, &style, &measures),
        Renderer::Shares => charts::shares(&mut svg, &style, &measures),
        Renderer::Comparison => charts::comparison(&mut svg, &style, &measures),
        Renderer::Series => series::render(&mut svg, &style, &measures, samples),
        Renderer::Status => indicators::status(&mut svg, &style, &measures),
        Renderer::Metric => indicators::metric(&mut svg, &style, &measures),
    }
    svg.xml.push_str("</g></svg>");
    if bindings.is_some() {
        svg.dax()
    } else {
        svg.xml
    }
}
