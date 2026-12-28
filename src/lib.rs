use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub const SOURCE_SIZE: usize = 4_194_304;
pub const SOURCE_SHA256: &str = "90ba1868f0e75734a19f873401fab515cb945c62cd0ad173f89cf352ab86f29e";
pub const TARGET_SHA256: &str = "190293fe85ad57a71e97f0de15e147609faa5c612449a3f4818a0cadd51ca67b";
const MAX_SIZE: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Dq6,
    Generic,
}

pub fn header() -> [u8; 512] {
    let mut bytes = [0; 512];
    bytes[..3].copy_from_slice(&[0, 2, 0x30]);
    bytes
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn convert(bytes: &[u8], mode: Mode) -> Result<Vec<u8>, String> {
    if bytes.is_empty() {
        return Err("來源檔案是空的。".into());
    }
    if bytes.len() as u64 > MAX_SIZE {
        return Err("來源檔案超過 256 MiB 上限。".into());
    }
    if bytes.starts_with(&header()) {
        return Err("來源已包含相同的 Copier Header，已停止以避免重複加入。".into());
    }
    if mode == Mode::Dq6 {
        if bytes.len() != SOURCE_SIZE {
            return Err("DQ6 來源必須是 4,194,304 Bytes 的無標頭日版 ROM。".into());
        }
        if sha256(bytes) != SOURCE_SHA256 {
            return Err("來源 SHA-256 不符合 DQ6 No-Intro 標準日版。".into());
        }
    } else if bytes.len() % 1024 == 512 {
        return Err("來源大小顯示可能已有 512 Bytes 標頭；請先確認檔案格式。".into());
    }
    let result = [header().as_slice(), bytes].concat();
    if mode == Mode::Dq6 && sha256(&result) != TARGET_SHA256 {
        return Err("輸出 SHA-256 驗證失敗。".into());
    }
    Ok(result)
}

pub fn default_output(source: &Path) -> PathBuf {
    let mut name = source.file_stem().unwrap_or_default().to_os_string();
    name.push(" [BCAN].smc");
    source.with_file_name(name)
}

pub struct Report {
    pub size: usize,
    pub sha256: String,
}

pub fn convert_file(source: &Path, output: &Path, mode: Mode) -> Result<Report, String> {
    let run = || -> Result<Report, String> {
        let file = File::open(source).map_err(|e| format!("無法讀取來源：{e}"))?;
        if !file.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("來源必須是一般檔案。".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_SIZE + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let result = convert(&bytes, mode)?;
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp =
            tempfile::NamedTempFile::new_in(parent).map_err(|e| format!("無法建立輸出：{e}"))?;
        temp.write_all(&result).map_err(|e| e.to_string())?;
        temp.as_file().sync_all().map_err(|e| e.to_string())?;
        temp.persist_noclobber(output)
            .map_err(|e| format!("無法儲存；不會覆蓋既有檔案：{}", e.error))?;
        Ok(Report {
            size: result.len(),
            sha256: sha256(&result),
        })
    };
    run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generic_preserves_every_source_byte() {
        let bytes: Vec<u8> = (0..4096).map(|i| (i % 251) as u8).collect();
        let out = convert(&bytes, Mode::Generic).unwrap();
        assert_eq!(&out[..512], &header());
        assert_eq!(&out[512..], bytes);
        assert!(convert(&out, Mode::Generic).is_err());
    }
    #[test]
    fn rejects_invalid_sources() {
        assert!(convert(&[], Mode::Generic).is_err());
        assert!(convert(&[1; 512], Mode::Generic).is_err());
        assert!(convert(&[1; 1024], Mode::Dq6).is_err());
        assert!(convert(&vec![0; SOURCE_SIZE], Mode::Dq6).is_err());
    }
    #[test]
    fn existing_output_and_source_are_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("測試.sfc");
        let output = default_output(&source);
        std::fs::write(&source, [1; 1024]).unwrap();
        std::fs::write(&output, b"keep").unwrap();
        assert!(convert_file(&source, &output, Mode::Generic).is_err());
        assert_eq!(std::fs::read(&output).unwrap(), b"keep");
        assert!(convert_file(&source, &source, Mode::Generic).is_err());
        assert_eq!(std::fs::read(&source).unwrap(), [1; 1024]);
        std::fs::remove_file(&output).unwrap();
        let report = convert_file(&source, &output, Mode::Generic).unwrap();
        assert_eq!(report.size, 1536);
        assert_eq!(report.sha256, sha256(&std::fs::read(output).unwrap()));
    }
}
