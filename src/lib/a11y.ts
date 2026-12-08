import { useEffect, useMemo, useState } from "react";
import type { A11y, ColorFilter } from "./api";

export const DEFAULT_A11Y: A11y = {
  high_contrast: false,
  text_size: 0,
  color_filter: "none",
  reduce_motion: false,
  highlight_interactive: false,
  text_spacing: false,
  text_selection: false,
  auto: true,
};

export const TEXT_SIZE_LABELS = ["100%", "115%", "130%", "150%"];
export const COLOR_FILTERS: ColorFilter[] = ["none", "grayscale", "protanopia", "deuteranopia", "tritanopia"];

// Preferências do sistema (Windows: alto contraste e "Mostrar animações").
const QUERIES = { contrast: ["(prefers-contrast: more)", "(forced-colors: active)"], motion: ["(prefers-reduced-motion: reduce)"] };
const matches = (queries: string[]) => queries.some((q) => window.matchMedia(q).matches);

function useSystemPrefs() {
  const read = () => ({ contrast: matches(QUERIES.contrast), motion: matches(QUERIES.motion) });
  const [prefs, setPrefs] = useState(read);
  useEffect(() => {
    const lists = [...QUERIES.contrast, ...QUERIES.motion].map((q) => window.matchMedia(q));
    const update = () => setPrefs(read());
    lists.forEach((l) => l.addEventListener("change", update));
    return () => lists.forEach((l) => l.removeEventListener("change", update));
  }, []);
  return prefs;
}

// Com `auto`, o que o sistema já pede entra por cima dos valores salvos (nunca desliga um ajuste do usuário).
export function useEffectiveA11y(a: A11y): A11y {
  const sys = useSystemPrefs();
  return useMemo(
    () =>
      a.auto
        ? {
            ...a,
            high_contrast: a.high_contrast || sys.contrast,
            text_selection: a.text_selection || sys.contrast,
            reduce_motion: a.reduce_motion || sys.motion,
          }
        : a,
    [a, sys.contrast, sys.motion],
  );
}

function setAttr(name: string, value: string | undefined) {
  if (value) document.documentElement.dataset[name] = value;
  else delete document.documentElement.dataset[name];
}

// O CSS (src/styles/index.css) reage a estes atributos do <html>.
export function applyA11y(a: A11y) {
  const size = Math.min(TEXT_SIZE_LABELS.length - 1, Math.max(0, Math.trunc(a.text_size) || 0));
  setAttr("contrast", a.high_contrast ? "on" : undefined);
  setAttr("textSize", size ? String(size) : undefined);
  setAttr("cfilter", COLOR_FILTERS.includes(a.color_filter) && a.color_filter !== "none" ? a.color_filter : undefined);
  setAttr("motion", a.reduce_motion ? "reduce" : undefined);
  setAttr("highlight", a.highlight_interactive ? "on" : undefined);
  setAttr("spacing", a.text_spacing ? "on" : undefined);
  setAttr("selection", a.text_selection ? "on" : undefined);
}
