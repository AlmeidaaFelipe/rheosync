//! Aviso de arquivos duplicados por hash de conteúdo (SDD 6.6).

use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, io, path::PathBuf};

/// Grupos de ≥2 arquivos com conteúdo idêntico.
pub fn find_duplicates(files: &[PathBuf]) -> io::Result<Vec<Vec<PathBuf>>> {
    let mut by_hash: HashMap<Vec<u8>, Vec<PathBuf>> = HashMap::new();
    for f in files {
        let hash = Sha256::digest(fs::read(f)?).to_vec();
        by_hash.entry(hash).or_default().push(f.clone());
    }
    Ok(by_hash.into_values().filter(|g| g.len() > 1).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_by_content_not_name() {
        let d = tempfile::tempdir().unwrap();
        let (a, b, c) = (
            d.path().join("a.txt"),
            d.path().join("b.bin"),
            d.path().join("c.txt"),
        );
        fs::write(&a, "same").unwrap();
        fs::write(&b, "same").unwrap();
        fs::write(&c, "other").unwrap();
        let groups = find_duplicates(&[a, b, c]).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 2);
    }
}
