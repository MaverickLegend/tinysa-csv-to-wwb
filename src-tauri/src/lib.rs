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
        .delimiter(b',') // WWB acepta coma, punto y coma o tab
        .from_path(file_path)
        .map_err(|e| e.to_string())?;

    // Procesar y escribir cada fila (WWB solo necesita 2 columnas sin encabezado)
    for row in data.iter() {
        // WWB necesita mínimo 2 columnas: Frecuencia (MHz) y Amplitud (dBm)
        if row.len() < 2 {
            continue; // Saltar filas incompletas
        }

        // Primera columna: Frecuencia en Hz -> MHz
        let trimmed = row[0].trim();
        let normalized = trimmed.replace(",", ".");

        let frequency_mhz = match normalized.parse::<f64>() {
            Ok(num) => num / 1_000_000.0,
            Err(_) => continue, // Saltar filas inválidas
        };

        // Segunda columna: Amplitud (dBm) - mantener sin cambios
        let amplitude = row[1].trim();

        // Escribir solo 2 columnas: frecuencia,amplitud
        wtr.write_record(&[frequency_mhz.to_string(), amplitude.to_string()])
            .map_err(|e| e.to_string())?;
    }

    // Asegurar que todo se escriba al disco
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
