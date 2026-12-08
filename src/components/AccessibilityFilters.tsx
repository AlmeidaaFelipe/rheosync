// Filtros SVG de daltonismo (daltonização: I + E·(I − S), S = simulação de Machado et al.).
// Referenciados por `html[data-cfilter]` em src/styles/index.css.
const MATRICES: Record<string, string> = {
  protanopia: "1 0 0 0 0  0.479 0.477 0.044 0 0  0.597 -0.689 1.091 0 0  0 0 0 1 0",
  deuteranopia: "1 0 0 0 0  0.163 0.725 0.112 0 0  0.455 -0.645 1.191 0 0  0 0 0 1 0",
  tritanopia: "0.741 -0.407 0.666 0 0  0.075 0.585 0.340 0 0  0 0 1 0 0  0 0 0 1 0",
};

export function AccessibilityFilters() {
  return (
    <svg width="0" height="0" aria-hidden="true" focusable="false" className="pointer-events-none absolute">
      <defs>
        {Object.entries(MATRICES).map(([id, values]) => (
          <filter key={id} id={`a11y-${id}`}>
            <feColorMatrix type="matrix" values={values} />
          </filter>
        ))}
      </defs>
    </svg>
  );
}
