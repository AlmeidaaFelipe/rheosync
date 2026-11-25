import { createContext, useContext, useEffect, useMemo, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { en, type Messages } from "./en";
import { ptBR } from "./pt-BR";

export type Lang = "en" | "pt-BR";
export type LanguagePref = Lang | "system";
export type MessageKey = keyof Messages;
type Vars = Record<string, string | number>;

const dictionaries: Record<Lang, Messages> = { en, "pt-BR": ptBR };

/** Preferência salva → idioma efetivo. `system` segue o idioma do SO/navegador. */
export function resolveLang(pref?: string): Lang {
  if (pref === "en" || pref === "pt-BR") return pref;
  return navigator.language.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export function translate(lang: Lang, key: MessageKey, vars?: Vars): string {
  const text = dictionaries[lang][key] ?? en[key];
  return vars ? text.replace(/\{(\w+)\}/g, (m, k) => String(vars[k] ?? m)) : text;
}

// Idioma corrente para código fora de componentes (ex.: `errorMessage`).
let current: Lang = resolveLang();
export const t = (key: MessageKey, vars?: Vars) => translate(current, key, vars);

export type TFn = (key: MessageKey, vars?: Vars) => string;

const I18nContext = createContext<TFn>(t);

export function I18nProvider({ pref, children }: { pref?: string; children: ReactNode }) {
  const lang = resolveLang(pref);
  current = lang;
  const tFn = useMemo<TFn>(() => (key, vars) => translate(lang, key, vars), [lang]);

  useEffect(() => {
    document.documentElement.lang = lang;
    // Backend (bandeja, notificações, erros) segue o mesmo idioma.
    invoke("set_locale", { lang }).catch(() => {});
  }, [lang]);

  return <I18nContext.Provider value={tFn}>{children}</I18nContext.Provider>;
}

export const useT = () => useContext(I18nContext);
