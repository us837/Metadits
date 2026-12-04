use chrono::{DateTime, Datelike, NaiveDateTime, Timelike, Utc};
use lopdf::{Document, Object, StringFormat, dictionary};
use serde::{Deserialize, Serialize};
use std::fs::{self, FileTimes, OpenOptions};
use std::path::Path;
use std::time::SystemTime;

#[cfg(target_os = "windows")]
use std::os::windows::fs::FileTimesExt;

#[derive(Serialize)]
pub struct MetadataField {
    pub key: String,
    pub label: String,
    pub value: String,
    pub editable: bool,
}

#[derive(Serialize)]
pub struct FileInspection {
    pub path: String,
    pub name: String,
    pub is_pdf: bool,
    pub size_bytes: u64,
    pub fields: Vec<MetadataField>,
}

#[derive(Deserialize)]
pub struct SaveMetadataRequest {
    pub source_path: String,
    pub dest_path: String,
    pub created_utc: String,  // "YYYY-MM-DD HH:MM:SS"
    pub modified_utc: String, // "YYYY-MM-DD HH:MM:SS"
    pub accessed_utc: String, // "YYYY-MM-DD HH:MM:SS"
}

fn format_sys_time(st: Result<SystemTime, std::io::Error>) -> String {
    st.map(|time| {
        let dt: DateTime<Utc> = time.into();
        dt.format("%Y-%m-%d %H:%M:%S").to_string()
    })
    .unwrap_or_else(|_| "Unavailable".to_string())
}

fn parse_utc_datetime(input: &str) -> Result<DateTime<Utc>, String> {
    let naive = NaiveDateTime::parse_from_str(input.trim(), "%Y-%m-%d %H:%M:%S")
        .map_err(|e| format!("Invalid date '{}'. Use YYYY-MM-DD HH:MM:SS ({})", input, e))?;
    Ok(naive.and_utc())
}

/// Converts a UTC DateTime into PDF date format: D:YYYYMMDDHHmmSSZ
fn to_pdf_date(dt: DateTime<Utc>) -> String {
    format!(
        "D:{:04}{:02}{:02}{:02}{:02}{:02}Z",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second()
    )
}

/// Parses PDF date strings like "D:20241124153000+05'30'" or "D:19971124000000Z" into "YYYY-MM-DD HH:MM:SS"
fn from_pdf_date(raw: &str) -> Option<String> {
    let cleaned = raw.trim().strip_prefix("D:").unwrap_or(raw.trim());
    let digits: String = cleaned.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return None;
    }

    let year = &digits[0..4];
    let month = &digits[4..6];
    let day = &digits[6..8];
    let hour = digits.get(8..10).unwrap_or("00");
    let minute = digits.get(10..12).unwrap_or("00");
    let second = digits.get(12..14).unwrap_or("00");
    let local = NaiveDateTime::parse_from_str(
        &format!("{year}{month}{day}{hour}{minute}{second}"),
        "%Y%m%d%H%M%S",
    )
    .ok()?;

    let timezone = &cleaned[digits.len()..];
    let mut utc = local.and_utc();
    if let Some(sign) = timezone
        .chars()
        .next()
        .filter(|sign| *sign == '+' || *sign == '-')
    {
        let offset: String = timezone[1..]
            .chars()
            .filter(|character| character.is_ascii_digit())
            .take(4)
            .collect();
        if offset.len() >= 2 {
            let hours = offset[0..2].parse::<i64>().ok()?;
            let minutes = offset.get(2..4).unwrap_or("00").parse::<i64>().ok()?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            let seconds = (hours * 60 + minutes) * 60;
            utc = if sign == '+' {
                utc.checked_sub_signed(chrono::Duration::seconds(seconds))?
            } else {
                utc.checked_add_signed(chrono::Duration::seconds(seconds))?
            };
        }
    }

    Some(utc.format("%Y-%m-%d %H:%M:%S").to_string())
}

fn read_pdf_dates(path: &Path) -> (Option<String>, Option<String>) {
    let Ok(doc) = Document::load(path) else {
        return (None, None);
    };

    let info = match doc.trailer.get(b"Info") {
        Ok(Object::Reference(id)) => doc.get_dictionary(*id).ok(),
        Ok(Object::Dictionary(dict)) => Some(dict),
        _ => None,
    };
    let Some(dict) = info else {
        return (None, None);
    };

    let created = dict
        .get(b"CreationDate")
        .ok()
        .and_then(|obj| obj.as_str().ok())
        .and_then(|bytes| String::from_utf8(bytes.to_vec()).ok())
        .and_then(|s| from_pdf_date(&s));

    let modified = dict
        .get(b"ModDate")
        .ok()
        .and_then(|obj| obj.as_str().ok())
        .and_then(|bytes| String::from_utf8(bytes.to_vec()).ok())
        .and_then(|s| from_pdf_date(&s));

    (created, modified)
}

fn write_pdf_dates(
    pdf_path: &Path,
    created_dt: DateTime<Utc>,
    modified_dt: DateTime<Utc>,
) -> Result<(), String> {
    let mut doc = Document::load(pdf_path).map_err(|e| format!("Failed to parse PDF: {}", e))?;

    let created_obj = Object::String(to_pdf_date(created_dt).into_bytes(), StringFormat::Literal);
    let modified_obj = Object::String(to_pdf_date(modified_dt).into_bytes(), StringFormat::Literal);

    let existing_info_id = match doc.trailer.get(b"Info") {
        Ok(Object::Reference(id)) => Some(*id),
        _ => None,
    };

    if let Some(info_id) = existing_info_id {
        let dict = doc
            .get_object_mut(info_id)
            .map_err(|e| format!("Failed to read PDF metadata dictionary: {}", e))?
            .as_dict_mut()
            .map_err(|e| format!("Invalid PDF metadata dictionary: {}", e))?;
        dict.set("CreationDate", created_obj);
        dict.set("ModDate", modified_obj);
    } else if let Ok(Object::Dictionary(dict)) = doc.trailer.get_mut(b"Info") {
        dict.set("CreationDate", created_obj);
        dict.set("ModDate", modified_obj);
    } else {
        let new_info_id = doc.add_object(dictionary! {
            "CreationDate" => created_obj,
            "ModDate" => modified_obj,
        });
        doc.trailer.set("Info", Object::Reference(new_info_id));
    }

    doc.save(pdf_path)
        .map_err(|e| format!("Failed to save updated PDF metadata: {}", e))?;
    Ok(())
}

fn apply_os_times(
    file_path: &Path,
    created_dt: DateTime<Utc>,
    modified_dt: DateTime<Utc>,
    accessed_dt: DateTime<Utc>,
) -> Result<(), String> {
    let file = OpenOptions::new()
        .write(true)
        .open(file_path)
        .map_err(|e| format!("Failed to open file for timestamp update: {}", e))?;

    #[allow(unused_mut)]
    let mut times = FileTimes::new()
        .set_modified(SystemTime::from(modified_dt))
        .set_accessed(SystemTime::from(accessed_dt));

    #[cfg(target_os = "windows")]
    {
        times = times.set_created(SystemTime::from(created_dt));
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = created_dt;
    }

    file.set_times(times)
        .map_err(|e| format!("Failed to apply OS file times: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn inspect_file(file_path: String) -> Result<FileInspection, String> {
    let path = Path::new(&file_path);
    let meta = fs::metadata(path).map_err(|e| format!("Cannot read metadata: {}", e))?;

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let ext_lower = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let is_pdf = ext_lower == "pdf";
    let ext_display = if ext_lower.is_empty() {
        "NONE".to_string()
    } else {
        ext_lower.to_uppercase()
    };

    let (pdf_created, pdf_modified) = if is_pdf {
        read_pdf_dates(path)
    } else {
        (None, None)
    };

    let created_val = pdf_created.unwrap_or_else(|| format_sys_time(meta.created()));
    let modified_val = pdf_modified.unwrap_or_else(|| format_sys_time(meta.modified()));
    let accessed_val = format_sys_time(meta.accessed());

    let fields = vec![
        MetadataField {
            key: "file_path".into(),
            label: "File Path".into(),
            value: file_path.clone(),
            editable: false,
        },
        MetadataField {
            key: "extension".into(),
            label: "Format / Extension".into(),
            value: ext_display,
            editable: false,
        },
        MetadataField {
            key: "size_bytes".into(),
            label: "Size (Bytes)".into(),
            value: meta.len().to_string(),
            editable: false,
        },
        MetadataField {
            key: "created_utc".into(),
            label: if is_pdf && cfg!(target_os = "windows") {
                "Created Date (PDF + OS UTC)"
            } else if is_pdf {
                "Created Date (PDF; OS read-only on this platform)"
            } else if cfg!(target_os = "windows") {
                "Created Date (OS UTC)"
            } else {
                "Created Date (OS UTC; read-only on this platform)"
            }
            .into(),
            value: created_val,
            editable: is_pdf || cfg!(target_os = "windows"),
        },
        MetadataField {
            key: "modified_utc".into(),
            label: if is_pdf {
                "Modified Date (PDF + OS UTC)"
            } else {
                "Modified Date (UTC)"
            }
            .into(),
            value: modified_val,
            editable: true,
        },
        MetadataField {
            key: "accessed_utc".into(),
            label: "Accessed Date (OS UTC)".into(),
            value: accessed_val,
            editable: true,
        },
    ];

    Ok(FileInspection {
        path: file_path,
        name,
        is_pdf,
        size_bytes: meta.len(),
        fields,
    })
}

#[tauri::command]
pub fn save_file_with_metadata(req: SaveMetadataRequest) -> Result<String, String> {
    let src = Path::new(&req.source_path);
    let dst = Path::new(&req.dest_path);

    if !src.exists() {
        return Err("Source file no longer exists.".into());
    }
    let same_existing_file = if dst.exists() {
        fs::canonicalize(src)
            .and_then(|canonical_src| {
                fs::canonicalize(dst).map(|canonical_dst| canonical_src == canonical_dst)
            })
            .unwrap_or(false)
    } else {
        false
    };
    if src == dst || same_existing_file {
        return Err("Choose a destination different from the source file.".into());
    }

    let created_dt = parse_utc_datetime(&req.created_utc)?;
    let modified_dt = parse_utc_datetime(&req.modified_utc)?;
    let accessed_dt = parse_utc_datetime(&req.accessed_utc)?;

    fs::copy(src, dst).map_err(|e| format!("Failed to copy file to destination: {}", e))?;

    let is_pdf = dst
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);

    if is_pdf {
        write_pdf_dates(dst, created_dt, modified_dt)?;
    }

    // Apply OS timestamps last so saving a PDF doesn't overwrite mtime/atime afterward
    apply_os_times(dst, created_dt, modified_dt, accessed_dt)?;

    Ok(format!("Saved updated file to {}", req.dest_path))
}

#[cfg(test)]
mod tests {
    use super::{
        FileInspection, SaveMetadataRequest, from_pdf_date, inspect_file, parse_utc_datetime,
        save_file_with_metadata, to_pdf_date,
    };
    use chrono::{TimeZone, Utc};
    use lopdf::{Document, dictionary};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_and_formats_utc_dates() {
        let date = parse_utc_datetime("2024-11-24 15:30:45").unwrap();
        assert_eq!(to_pdf_date(date), "D:20241124153045Z");
    }

    #[test]
    fn rejects_invalid_utc_dates() {
        assert!(parse_utc_datetime("2024-02-30 15:30:45").is_err());
        assert!(parse_utc_datetime("not a date").is_err());
    }

    #[test]
    fn parses_pdf_dates_and_normalizes_offsets_to_utc() {
        assert_eq!(
            from_pdf_date("D:20241124153000+05'30'").as_deref(),
            Some("2024-11-24 10:00:00")
        );
        assert_eq!(
            from_pdf_date("D:20241124100000Z").as_deref(),
            Some("2024-11-24 10:00:00")
        );
        assert_eq!(
            from_pdf_date("D:20241124").as_deref(),
            Some("2024-11-24 00:00:00")
        );
    }

    #[test]
    fn creates_pdf_dates_in_utc() {
        let date = Utc.with_ymd_and_hms(2024, 11, 24, 15, 30, 45).unwrap();
        assert_eq!(to_pdf_date(date), "D:20241124153045Z");
    }

    #[test]
    fn saves_pdf_dates_to_a_copy_and_preserves_direct_info_fields() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let stem = format!("metadits-test-{}-{unique}", std::process::id());
        let source = std::env::temp_dir().join(format!("{stem}-source.pdf"));
        let destination = std::env::temp_dir().join(format!("{stem}-copy.pdf"));

        let mut document = Document::with_version("1.5");
        document.trailer.set(
            "Info",
            dictionary! {
                "Producer" => "Metadits test",
            },
        );
        document.save(&source).unwrap();
        let original = fs::read(&source).unwrap();

        save_file_with_metadata(SaveMetadataRequest {
            source_path: source.to_string_lossy().into_owned(),
            dest_path: destination.to_string_lossy().into_owned(),
            created_utc: "2024-11-24 10:00:00".into(),
            modified_utc: "2024-11-24 15:30:45".into(),
            accessed_utc: "2024-11-24 12:00:00".into(),
        })
        .unwrap();

        let inspection: FileInspection =
            inspect_file(destination.to_string_lossy().into_owned()).unwrap();
        assert_eq!(
            inspection
                .fields
                .iter()
                .find(|field| field.key == "created_utc")
                .unwrap()
                .value,
            "2024-11-24 10:00:00"
        );
        assert_eq!(
            inspection
                .fields
                .iter()
                .find(|field| field.key == "modified_utc")
                .unwrap()
                .value,
            "2024-11-24 15:30:45"
        );
        assert_eq!(fs::read(&source).unwrap(), original);

        fs::remove_file(source).unwrap();
        fs::remove_file(destination).unwrap();
    }

    #[test]
    fn refuses_to_overwrite_the_source() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let source =
            std::env::temp_dir().join(format!("metadits-test-{}-{unique}.txt", std::process::id()));
        fs::write(&source, "preserve this").unwrap();

        let result = save_file_with_metadata(SaveMetadataRequest {
            source_path: source.to_string_lossy().into_owned(),
            dest_path: source.to_string_lossy().into_owned(),
            created_utc: "2024-11-24 10:00:00".into(),
            modified_utc: "2024-11-24 15:30:45".into(),
            accessed_utc: "2024-11-24 12:00:00".into(),
        });

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&source).unwrap(), "preserve this");
        fs::remove_file(source).unwrap();
    }
}
