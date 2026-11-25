//! Idioma do backend (bandeja, notificações, erros). O frontend resolve o
//! idioma efetivo e o envia por `set_locale`; antes disso vale o padrão (en).

use std::sync::atomic::{AtomicBool, Ordering};

static PT: AtomicBool = AtomicBool::new(false);

pub fn set_pt(pt: bool) {
    PT.store(pt, Ordering::Relaxed);
}

/// Escolhe o texto no idioma atual.
pub fn tr<'a>(en: &'a str, pt: &'a str) -> &'a str {
    if PT.load(Ordering::Relaxed) { pt } else { en }
}

/// Como `tr`, substituindo `{chave}` pelos valores.
pub fn trf(en: &str, pt: &str, vars: &[(&str, &str)]) -> String {
    vars.iter()
        .fold(tr(en, pt).to_string(), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_language_and_fills_vars() {
        set_pt(false);
        assert_eq!(trf("a {x}", "b {x}", &[("x", "1")]), "a 1");
        set_pt(true);
        assert_eq!(trf("a {x}", "b {x}", &[("x", "1")]), "b 1");
        set_pt(false);
    }
}
