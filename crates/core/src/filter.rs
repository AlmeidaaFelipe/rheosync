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

    /// Este filtro mais outro (ex.: pasta + global).
    pub fn merged(&self, other: &FilterSet) -> FilterSet {
        let mut m = self.clone();
        m.names.extend(other.names.clone());
        m.extensions.extend(other.extensions.clone());
        m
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
}

/// Conteúdo do arquivo de filtros do rclone (`--filters-file`/`--filter-from`).
/// Precisa ser um arquivo: com `--filter` solto o bisync não percebe que o
/// filtro mudou e trata o que saiu do filtro como apagado.
/// `excluded`: subpastas (relativas) fora da sincronização. `only_files`: se
/// não vazio, só esses arquivos da raiz entram.
pub fn rules(filters: &FilterSet, excluded: &[String], only_files: &[String]) -> String {
    let mut out = String::from("# Rheosync\n");
    let mut rule = |r: String| {
        out.push_str(&r);
        out.push('\n');
    };
    for name in &filters.names {
        let n = escape_glob(name);
        rule(format!("- {n}/**"));
        rule(format!("- {n}"));
    }
    for ext in &filters.extensions {
        rule(format!("- *.{}", escape_glob(ext.trim_start_matches('.'))));
    }
    for sub in excluded {
        rule(format!("- /{}/**", escape_glob(sub)));
    }
    if !only_files.is_empty() {
        for file in only_files {
            rule(format!("+ /{}", escape_glob(file)));
        }
        rule("- **".into());
    }
    out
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
    fn rules_escape_extensions_excluded_and_only_files() {
        let f = FilterSet::new(vec!["node_modules".into(), "a[b]*".into()], vec![".log".into()]);
        let text = rules(&f, &["Fotos/2020".into()], &[]);
        let lines: Vec<_> = text.lines().collect();
        assert!(lines.contains(&"- node_modules/**"));
        assert!(lines.contains(&"- a\\[b\\]\\*/**"));
        assert!(lines.contains(&"- *.log"));
        assert!(lines.contains(&"- /Fotos/2020/**"));
        assert!(!lines.contains(&"- **"));

        let only = rules(&FilterSet::default(), &[], &["a?.txt".into()]);
        assert_eq!(only, "# Rheosync\n+ /a\\?.txt\n- **\n");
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
    fn merged_excludes_when_either_side_matches() {
        let m = FilterSet::new(vec!["dist".into()], vec![]).merged(&FilterSet::new(vec![], vec!["tmp".into()]));
        assert!(m.excludes(&PathBuf::from("a/dist/b")));
        assert!(m.excludes(&PathBuf::from("a/b.tmp")));
        assert!(!m.excludes(&PathBuf::from("a/b.rs")));
    }
}
