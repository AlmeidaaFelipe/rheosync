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
    /// Desliga a proteção de `SECRET_NAMES`. Vale a do filtro global.
    #[serde(default)]
    pub allow_secrets: bool,
    /// Sigilosos liberados pelo usuário: nome (qualquer profundidade) ou
    /// caminho relativo à pasta. Não vence as exclusões dele.
    #[serde(default)]
    pub allowed: Vec<String>,
}

/// Arquivos e pastas sigilosos, fora da sincronização por padrão. `*` casa
/// qualquer trecho de um nome; maiúsculas não importam. A lista exibida em
/// Filtros (FiltersPage.tsx) acompanha esta.
const SECRET_NAMES: [&str; 36] = [
    ".env", ".env.*", "*.env", ".envrc", ".netrc", "_netrc", ".npmrc", ".pypirc", ".git-credentials",
    ".htpasswd", ".ssh", ".aws", ".gnupg", ".azure", ".kube", "id_rsa", "id_dsa", "id_ecdsa",
    "id_ed25519", "*.pem", "*.key", "*.pfx", "*.p12", "*.ppk", "*.keystore", "*.jks", "*.tfstate",
    "credentials.json", "secrets.json", "secrets.yaml", "secrets.yml", "token.json", "tokens.json",
    "client_secret*.json", "service-account*.json", "service_account*.json",
];

/// Modelos sem segredo: o arquivo sincroniza apesar de `.env.*`.
const SECRET_EXCEPTIONS: [&str; 3] = [".env.example", ".env.sample", ".env.template"];

/// `allowed` como o rclone vê: barras `/`, sem barra nas pontas.
fn allowed_entry(entry: &str) -> Option<String> {
    let entry = entry.trim().replace('\\', "/");
    let entry = entry.trim_matches('/');
    (!entry.is_empty()).then(|| entry.to_string())
}

fn is_secret(name: &str, is_last: bool) -> bool {
    let name = name.to_ascii_lowercase();
    if is_last && SECRET_EXCEPTIONS.contains(&name.as_str()) {
        return false;
    }
    SECRET_NAMES.iter().any(|pattern| match pattern.split_once('*') {
        None => name == *pattern,
        Some((start, end)) => {
            name.len() >= start.len() + end.len() && name.starts_with(start) && name.ends_with(end)
        }
    })
}

/// Glob do rclone sem diferenciar maiúsculas. `{{(?i)}}` faria o rclone deixar
/// de pular pastas excluídas na listagem; classes `[aA]` não.
fn any_case(glob: &str) -> String {
    glob.chars()
        .map(|c| match c.is_ascii_alphabetic() {
            true => format!("[{c}{}]", c.to_ascii_uppercase()),
            false => c.to_string(),
        })
        .collect()
}

impl FilterSet {
    pub fn new(names: Vec<String>, extensions: Vec<String>) -> Self {
        Self { names, extensions, ..Self::default() }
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
        m.allow_secrets = other.allow_secrets;
        m.allowed.extend(other.allowed.clone());
        m
    }

    fn is_allowed(&self, path: &Path) -> bool {
        let unix = path.to_string_lossy().replace('\\', "/");
        self.allowed.iter().filter_map(|e| allowed_entry(e)).any(|e| match e.contains('/') {
            true => unix == e || unix.starts_with(&format!("{e}/")),
            false => unix.split('/').any(|part| part == e),
        })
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
        let count = path.components().count();
        if !self.allow_secrets
            && !self.is_allowed(path)
            && path.components().enumerate().any(|(i, c)| is_secret(&c.as_os_str().to_string_lossy(), i + 1 == count))
        {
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
    // Arquivos escolhidos um a um são decisão explícita do usuário.
    if !filters.allow_secrets && only_files.is_empty() {
        for entry in filters.allowed.iter().filter_map(|e| allowed_entry(e)) {
            let root = if entry.contains('/') { "/" } else { "" };
            let e = escape_glob(&entry);
            rule(format!("+ {root}{e}/**"));
            rule(format!("+ {root}{e}"));
        }
        for pattern in SECRET_NAMES {
            rule(format!("- {}/**", any_case(pattern)));
        }
        for name in SECRET_EXCEPTIONS {
            rule(format!("+ {}", any_case(name)));
        }
        for pattern in SECRET_NAMES {
            rule(format!("- {}", any_case(pattern)));
        }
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
    fn secrets_are_excluded_unless_turned_off() {
        let f = FilterSet::default();
        for path in [".env", "a/.ENV.local", "a/prod.env", ".ssh/config", "a/id_rsa", "a/Server.PEM", "client_secret_1.json"] {
            assert!(f.excludes(&PathBuf::from(path)), "{path}");
        }
        for path in [".env.example", "a/environment.ts", "a/credentials/mod.rs", "keys.txt"] {
            assert!(!f.excludes(&PathBuf::from(path)), "{path}");
        }
        assert!(rules(&f, &[], &[]).contains("- *.[pP][eE][mM]\n"));
        let off = f.merged(&FilterSet { allow_secrets: true, ..FilterSet::default() });
        assert!(!off.excludes(&PathBuf::from(".env")));
        assert_eq!(rules(&off, &[], &[]), "# Rheosync\n");
    }

    #[test]
    fn allowed_secrets_pass_but_user_exclusions_still_win() {
        let f = FilterSet {
            names: vec!["dist".into()],
            allowed: vec![".npmrc".into(), r"\app\.env".into()],
            ..FilterSet::default()
        };
        assert!(!f.excludes(&PathBuf::from("x/.npmrc")));
        assert!(!f.excludes(&PathBuf::from("app/.env")));
        assert!(f.excludes(&PathBuf::from("other/.env")));
        assert!(f.excludes(&PathBuf::from("dist/.npmrc")));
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
