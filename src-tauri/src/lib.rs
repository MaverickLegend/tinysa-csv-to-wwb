#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn read_csv_file(file_path: &str) -> Result<Vec<Vec<String>>, String> {
    // Configurar el lector para usar ';' como delimitador
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';') // 'b' indica byte literal
        .from_path(file_path)
        .map_err(|e| e.to_string())?;

    let mut records: Vec<Vec<String>> = Vec::new();

    for result in rdr.records() {
        let record: csv::StringRecord = result.map_err(|e| e.to_string())?;
        // Cada valor ya está separado correctamente por ';'
        records.push(record.iter().map(|s| s.to_string()).collect());
    }
    Ok(records)
}

#[tauri::command]
fn write_csv_file(file_path: &str, data: Vec<Vec<String>>) -> Result<(), String> {
    // Configurar el escritor con ',' como delimitador para WWB
    let mut wtr = csv::WriterBuilder::new()
        .delimiter(b',')
        .from_path(file_path)
        .map_err(|e| e.to_string())?;

    for row in data.iter() {
        if row.len() < 2 {
            continue;
        }

        let col1 = row[0].trim().replace(",", ".");
        let frequency = match col1.parse::<f64>() {
            Ok(num) => num / 1_000_000.0,
            Err(_) => continue,
        };

        let col2 = row[1].trim().replace(",", ".");
        let amplitude = match col2.parse::<f64>() {
            Ok(num) => num,
            Err(_) => continue,
        };

        wtr.write_record(&[frequency.to_string(), amplitude.to_string()])
            .map_err(|e| e.to_string())?;
    }

    wtr.flush().map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            read_csv_file,
            write_csv_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
