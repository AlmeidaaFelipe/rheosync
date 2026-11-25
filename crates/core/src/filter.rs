use serde::{Deserialize, Serialize};
use std::path::Path;

/// Filtro de exclusão de três camadas (SDD 6.1): nomes de pasta/arquivo
/// aplicados recursivamente em qualquer profundidade, e extensões.
/// Uma `FilterSet` por pasta se combina com a `FilterSet` global — um path
/// é excluído se casar com qualquer uma das duas.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilterSet {
    /// Nomes de pasta/arquivo a excluir, ex.: "node_modules", ".git".
    pub names: Vec<String>,
    /// Extensões a excluir, sem o ponto, ex.: "log", "tmp".
    pub extensions: Vec<String>,
}

impl FilterSet {
    pub fn new(names: Vec<String>, extensions: Vec<String>) -> Self {
        Self { names, extensions }
    }

    /// Sugestões pré-populadas para o filtro global (SDD 6.1).
    pub fn default_global_suggestions() -> Vec<String> {
        vec![
            "node_modules".into(),
            ".git".into(),
            ".DS_Store".into(),
            "Thumbs.db".into(),
        ]
    }

    /// Verdadeiro se algum componente do caminho casa com um nome excluído,
    /// ou se a extensão do arquivo está na lista de extensões excluídas.
    pub fn excludes(&self, path: &Path) -> bool {
        let name_excluded = path.components().any(|component| {
            self.names
                .iter()
                .any(|excluded| component.as_os_str() == excluded.as_str())
        });
        if name_excluded {
            return true;
        }

        match path.extension().and_then(|ext| ext.to_str()) {
            Some(ext) => self.extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)),
            None => false,
        }
    }

    /// Converte para argumentos `--filter` do rclone (`- padrão` exclui).
    /// Nomes casam em qualquer profundidade, como arquivo ou como pasta.
    pub fn to_rclone_args(&self) -> Vec<String> {
        let mut rules = Vec::new();
        for name in &self.names {
            let n = escape_glob(name);
            rules.push(format!("- {n}/**"));
            rules.push(format!("- {n}"));
        }
        for ext in &self.extensions {
            let e = escape_glob(ext.trim_start_matches('.'));
            rules.push(format!("- *.{e}"));
        }
        rules
            .into_iter()
            .flat_map(|r| ["--filter".to_string(), r])
            .collect()
    }

    /// Combina esta `FilterSet` (ex.: por pasta) com o filtro global —
    /// exclui se qualquer um dos dois excluir.
    pub fn excludes_combined(&self, global: &FilterSet, path: &Path) -> bool {
        self.excludes(path) || global.excludes(path)
    }
}

fn escape_glob(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '[' | ']' | '*' | '?' | '\\' | '{' | '}') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn rclone_args_escape_and_extensions() {
        let f = FilterSet::new(vec!["node_modules".into(), "a[b]*".into()], vec![".log".into()]);
        let args = f.to_rclone_args();
        assert!(args.contains(&"- node_modules/**".to_string()));
        assert!(args.contains(&"- node_modules".to_string()));
        assert!(args.contains(&"- a\\[b\\]\\*/**".to_string()));
        assert!(args.contains(&"- *.log".to_string()));
        assert_eq!(args.iter().filter(|a| *a == "--filter").count(), 5);
    }

    #[test]
    fn excludes_by_folder_name_at_any_depth() {
        let filter = FilterSet::new(vec!["node_modules".into()], vec![]);
        let path = PathBuf::from("projeto/pacote/node_modules/lib/index.js");
        assert!(filter.excludes(&path));
    }

    #[test]
    fn excludes_by_extension() {
        let filter = FilterSet::new(vec![], vec!["log".into()]);
        assert!(filter.excludes(&PathBuf::from("app/debug.log")));
        assert!(!filter.excludes(&PathBuf::from("app/debug.txt")));
    }

    #[test]
    fn combined_excludes_when_either_side_matches() {
        let folder_filter = FilterSet::new(vec!["dist".into()], vec![]);
        let global_filter = FilterSet::new(vec![], vec!["tmp".into()]);
        assert!(folder_filter.excludes_combined(&global_filter, &PathBuf::from("a/dist/b")));
        assert!(folder_filter.excludes_combined(&global_filter, &PathBuf::from("a/b.tmp")));
        assert!(!folder_filter.excludes_combined(&global_filter, &PathBuf::from("a/b.rs")));
    }
}
