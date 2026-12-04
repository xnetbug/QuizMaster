use std::{collections::HashMap, fs::{self, File}, io::{self, Read, Write}, path::Path};
use serde_json::Value;
use tempfile::{Builder, NamedTempFile};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

fn visit_media(value: &mut Value, f: &mut impl FnMut(&str) -> Result<String, String>) -> Result<(), String> {
    match value {
        Value::Object(map) => for (key, value) in map.iter_mut() {
            if matches!(key.as_str(), "image_path" | "audio_path" | "video_path" | "background_image") {
                if let Some(path) = value.as_str().filter(|s| !s.is_empty()) { *value = Value::String(f(path)?); }
            } else { visit_media(value, f)?; }
        },
        Value::Array(values) => for value in values { visit_media(value, f)?; },
        _ => {}
    }
    Ok(())
}

pub fn save(path: &Path, quiz: &Value) -> Result<(), String> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let temporary = NamedTempFile::new_in(parent).map_err(|e| format!("Cannot create quiz archive: {e}"))?;
    let file = temporary.reopen().map_err(|e| e.to_string())?;
    let mut archive = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).large_file(true);
    let mut quiz = quiz.clone();
    let mut included: HashMap<String, String> = HashMap::new();
    visit_media(&mut quiz, &mut |source| {
        if let Some(name) = included.get(source) { return Ok(name.clone()); }
        let source_path = Path::new(source);
        let extension = source_path.extension().and_then(|v| v.to_str()).filter(|v| !v.is_empty() && v.len() <= 10 && v.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or("bin");
        let name = format!("assets/{:08}.{}", included.len() + 1, extension.to_ascii_lowercase());
        let mut input = File::open(source_path).map_err(|e| format!("Cannot include media '{source}': {e}"))?;
        archive.start_file(&name, options).map_err(|e| e.to_string())?;
        io::copy(&mut input, &mut archive).map_err(|e| format!("Cannot include media '{source}': {e}"))?;
        included.insert(source.to_owned(), name.clone());
        Ok(name)
    })?;
    archive.start_file("quiz.json", options).map_err(|e| e.to_string())?;
    archive.write_all(&serde_json::to_vec_pretty(&quiz).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    archive.finish().map_err(|e| e.to_string())?.sync_all().map_err(|e| e.to_string())?;
    temporary.persist(path).map_err(|e| format!("Cannot save quiz archive: {}", e.error))?;
    Ok(())
}

fn valid_asset_name(name: &str) -> bool {
    let Some(file) = name.strip_prefix("assets/") else { return false; };
    let Some((number, extension)) = file.split_once('.') else { return false; };
    number.len() == 8 && number.bytes().all(|c| c.is_ascii_digit()) && !extension.is_empty() && extension.len() <= 10 && extension.bytes().all(|c| c.is_ascii_alphanumeric())
}

pub fn load(path: &Path, cache: &Path) -> Result<Value, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Cannot open quiz archive: {e}"))?;
    let mut data = Vec::new();
    archive.by_name("quiz.json").map_err(|_| "Quiz archive has no quiz.json".to_string())?.take(10 * 1024 * 1024 + 1).read_to_end(&mut data).map_err(|e| e.to_string())?;
    if data.len() > 10 * 1024 * 1024 { return Err("Quiz data is too large".into()); }
    let mut quiz: Value = serde_json::from_slice(&data).map_err(|e| format!("Invalid quiz data: {e}"))?;
    fs::create_dir_all(cache).map_err(|e| format!("Cannot create media cache: {e}"))?;
    let dir = Builder::new().prefix("quiz-").tempdir_in(cache).map_err(|e| format!("Cannot create media cache: {e}"))?;
    let mut extracted: HashMap<String, String> = HashMap::new();
    visit_media(&mut quiz, &mut |name| {
        if let Some(path) = extracted.get(name) { return Ok(path.clone()); }
        if !valid_asset_name(name) { return Err(format!("Invalid media path in quiz archive: {name}")); }
        let mut source = archive.by_name(name).map_err(|_| format!("Missing media in quiz archive: {name}"))?;
        let destination = dir.path().join(name.strip_prefix("assets/").unwrap());
        let mut output = File::create(&destination).map_err(|e| e.to_string())?;
        io::copy(&mut source, &mut output).map_err(|e| format!("Cannot extract {name}: {e}"))?;
        let path = destination.to_str().ok_or("Media cache path is not valid Unicode")?.to_owned();
        extracted.insert(name.to_owned(), path.clone());
        Ok(path)
    })?;
    let _ = dir.keep();
    Ok(quiz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn archive_round_trip_preserves_media_and_quiz() {
        let root = tempfile::tempdir().unwrap();
        let image = root.path().join("one.png");
        let sound = root.path().join("two.mp3");
        fs::write(&image, b"picture").unwrap();
        fs::write(&sound, b"sound").unwrap();
        let quiz = json!({"title":"Quiz", "rounds":[{"questions":[{"image_path":image, "audio_path":sound, "video_path":""}]}], "cards":[{"image_path":image}], "theme":{"background_image":image}, "welcome":{"image_path":image}});
        let archive = root.path().join("quiz.zip");
        save(&archive, &quiz).unwrap();
        fs::remove_file(&image).unwrap(); fs::remove_file(&sound).unwrap();
        let loaded = load(&archive, &root.path().join("cache")).unwrap();
        let path = loaded["rounds"][0]["questions"][0]["image_path"].as_str().unwrap();
        assert_eq!(fs::read(path).unwrap(), b"picture");
        assert_eq!(fs::read(loaded["rounds"][0]["questions"][0]["audio_path"].as_str().unwrap()).unwrap(), b"sound");
        assert_eq!(loaded["cards"][0]["image_path"], path);
        assert_eq!(loaded["theme"]["background_image"], path);
        assert_eq!(loaded["welcome"]["image_path"], path);
    }
    #[test]
    fn rejects_paths_outside_the_asset_directory() {
        for path in ["../escape", "assets/../../escape.png", "assets/00000001.png/../../file", "C:/evil"] { assert!(!valid_asset_name(path)); }
        assert!(valid_asset_name("assets/00000001.png"));
    }
    #[test]
    fn failed_save_does_not_replace_existing_file() {
        let root = tempfile::tempdir().unwrap(); let destination = root.path().join("quiz.zip");
        fs::write(&destination, b"original").unwrap();
        assert!(save(&destination, &json!({"image_path": root.path().join("missing.png")})).is_err());
        assert_eq!(fs::read(destination).unwrap(), b"original");
    }
}

