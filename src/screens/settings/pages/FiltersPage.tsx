import { PageHeader } from "../PageHeader";
import { TagInput } from "../../../components/ui/TagInput";
import { useT } from "../../../i18n";

interface FiltersPageProps {
  nameFilter: string[];
  onNameFilterChange: (tags: string[]) => void;
  extensionFilter: string[];
  onExtensionFilterChange: (tags: string[]) => void;
}

// SDD 6.1 — filtro global, camada 2 das 3 (a 1ª é por pasta, na tela de
// Pastas/modal; a 3ª aqui é por extensão). Aplica em toda pasta espelhada
// sem precisar repetir por pasta.
export function FiltersPage({
  nameFilter,
  onNameFilterChange,
  extensionFilter,
  onExtensionFilterChange,
}: FiltersPageProps) {
  const t = useT();
  return (
    <div>
      <PageHeader title={t("filters.title")} description={t("filters.desc")} />

      <div className="space-y-lg">
        <div>
          <p className="text-[14px] text-ink">{t("filters.byName")}</p>
          <p className="mt-xxs text-[14px] text-text-muted">
            {t("filters.byNameHint")}
          </p>
          <div className="mt-sm">
            <TagInput
              value={nameFilter}
              onChange={onNameFilterChange}
              placeholder={t("filters.addExclusion")}
            />
          </div>
        </div>

        <div>
          <p className="text-[14px] text-ink">{t("filters.byExt")}</p>
          <p className="mt-xxs text-[14px] text-text-muted">{t("filters.byExtHint")}</p>
          <div className="mt-sm">
            <TagInput
              value={extensionFilter}
              onChange={onExtensionFilterChange}
              placeholder={t("filters.addExt")}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
