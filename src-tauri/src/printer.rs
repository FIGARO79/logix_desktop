use serde::{Deserialize, Serialize};
use std::process::Command;

#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(target_os = "linux")]
static PRINT_JOB_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SandvikLabelPrintPayload {
    pub item_code: String,
    pub description: String,
    pub quantity: f64,
    pub weight: String,
    pub packaging_date: Option<String>,
    pub bin_location: String,
    pub qr_data: Option<String>,
}

/// Sanitiza un campo de texto para inserción segura en comandos ZPL `^FD...^FS`
fn sanitize_zpl_field(raw: &str) -> String {
    raw.trim()
        .chars()
        .map(|c| match c {
            '^' | '~' => ' ',
            '\r' | '\n' | '\t' => ' ',
            _ if c.is_control() => ' ',
            _ => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Formatea cantidades numéricas evitando decimales innecesarios (.0)
fn format_quantity(qty: f64) -> String {
    if !qty.is_finite() || qty <= 0.0 {
        return "1".to_string();
    }
    if (qty - qty.round()).abs() < 1e-6 {
        format!("{}", qty.round() as i64)
    } else {
        let s = format!("{:.2}", qty);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Obtiene la lista de impresoras disponibles en el sistema operativo
pub fn get_available_printers() -> Result<Vec<PrinterInfo>, String> {
    let mut printers = Vec::new();

    #[cfg(target_os = "linux")]
    {
        // 1. Obtener la impresora predeterminada de CUPS
        let default_name = match Command::new("lpstat").arg("-d").output() {
            Ok(out) => {
                let s = String::from_utf8_lossy(&out.stdout);
                if let Some(pos) = s.find(':') {
                    s[pos + 1..].trim().to_string()
                } else {
                    String::new()
                }
            }
            Err(_) => String::new(),
        };

        // 2. Obtener lista con lpstat -e o lpstat -p
        let output = Command::new("lpstat")
            .arg("-e")
            .output()
            .or_else(|_| Command::new("lpstat").arg("-p").output());

        if let Ok(out) = output {
            let s = String::from_utf8_lossy(&out.stdout);
            for line in s.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                let printer_name =
                    if trimmed.starts_with("printer ") || trimmed.starts_with("impresora ") {
                        let parts: Vec<&str> = trimmed.split_whitespace().collect();
                        if parts.len() >= 2 {
                            parts[1].to_string()
                        } else {
                            continue;
                        }
                    } else {
                        trimmed.to_string()
                    };

                let is_def = !default_name.is_empty() && printer_name == default_name;
                if !printers
                    .iter()
                    .any(|p: &PrinterInfo| p.name == printer_name)
                {
                    printers.push(PrinterInfo {
                        name: printer_name,
                        is_default: is_def,
                        status: "En línea".to_string(),
                    });
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let ps_cmd = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8; Get-CimInstance Win32_Printer | Select-Object -Property Name, Default | ConvertTo-Json -Compress";
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", ps_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let json_str = String::from_utf8_lossy(&out.stdout);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str.trim()) {
                if let Some(arr) = val.as_array() {
                    for item in arr {
                        let name = item["Name"].as_str().unwrap_or("").trim().to_string();
                        let is_def = item["Default"].as_bool().unwrap_or(false);
                        if !name.is_empty()
                            && !printers.iter().any(|p: &PrinterInfo| p.name == name)
                        {
                            printers.push(PrinterInfo {
                                name,
                                is_default: is_def,
                                status: "En línea".to_string(),
                            });
                        }
                    }
                } else if let Some(obj) = val.as_object() {
                    let name = obj
                        .get("Name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let is_def = obj
                        .get("Default")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if !name.is_empty() {
                        printers.push(PrinterInfo {
                            name,
                            is_default: is_def,
                            status: "En línea".to_string(),
                        });
                    }
                }
            }
        }
    }

    Ok(printers)
}

/// Genera código ZPL optimizado para la etiqueta Sandvik 70mm x 100mm (203/300 DPI)
pub fn generate_sandvik_zpl(label: &SandvikLabelPrintPayload) -> String {
    let packaging_date = label
        .packaging_date
        .clone()
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| chrono::Local::now().format("%d/%m/%y").to_string());
    let qr_raw = label
        .qr_data
        .as_deref()
        .filter(|q| !q.trim().is_empty())
        .unwrap_or(&label.item_code);

    let item_code = sanitize_zpl_field(&label.item_code);
    let description = sanitize_zpl_field(&label.description);
    let qty_str = format_quantity(label.quantity);
    let weight = sanitize_zpl_field(&label.weight);
    let pkg_date = sanitize_zpl_field(&packaging_date);
    let bin_location = sanitize_zpl_field(&label.bin_location);
    let qr_content = sanitize_zpl_field(qr_raw);

    format!(
        "^XA\n\
        ^CI28\n\
        ^PW560\n\
        ^LL800\n\
        ^PON\n\
        ^LH0,0\n\
        ^FO30,30^A0N,32,32^FDSANDVIK^FS\n\
        ^FO30,70^GB500,0,2^FS\n\
        ^FO30,85^A0N,40,40^FD{}^FS\n\
        ^FO30,135^A0N,26,26^FB500,2,0,L,0^FD{}^FS\n\
        ^FO30,205^GB500,0,2^FS\n\
        ^FO30,225^A0N,24,24^FDQuantity/pack:^FS\n\
        ^FO260,225^A0N,26,26^FD{} EA^FS\n\
        ^FO30,265^A0N,24,24^FDProduct weight:^FS\n\
        ^FO260,265^A0N,26,26^FD{} kg^FS\n\
        ^FO30,305^A0N,24,24^FDPackaging date:^FS\n\
        ^FO260,305^A0N,26,26^FD{}^FS\n\
        ^FO30,345^A0N,24,24^FDBin location:^FS\n\
        ^FO260,345^A0N,30,30^FD{}^FS\n\
        ^FO30,395^GB500,0,2^FS\n\
        ^FO30,420^BQN,2,6^FDQA,{}^FS\n\
        ^FO220,450^A0N,18,18^FB310,4,0,L,0^FDAll trademarks and logotypes appearing on this label are owned by Sandvik Group^FS\n\
        ^XZ\n",
        item_code, description, qty_str, weight, pkg_date, bin_location, qr_content
    )
}

#[cfg(target_os = "windows")]
mod win_raw_printer {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    #[repr(C)]
    struct DocInfo1W {
        p_doc_name: *const u16,
        p_output_file: *const u16,
        p_datatype: *const u16,
    }

    #[link(name = "winspool")]
    extern "system" {
        fn OpenPrinterW(
            p_printer_name: *const u16,
            ph_printer: *mut *mut c_void,
            p_default: *const c_void,
        ) -> i32;
        fn ClosePrinter(h_printer: *mut c_void) -> i32;
        fn StartDocPrinterW(
            h_printer: *mut c_void,
            level: u32,
            p_doc_info: *const DocInfo1W,
        ) -> u32;
        fn EndDocPrinter(h_printer: *mut c_void) -> i32;
        fn StartPagePrinter(h_printer: *mut c_void) -> i32;
        fn EndPagePrinter(h_printer: *mut c_void) -> i32;
        fn WritePrinter(
            h_printer: *mut c_void,
            p_buf: *const u8,
            cb_buf: u32,
            pc_written: *mut u32,
        ) -> i32;
        fn GetDefaultPrinterW(psz_buffer: *mut u16, pcch_buffer: *mut u32) -> i32;
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn get_default_printer_name() -> Result<String, String> {
        let mut needed: u32 = 0;
        unsafe {
            GetDefaultPrinterW(ptr::null_mut(), &mut needed);
        }
        if needed == 0 {
            return Err("No hay una impresora predeterminada configurada en Windows.".to_string());
        }
        let mut buf: Vec<u16> = vec![0; needed as usize];
        let ok = unsafe { GetDefaultPrinterW(buf.as_mut_ptr(), &mut needed) };
        if ok == 0 {
            return Err(format!(
                "No se pudo consultar la impresora predeterminada de Windows: {}",
                std::io::Error::last_os_error()
            ));
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let name = String::from_utf16_lossy(&buf[..end]).trim().to_string();
        if name.is_empty() {
            return Err("La impresora predeterminada de Windows está vacía.".to_string());
        }
        Ok(name)
    }

    pub fn send_raw_bytes(printer_name: &str, bytes: &[u8]) -> Result<(), String> {
        let wide_printer = to_wide_null(printer_name);
        let wide_doc_name = to_wide_null("Logix Sandvik Label");
        let wide_datatype = to_wide_null("RAW");

        let mut h_printer: *mut c_void = ptr::null_mut();
        let opened = unsafe { OpenPrinterW(wide_printer.as_ptr(), &mut h_printer, ptr::null()) };
        if opened == 0 || h_printer.is_null() {
            return Err(format!(
                "No se pudo abrir la impresora '{}': {}",
                printer_name,
                std::io::Error::last_os_error()
            ));
        }

        let doc_info = DocInfo1W {
            p_doc_name: wide_doc_name.as_ptr(),
            p_output_file: ptr::null(),
            p_datatype: wide_datatype.as_ptr(),
        };

        let result = (|| -> Result<(), String> {
            let job_id = unsafe { StartDocPrinterW(h_printer, 1, &doc_info) };
            if job_id == 0 {
                return Err(format!(
                    "Error al iniciar documento RAW en '{}': {}",
                    printer_name,
                    std::io::Error::last_os_error()
                ));
            }

            let page_res = (|| -> Result<(), String> {
                let page_ok = unsafe { StartPagePrinter(h_printer) };
                if page_ok == 0 {
                    return Err(format!(
                        "Error al iniciar página en '{}': {}",
                        printer_name,
                        std::io::Error::last_os_error()
                    ));
                }

                let mut offset = 0usize;
                while offset < bytes.len() {
                    let chunk = &bytes[offset..];
                    let to_write = chunk.len().min(u32::MAX as usize) as u32;
                    let mut written: u32 = 0;
                    let write_ok =
                        unsafe { WritePrinter(h_printer, chunk.as_ptr(), to_write, &mut written) };
                    if write_ok == 0 || written == 0 {
                        let err = std::io::Error::last_os_error();
                        unsafe {
                            EndPagePrinter(h_printer);
                        }
                        return Err(format!(
                            "Error escribiendo bytes RAW a '{}': {}",
                            printer_name, err
                        ));
                    }
                    offset += written as usize;
                }

                unsafe {
                    EndPagePrinter(h_printer);
                }
                Ok(())
            })();

            unsafe {
                EndDocPrinter(h_printer);
            }
            page_res
        })();

        unsafe {
            ClosePrinter(h_printer);
        }
        result
    }
}

/// Envía contenido ZPL / RAW directamente a la impresora seleccionada en segundo plano
pub fn send_raw_to_printer(printer_name: Option<String>, raw_data: &str) -> Result<String, String> {
    if raw_data.trim().is_empty() {
        return Err("El contenido ZPL a imprimir está vacío.".to_string());
    }

    #[cfg(target_os = "linux")]
    {
        let job_seq = PRINT_JOB_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut temp_file = std::env::temp_dir();
        let file_name = format!(
            "label_print_{}_{}_{}.zpl",
            std::process::id(),
            chrono::Local::now().timestamp_millis(),
            job_seq
        );
        temp_file.push(file_name);

        fs::write(&temp_file, raw_data.as_bytes())
            .map_err(|e| format!("Error escribiendo archivo temporal ZPL: {}", e))?;

        let file_path_str = temp_file.to_string_lossy().to_string();

        let mut cmd = Command::new("lp");
        cmd.arg("-o").arg("raw");

        let clean_printer = printer_name
            .as_deref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty());

        if let Some(p) = clean_printer {
            cmd.arg("-d").arg(p);
        }
        cmd.arg(&file_path_str);

        let output = cmd
            .output()
            .map_err(|e| format!("Error ejecutando comando lp en Linux: {}", e))?;
        let _ = fs::remove_file(&temp_file);

        if !output.status.success() {
            let err_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Fallo de impresión CUPS (lp): {}", err_msg.trim()));
        }

        let target_display = clean_printer.unwrap_or("Predeterminada");
        Ok(format!(
            "Etiqueta enviada exitosamente a la impresora: {}",
            target_display
        ))
    }

    #[cfg(target_os = "windows")]
    {
        let resolved_printer = match printer_name
            .as_deref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            Some(name) => name.to_string(),
            None => win_raw_printer::get_default_printer_name()?,
        };

        win_raw_printer::send_raw_bytes(&resolved_printer, raw_data.as_bytes())?;

        Ok(format!(
            "Etiqueta enviada exitosamente a la impresora: {}",
            resolved_printer
        ))
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (printer_name, raw_data);
        Err("Impresión silenciosa no soportada en este sistema operativo".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_sandvik_zpl_sanitizes_and_includes_utf8() {
        let payload = SandvikLabelPrintPayload {
            item_code: "  BG00^866~933  ".to_string(),
            description: "VALVULA PRESIÓN\n^TEST~LINEA".to_string(),
            quantity: 3.0,
            weight: "2.50".to_string(),
            packaging_date: Some("05/12/26".to_string()),
            bin_location: "RA81C\r\n^BIN".to_string(),
            qr_data: Some("BG00866933".to_string()),
        };

        let zpl = generate_sandvik_zpl(&payload);
        assert!(zpl.contains("^XA\n^CI28\n"));
        assert!(zpl.contains("^FDBG00 866 933^FS"));
        assert!(zpl.contains("^FDVALVULA PRESIÓN TEST LINEA^FS"));
        assert!(zpl.contains("^FD3 EA^FS"));
        assert!(zpl.contains("^FDRA81C BIN^FS"));
        assert!(zpl.contains("^XZ"));
    }

    #[test]
    fn test_generate_sandvik_zpl_formats_integer_and_decimal_quantities() {
        assert_eq!(format_quantity(1.0), "1");
        assert_eq!(format_quantity(12.0), "12");
        assert_eq!(format_quantity(2.5), "2.5");
        assert_eq!(format_quantity(2.75), "2.75");
        assert_eq!(format_quantity(f64::NAN), "1");
        assert_eq!(format_quantity(0.0), "1");
    }
}
