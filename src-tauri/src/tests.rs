use pbis_core::{deneb, period, visual};
use serde_json::{Value, json};
use tauri::{
    WebviewWindow, WebviewWindowBuilder,
    ipc::{CallbackFn, InvokeBody},
    test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets},
    webview::InvokeRequest,
};

fn invoke(window: &WebviewWindow<MockRuntime>, command: &str, args: Value) -> Result<Value, Value> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: if cfg!(windows) {
                "http://tauri.localhost"
            } else {
                "tauri://localhost"
            }
            .parse()
            .unwrap(),
            body: InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        },
    )
    .map(|result| result.deserialize::<Value>().unwrap())
}

fn with_window(test: impl FnOnce(&WebviewWindow<MockRuntime>)) {
    let app = super::desktop(mock_builder())
        .build(mock_context(noop_assets()))
        .unwrap();
    let window = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    test(&window);
}

#[test]
fn catalogue_and_all_svg_templates_match_the_core() {
    with_window(|window| {
        let catalogue = invoke(window, "studio_catalogue", json!({})).unwrap();
        assert_eq!(catalogue["version"], 1);
        assert_eq!(catalogue["maxPeriodDays"], period::MAX_DAYS);
        assert_eq!(catalogue["maxSeriesPoints"], visual::SERIES_MAX_POINTS);
        let entries = catalogue["svg"].as_array().unwrap();
        assert_eq!(entries.len(), 30);
        let mut ids = std::collections::HashSet::new();
        for (entry, definition) in entries.iter().zip(visual::REGISTRY.iter()) {
            assert!(ids.insert(entry["id"].as_str().unwrap()));
            assert_eq!(entry["name"], definition.name);
            assert_eq!(entry["title"], definition.default_title);
            let mut config = visual::VisualConfig::new(definition.template);
            config.surface = visual::Surface::Dark;
            let settings = json!({ "template": entry["id"], "drawing": { "surface": "dark" } });
            let samples = visual::default_samples(definition.template);
            let preview = invoke(
                window,
                "studio_svg_preview",
                json!({
                    "settings": settings,
                    "samples": entry["samples"],
                }),
            )
            .unwrap();
            assert_eq!(preview["width"], config.width);
            assert_eq!(preview["height"], config.height());
            assert_eq!(preview["svg"], visual::preview(&config, &samples));
            let bindings: Vec<String> = definition
                .bindings
                .iter()
                .map(|binding| binding.default_measure.to_owned())
                .collect();
            let args = json!({ "settings": settings, "bindings": bindings });
            assert!(invoke(window, "studio_svg_validate", args.clone()).is_ok());
            assert_eq!(
                invoke(window, "studio_export_dax", args).unwrap(),
                crate::engine::signed(visual::export_dax(&config, &bindings).unwrap()),
            );
        }
    });
}

#[test]
fn svg_inputs_keep_accents_and_blanks_and_reject_invalid_fields() {
    with_window(|window| {
        let settings = json!({
            "template": "kpi",
            "drawing": { "title": "Crédit & qualité", "accent": [232, 181, 71], "surface": "dark" },
            "width": 320,
            "trendDirection": "lowerIsBetter",
            "trendIcon": "dot",
            "number": { "separator": "comma", "scaling": "compact", "decimals": 2, "prefix": "", "suffix": " €" },
            "signed": true,
        });
        let preview = invoke(
            window,
            "studio_svg_preview",
            json!({
                "settings": settings, "samples": [null, 0, -0.12],
            }),
        )
        .unwrap();
        assert_eq!(preview["width"], 320);
        let svg = preview["svg"].as_str().unwrap();
        assert!(svg.contains("Crédit &amp; qualité"));
        assert!(svg.contains("#e8b547"));
        let bindings = json!(["'Équipe O''Brien'[Travail traité]", "[Objectif]", ""]);
        let dax = invoke(
            window,
            "studio_export_dax",
            json!({ "settings": settings, "bindings": bindings }),
        )
        .unwrap();
        assert!(
            dax.as_str()
                .unwrap()
                .contains("'Équipe O''Brien'[Travail traité]")
        );
        let error = invoke(
            window,
            "studio_export_dax",
            json!({
                "settings": settings, "bindings": ["Mesure sans crochets", "[Objectif]", ""],
            }),
        )
        .unwrap_err();
        assert_eq!(error["kind"], "field");
        assert_eq!(error["field"], "Valeur");
        for (settings, samples, field) in [
            (json!({"template": "absent"}), json!([]), "template"),
            (
                json!({"template": "kpi", "width": 9000}),
                json!([0, 0, 0]),
                "width",
            ),
            (
                json!({"template": "sparkline"}),
                json!(vec![0; 25]),
                "samples",
            ),
            (
                json!({"template": "kpi", "drawing": {"title": "é".repeat(513)}}),
                json!([0, 0, 0]),
                "title",
            ),
        ] {
            let error = invoke(
                window,
                "studio_svg_preview",
                json!({
                    "settings": settings, "samples": samples,
                }),
            )
            .unwrap_err();
            assert_eq!(error["field"], field);
        }
        let series = invoke(
            window,
            "studio_svg_preview",
            json!({
                "settings": {"template": "sparkline"}, "samples": vec![Some(0.0); 24],
            }),
        )
        .unwrap();
        assert!(series["svg"].as_str().unwrap().ends_with("</svg>"));
    });
}

#[test]
fn svg_inspection_uses_the_same_checks_and_only_draws_requested_cases() {
    with_window(|window| {
        let settings = json!({
            "template": "kpi",
            "drawing": {"title": "Évaluation de l’activité de toutes les équipes, de tous les services et de toutes les régions", "accent": [250, 250, 250]}
        });
        let mut args = json!({
            "settings": settings, "samples":[null, 0, -0.1],
            "bindings": ["[Ventes]", "[Objectif]", ""], "cases": false
        });
        let checks = invoke(window, "studio_inspect_svg", args.clone()).unwrap();
        assert!(checks["cases"].as_array().unwrap().is_empty());
        let warnings = checks["warnings"].as_array().unwrap();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.as_str().unwrap().contains("titre est coupé"))
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.as_str().unwrap().contains("accent"))
        );
        args["cases"] = json!(true);
        let detailed = invoke(window, "studio_inspect_svg", args).unwrap();
        assert_eq!(detailed["warnings"], checks["warnings"]);
        let cases = detailed["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 5);
        assert!(cases.iter().any(|case| case["label"] == "Valeurs vides"));
        assert!(cases.iter().all(|case| {
            case["preview"]["svg"]
                .as_str()
                .unwrap()
                .starts_with("<svg ")
        }));
    });
}

#[test]
fn deneb_catalogue_previews_and_exports_match_the_core() {
    with_window(|window| {
        let catalogue = invoke(window, "studio_catalogue", json!({})).unwrap();
        let entries = catalogue["deneb"].as_array().unwrap();
        assert_eq!(entries.len(), 10);
        let info = deneb::TemplateInfo {
            uuid: "00000000-0000-4000-8000-000000000001".into(),
            generated: "2026-11-28T00:00:00.000Z".into(),
        };
        let metadata = json!({"uuid": info.uuid, "generated": info.generated});
        let mut ids = std::collections::HashSet::new();
        for (entry, definition) in entries.iter().zip(deneb::CHARTS.iter()) {
            assert!(ids.insert(entry["id"].as_str().unwrap()));
            assert_eq!(
                entry["roles"].as_array().unwrap().len(),
                definition.roles.len()
            );
            let chart = deneb::Chart::new(definition.kind);
            let settings = json!({"template": entry["id"]});
            let rows = deneb::parse_rows(definition.kind, definition.sample).unwrap();
            assert_eq!(
                invoke(
                    window,
                    "studio_deneb_preview",
                    json!({"settings": settings, "rows": entry["rows"]})
                )
                .unwrap(),
                chart.preview_svg(&rows),
            );
            let export = invoke(
                window,
                "studio_export_deneb",
                json!({"settings": settings, "metadata": metadata}),
            )
            .unwrap();
            assert_eq!(export, chart.template_json(&info));
            assert!(serde_json::from_str::<Value>(export.as_str().unwrap()).is_ok());
        }
        let settings = json!({"template": "ranking"});
        let valid = "Équipe ZZ ; 42,5";
        let preview = invoke(
            window,
            "studio_deneb_preview",
            json!({
                "settings": settings, "rows": valid,
            }),
        )
        .unwrap();
        assert!(preview.as_str().unwrap().contains("Équipe ZZ"));
        let error = invoke(
            window,
            "studio_deneb_preview",
            json!({
                "settings": settings, "rows": format!("{valid}\nÉquipe A ; invalide"),
            }),
        )
        .unwrap_err();
        assert_eq!(error["line"], 2);
        let export = invoke(
            window,
            "studio_export_deneb",
            json!({"settings": settings, "metadata": metadata}),
        )
        .unwrap();
        assert!(!export.as_str().unwrap().contains("Équipe ZZ"));
        let error = invoke(
            window,
            "studio_deneb_preview",
            json!({
                "settings": settings, "rows": format!("{valid}\n").repeat(501),
            }),
        )
        .unwrap_err();
        assert_eq!(error["field"], "rows");
    });
}

#[test]
fn periods_link_dates_in_the_same_table_and_handle_january() {
    with_window(|window| {
        let settings = json!({
            "dateColumn": "'Calendrier'[Date]",
            "workingDayColumn": "Calendrier[Jour ouvré]",
            "measure": "[Échanges clôturés]",
            "days": 23,
            "name": "Échanges",
        });
        let export = invoke(
            window,
            "studio_export_periods",
            json!({"settings": settings}),
        )
        .unwrap();
        assert_eq!(export["names"][0], "Échanges · 23 j. ouvrés");
        assert_eq!(export["measures"].as_array().unwrap().len(), 3);
        for measure in export["measures"].as_array().unwrap() {
            let mut lines = measure.as_str().unwrap().lines();
            assert!(lines.next().unwrap().ends_with(" ="));
            assert_eq!(lines.next().unwrap(), crate::engine::SIGNATURE);
        }
        assert!(
            export["measures"][0]
                .as_str()
                .unwrap()
                .contains("[Échanges clôturés]")
        );
        let preview = invoke(
            window,
            "studio_periods_preview",
            json!({
                "example": {"year": 2026, "month": 1}, "days": 23,
            }),
        )
        .unwrap();
        assert_eq!(preview["reference"][0]["year"], 2025);
        assert_eq!(preview["reference"][0]["month"], 12);
        assert_eq!(
            preview["current"].as_array().unwrap().len(),
            preview["reference"].as_array().unwrap().len()
        );
        let mut wrong_table = settings;
        wrong_table["workingDayColumn"] = json!("Autre[Jour ouvré]");
        let error = invoke(
            window,
            "studio_export_periods",
            json!({"settings": wrong_table}),
        )
        .unwrap_err();
        assert_eq!(error["field"], "Jour ouvré");
        let error = invoke(
            window,
            "studio_periods_preview",
            json!({
                "example": {"year": 2026, "month": 13}, "days": 10,
            }),
        )
        .unwrap_err();
        assert_eq!(error["field"], "month");
    });
}
