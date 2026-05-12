mod markdown;

use chromiumoxide::cdp::browser_protocol::page::PrintToPdfParams;
use chromiumoxide::Browser;
use futures::StreamExt;
use serde::Deserialize;
use tokio::fs;

#[derive(Deserialize)]
pub struct PdfOptions {
    pub format: Option<String>,
    pub margin: Option<f64>,
}

#[tauri::command]
fn convert_md_to_html(markdown: String) -> Result<String, String> {
    Ok(markdown::md_to_html(&markdown))
}

#[tauri::command]
fn read_markdown_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {}", e))
}

#[tauri::command]
fn write_html_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, &content).map_err(|e| format!("Failed to write file: {}", e))
}

#[tauri::command]
async fn export_pdf(
    html: String,
    output_path: String,
    options: Option<PdfOptions>,
) -> Result<(), String> {
    let opts = options.unwrap_or(PdfOptions {
        format: None,
        margin: None,
    });
    let format = opts.format.as_deref().unwrap_or("A4");
    let margin_mm = opts.margin.unwrap_or(20.0);

    let (mut browser, mut handler) = Browser::launch(
        chromiumoxide::BrowserConfig::builder()
            .no_sandbox()
            .build()
            .map_err(|e| format!("Browser config error: {}", e))?,
    )
    .await
    .map_err(|e| format!("Failed to launch browser: {}", e))?;

    // Spawn the handler task
    let handle = tokio::spawn(async move {
        while let Some(_event) = handler.next().await {}
    });

    let page = browser
        .new_page("about:blank")
        .await
        .map_err(|e| format!("Failed to create page: {}", e))?;

    page.set_content(html)
        .await
        .map_err(|e| format!("Failed to set content: {}", e))?;

    // Build PDF parameters (CDP expects inches)
    let (paper_w_in, paper_h_in) = match format {
        "A3" => (297.0 / 25.4, 420.0 / 25.4),
        "Letter" => (215.9 / 25.4, 279.4 / 25.4),
        _ => (210.0 / 25.4, 297.0 / 25.4), // A4
    };
    let margin_in = margin_mm / 25.4;

    let pdf_data = page
        .pdf(PrintToPdfParams::builder()
            .paper_width(paper_w_in)
            .paper_height(paper_h_in)
            .margin_top(margin_in)
            .margin_bottom(margin_in)
            .margin_left(margin_in)
            .margin_right(margin_in)
            .print_background(true)
            .build())
        .await
        .map_err(|e| format!("Failed to generate PDF: {}", e))?;

    fs::write(&output_path, &pdf_data)
        .await
        .map_err(|e| format!("Failed to write PDF: {}", e))?;

    browser.close().await.ok();
    handle.abort();

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            convert_md_to_html,
            read_markdown_file,
            write_html_file,
            export_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
