mod engine;
mod files;
mod setup;

use engine::{
    Catalogue, DenebMetadata, DenebSettings, ExampleMonth, PeriodExamples, PeriodExport,
    PeriodSettings, StudioError, SvgInspection, SvgPreview, SvgSettings,
};
use tauri::Manager;

async fn render<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, StudioError> + Send + 'static,
) -> Result<T, StudioError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| StudioError::Unavailable {
            message: "Le calcul a été interrompu. Réessaie avec le même brouillon.".into(),
        })?
}

#[tauri::command]
fn studio_catalogue() -> Catalogue {
    engine::catalogue()
}

#[tauri::command]
fn studio_svg_validate(settings: SvgSettings, bindings: Vec<String>) -> Result<(), StudioError> {
    engine::svg_validate(settings, bindings)
}

#[tauri::command]
async fn studio_svg_preview(
    settings: SvgSettings,
    samples: Vec<Option<f64>>,
) -> Result<SvgPreview, StudioError> {
    render(move || engine::svg_preview(settings, samples)).await
}

#[tauri::command]
async fn studio_export_dax(
    settings: SvgSettings,
    bindings: Vec<String>,
) -> Result<String, StudioError> {
    render(move || engine::export_dax(settings, bindings)).await
}

#[tauri::command]
async fn studio_inspect_svg(
    settings: SvgSettings,
    bindings: Vec<String>,
    samples: Vec<Option<f64>>,
    cases: bool,
) -> Result<SvgInspection, StudioError> {
    render(move || engine::inspect_svg(settings, bindings, samples, cases)).await
}

#[tauri::command]
async fn studio_deneb_preview(
    settings: DenebSettings,
    rows: String,
) -> Result<String, StudioError> {
    render(move || engine::deneb_preview(settings, rows)).await
}

#[tauri::command]
async fn studio_export_deneb(
    settings: DenebSettings,
    metadata: DenebMetadata,
) -> Result<String, StudioError> {
    render(move || engine::export_deneb(settings, metadata)).await
}

#[tauri::command]
async fn studio_save_deneb<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    settings: DenebSettings,
    metadata: DenebMetadata,
) -> Result<String, StudioError> {
    render(move || {
        let chart = pbis_core::deneb::Chart::try_from(settings)?;
        let json = engine::deneb_json(&chart, metadata)?;
        let folder = app
            .path()
            .document_dir()
            .map_err(|_| StudioError::Unavailable {
                message: "Le dossier Documents est introuvable.".into(),
            })?
            .join("Power BI Studio");
        let path = files::save_deneb(&folder, &chart.title, &json).map_err(|error| {
            StudioError::Unavailable {
                message: format!("Enregistrement impossible : {error}"),
            }
        })?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
}

#[tauri::command]
fn studio_periods_preview(example: ExampleMonth, days: u8) -> Result<PeriodExamples, StudioError> {
    engine::periods_preview(example, days)
}

#[tauri::command]
async fn studio_export_periods(settings: PeriodSettings) -> Result<PeriodExport, StudioError> {
    render(move || engine::export_periods(settings)).await
}

#[tauri::command]
fn studio_open_release(url: String) -> Result<(), StudioError> {
    files::open_release(&url).map_err(|_| StudioError::Unavailable {
        message: "Le lien de téléchargement ne peut pas être ouvert.".into(),
    })
}

struct Setup {
    mode: setup::Mode,
    layout: Option<setup::Layout>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SetupState {
    mode: setup::Mode,
    version: String,
    installed_version: Option<String>,
    folder: Option<String>,
}

fn setup_failed(error: std::io::Error) -> StudioError {
    StudioError::Unavailable {
        message: error.to_string(),
    }
}

fn setup_layout(setup: &Setup) -> Result<setup::Layout, StudioError> {
    setup.layout.clone().ok_or(StudioError::Unavailable {
        message: "Les dossiers de Windows sont introuvables.".into(),
    })
}

#[tauri::command]
fn studio_setup_state<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    setup: tauri::State<'_, Setup>,
) -> SetupState {
    let layout = setup.layout.as_ref();
    SetupState {
        mode: setup.mode,
        version: app.package_info().version.to_string(),
        installed_version: layout.and_then(setup::installed_version),
        folder: layout.map(|layout| layout.dir.to_string_lossy().into_owned()),
    }
}

#[tauri::command]
async fn studio_setup_install<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    setup: tauri::State<'_, Setup>,
    desktop: bool,
) -> Result<(), StudioError> {
    if setup.mode != setup::Mode::Install {
        return Err(setup_failed(std::io::Error::other(
            "Installation indisponible.",
        )));
    }
    let layout = setup_layout(&setup)?;
    let version = app.package_info().version.to_string();
    render(move || {
        let source = std::env::current_exe().map_err(setup_failed)?;
        setup::install(&source, &layout, desktop, &version).map_err(setup_failed)
    })
    .await
}

#[tauri::command]
async fn studio_setup_uninstall(
    setup: tauri::State<'_, Setup>,
    keep_settings: bool,
) -> Result<(), StudioError> {
    if setup.mode != setup::Mode::Uninstall {
        return Err(setup_failed(std::io::Error::other(
            "Désinstallation indisponible.",
        )));
    }
    let layout = setup_layout(&setup)?;
    render(move || setup::uninstall(&layout, keep_settings).map_err(setup_failed)).await
}

/// Opens the installed copy, then closes the installer.
#[tauri::command]
fn studio_setup_open<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    setup: tauri::State<'_, Setup>,
) -> Result<(), StudioError> {
    let layout = setup_layout(&setup)?;
    setup::launch(&layout.exe(), &[]).map_err(setup_failed)?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn studio_open_link(link: String) -> Result<(), StudioError> {
    files::open_author_link(&link).map_err(|_| StudioError::Unavailable {
        message: "Ce lien ne peut pas être ouvert.".into(),
    })
}

fn desktop<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        studio_catalogue,
        studio_svg_validate,
        studio_svg_preview,
        studio_export_dax,
        studio_inspect_svg,
        studio_deneb_preview,
        studio_export_deneb,
        studio_save_deneb,
        studio_periods_preview,
        studio_export_periods,
        studio_open_release,
        studio_open_link,
        studio_setup_state,
        studio_setup_install,
        studio_setup_uninstall,
        studio_setup_open,
    ])
}

pub fn run() {
    let layout = setup::user_layout();
    let args: Vec<_> = std::env::args_os().collect();
    let exe = std::env::current_exe().unwrap_or_default();
    let mode = layout
        .as_ref()
        .map(|layout| setup::mode(&args, &exe, layout, !cfg!(debug_assertions)))
        .unwrap_or(setup::Mode::App);

    if let Some(layout) = &layout {
        match mode {
            setup::Mode::App => setup::tidy(layout),
            setup::Mode::Uninstall
                if exe
                    .parent()
                    .is_some_and(|dir| setup::same_dir(dir, &layout.dir))
                    && setup::relaunch_from_temp(&exe).is_ok() =>
            {
                return;
            }
            _ => {}
        }
    }
    if mode != setup::Mode::App {
        // The installer keeps its browser profile apart from the app's preferences.
        let profile = std::env::temp_dir().join("najm-studio-setup");
        // SAFETY: set before any other thread starts; only WebView2 reads this variable.
        unsafe { std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", profile) };
    }

    desktop(tauri::Builder::default())
        .manage(Setup { mode, layout })
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                if mode != setup::Mode::App {
                    let title = if mode == setup::Mode::Install {
                        "Installation de NAJM Studio"
                    } else {
                        "Désinstallation de NAJM Studio"
                    };
                    let size = tauri::LogicalSize::new(620.0, 440.0);
                    window.set_min_size(Some(size))?;
                    window.set_size(size)?;
                    window.set_resizable(false)?;
                    window.set_maximizable(false)?;
                    window.set_title(title)?;
                    window.center()?;
                }
                window.show()?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("NAJM Studio failed to start");
}

#[cfg(test)]
mod tests;
