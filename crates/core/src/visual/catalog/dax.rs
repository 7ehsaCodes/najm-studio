//! DAX syntax for exported measures.
//!
//! Every DAX construct the export writes comes from this module: string
//! literals for the Image URL, number and percent formatting, visibility
//! flags, and the measure layout (`VAR` lines, then `RETURN` and the SVG).
//! Drawing code composes these functions instead of writing DAX syntax, so a
//! formatting rule changes in one place.

use std::fmt::Write as _;

use crate::visual::{DecimalSeparator, Decimals, MAX_DECIMALS, NumberFormat, Scaling};

/// A DAX string literal for the SVG data URI. Unreserved characters stay as
/// they are; everything else is percent-encoded, including `"`, `#`, `%` and
/// non-ASCII text, so the literal never needs DAX escaping.
pub(super) fn text(literal: &str) -> String {
    let mut quoted = String::with_capacity(literal.len() + 2);
    quoted.push('"');
    for byte in literal.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'\''
            | b'/'
            | b'='
            | b':'
            | b'.'
            | b'_'
            | b'-'
            | b'~' => quoted.push(char::from(byte)),
            _ => write!(quoted, "%{byte:02X}").unwrap(),
        }
    }
    quoted.push('"');
    quoted
}

/// `FORMAT` with the invariant `en-US` locale, so SVG coordinates and
/// numbers never take a decimal comma from the Power BI file's locale.
pub(super) fn format(expression: &str, pattern: &str) -> String {
    format!("FORMAT({expression}, \"{pattern}\", \"en-US\")")
}

/// `NOT(ISBLANK(expression))`.
pub(super) fn not_blank(expression: &str) -> String {
    format!("NOT(ISBLANK({expression}))")
}

/// `"1"` when the condition holds, else `"0"`: an SVG opacity flag.
pub(super) fn visible(condition: &str) -> String {
    format!(r#"IF({condition}, "1", "0")"#)
}

/// `FORMAT` pattern with `decimals` digits, grouped by thousands or not.
fn pattern(decimals: usize, grouped: bool) -> String {
    let integer = if grouped { "#,0" } else { "0" };
    if decimals == 0 {
        integer.to_owned()
    } else {
        format!("{integer}.{}", "0".repeat(decimals))
    }
}

/// Turns invariant `FORMAT` output into the visual's notation: thousands
/// commas become narrow no-break spaces, then the decimal point becomes a
/// comma when asked.
fn localize(formatted: String, grouped: bool, separator: DecimalSeparator) -> String {
    let grouped = if grouped {
        format!("SUBSTITUTE({formatted}, \",\", {})", text("\u{202F}"))
    } else {
        formatted
    };
    match separator {
        DecimalSeparator::Comma => format!("SUBSTITUTE({grouped}, \".\", \",\")"),
        DecimalSeparator::Point => grouped,
    }
}

/// A measure value as encoded text: `—` when blank, otherwise the number
/// with its unit, decimals, decimal mark, prefix and suffix. Mirrors
/// `format_number` used by the preview.
pub(super) fn number(expression: &str, number_format: &NumberFormat) -> String {
    let fixed = match number_format.decimals {
        Decimals::Auto => None,
        Decimals::Fixed(count) => Some(usize::from(count.min(MAX_DECIMALS))),
    };
    let separator = number_format.separator;
    let full = number_format.scaling == Scaling::Full;
    let wrap = |value: String| {
        let mut parts = Vec::new();
        if !number_format.prefix.is_empty() {
            parts.push(text(&number_format.prefix));
        }
        parts.push(value);
        if !number_format.suffix.is_empty() {
            parts.push(text(&number_format.suffix));
        }
        parts.join(" & ")
    };
    if number_format.scaling == Scaling::Duration {
        return duration(expression, separator, &wrap);
    }
    let mut cases = vec![
        format!("ISBLANK({expression}), {}", text("—")),
        format!(
            "ABS({expression}) >= 1000000000000, {}",
            wrap(localize(format(expression, "0.00E-0"), false, separator))
        ),
    ];
    if !full {
        for (divisor, unit) in [("1000000000", " Md"), ("1000000", " M"), ("1000", " k")] {
            let scaled = localize(
                format(
                    &format!("DIVIDE({expression}, {divisor})"),
                    &pattern(fixed.unwrap_or(1), false),
                ),
                false,
                separator,
            );
            cases.push(format!(
                "ABS({expression}) >= {divisor}, {}",
                wrap(format!("{scaled} & {}", text(unit)))
            ));
        }
    }
    let plain = |decimals: usize| {
        wrap(localize(
            format(expression, &pattern(decimals, full)),
            full,
            separator,
        ))
    };
    let otherwise = match fixed {
        Some(decimals) => plain(decimals),
        None => {
            cases.push(format!("{expression} = TRUNC({expression}), {}", plain(0)));
            plain(2)
        }
    };
    format!("SWITCH(TRUE(), {}, {otherwise})", cases.join(", "))
}

/// A number of seconds as encoded duration text: `48 s`, `4 min 48`,
/// `1 h 12`, then days with one decimal. Mirrors `duration_text`.
fn duration(
    expression: &str,
    separator: DecimalSeparator,
    wrap: &dyn Fn(String) -> String,
) -> String {
    let rounded = format!("ROUND({expression}, 0)");
    let two = |value: String| format(&value, "00");
    let cases = [
        format!("ISBLANK({expression}), {}", text("—")),
        format!(
            "ABS({rounded}) < 60, {}",
            wrap(format!("{} & {}", format(&rounded, "0"), text(" s")))
        ),
        format!(
            "ABS({rounded}) < 3600, {}",
            wrap(format!(
                "TRUNC({rounded} / 60) & {} & {}",
                text(" min "),
                two(format!("MOD(ABS({rounded}), 60)"))
            ))
        ),
        format!(
            "ABS({rounded}) < 86400, {}",
            wrap(format!(
                "TRUNC({rounded} / 3600) & {} & {}",
                text(" h "),
                two(format!("TRUNC(MOD(ABS({rounded}), 3600) / 60)"))
            ))
        ),
    ];
    let days = localize(
        format(&format!("{rounded} / 86400"), "0.0"),
        false,
        separator,
    );
    format!(
        "SWITCH(TRUE(), {}, {})",
        cases.join(", "),
        wrap(format!("{days} & {}", text(" j")))
    )
}

/// A ratio as encoded percent text, `blank` when missing. Mirrors `percent`
/// used by the preview. DAX percent formats multiply after choosing the
/// display format, so large ratios use a scientific form instead.
pub(super) fn percent(
    value: &str,
    signed: bool,
    blank: &str,
    separator: DecimalSeparator,
) -> String {
    let format_pattern = if signed { "+0.0%;-0.0%;0.0%" } else { "0%" };
    let sign = if signed {
        format!("IF({value} > 0, {}, \"\") & ", text("+"))
    } else {
        String::new()
    };
    format!(
        "SWITCH(TRUE(), ISBLANK({value}), {blank}, ABS({value}) > 1E306, {sign}{scientific} & {times}, ABS({value}) >= 10000, {sign}{large} & {percent_sign}, SUBSTITUTE(SUBSTITUTE({normal}, \"%\", {percent_sign}), \"+\", {plus}))",
        blank = text(blank),
        scientific = localize(format(value, "0.00E-0"), false, separator),
        times = text(" ×"),
        large = localize(
            format(&format!("{value} * 100"), "0.00E-0"),
            false,
            separator
        ),
        percent_sign = text(" %"),
        normal = localize(format(value, format_pattern), false, separator),
        plus = text("+"),
    )
}

/// Marks a dynamic part inside SVG text. The markers are control
/// characters, which the XML text escaper never lets through.
pub(super) fn slot_marker(index: usize) -> String {
    format!("\u{1}{index}\u{2}")
}

/// Lays out a measure: named variables, one variable per dynamic SVG part,
/// then `RETURN` and the data URI built from literal SVG and those parts.
pub(super) fn measure(
    name: &str,
    variables: &[(String, String)],
    slots: &[String],
    svg_with_markers: &str,
) -> String {
    let mut output = format!("{name} =\n");
    for (variable, expression) in variables {
        writeln!(output, "VAR {variable} = {expression}").unwrap();
    }
    let mut body = String::from("RETURN\n    \"data:image/svg+xml,\"");
    let mut defined = vec![false; slots.len()];
    let mut tail = svg_with_markers;
    while let Some((literal, remainder)) = tail.split_once('\u{1}') {
        let (number, rest) = remainder.split_once('\u{2}').expect("closed SVG slot");
        let index = number.parse::<usize>().expect("numbered SVG slot");
        let variable = format!("__Svg{index}");
        if !defined[index] {
            writeln!(output, "VAR {variable} = {}", slots[index]).unwrap();
            defined[index] = true;
        }
        if !literal.is_empty() {
            write!(body, "\n        & {}", text(literal)).unwrap();
        }
        write!(body, "\n        & {variable}").unwrap();
        tail = rest;
    }
    if !tail.is_empty() {
        write!(body, "\n        & {}", text(tail)).unwrap();
    }
    output.push_str(&body);
    output.push('\n');
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_keeps_unreserved_characters_and_encodes_the_rest() {
        assert_eq!(text("a-Z_0.9~'/=:"), "\"a-Z_0.9~'/=:\"");
        assert_eq!(text("<\"#%& é>"), "\"%3C%22%23%25%26%20%C3%A9%3E\"");
        assert_eq!(text(" %"), "\"%20%25\"");
    }

    #[test]
    fn formats_use_the_invariant_locale() {
        assert_eq!(
            format("[Ventes]", "0.0"),
            "FORMAT([Ventes], \"0.0\", \"en-US\")"
        );
        let french = NumberFormat::default();
        assert!(
            number("[Ventes]", &french)
                .starts_with("SWITCH(TRUE(), ISBLANK([Ventes]), \"%E2%80%94\"")
        );
        assert!(number("[Ventes]", &french).contains("& \"%20k\""));
        assert!(
            percent("__Ratio", true, "—", DecimalSeparator::Comma)
                .contains("IF(__Ratio > 0, \"%2B\", \"\") & ")
        );
    }

    #[test]
    fn measure_defines_each_slot_once_in_order() {
        let variables = vec![("__Base".to_owned(), "[Ventes]".to_owned())];
        let slots = vec!["\"1\"".to_owned(), "\"2\"".to_owned()];
        let svg = format!(
            "<a>{}</a><b>{}</b>{}",
            slot_marker(0),
            slot_marker(1),
            slot_marker(0)
        );
        let dax = measure("Visuel SVG", &variables, &slots, &svg);
        assert_eq!(
            dax,
            "Visuel SVG =\nVAR __Base = [Ventes]\nVAR __Svg0 = \"1\"\nVAR __Svg1 = \"2\"\nRETURN\n    \"data:image/svg+xml,\"\n        & \"%3Ca%3E\"\n        & __Svg0\n        & \"%3C/a%3E%3Cb%3E\"\n        & __Svg1\n        & \"%3C/b%3E\"\n        & __Svg0\n"
        );
    }
}
