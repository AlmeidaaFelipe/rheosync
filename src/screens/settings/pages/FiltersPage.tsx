import { PageHeader } from "../PageHeader";
import { TagInput } from "../../../components/ui/TagInput";
import { Switch } from "../../../components/ui/Switch";
import { SettingRow } from "../SettingRow";
import { useT } from "../../../i18n";

// Acompanha SECRET_NAMES em crates/core/src/filter.rs.
const SECRET_NAMES =
  ".env .env.* *.env .envrc .netrc _netrc .npmrc .pypirc .git-credentials .htpasswd .ssh .aws .gnupg .azure .kube id_rsa id_dsa id_ecdsa id_ed25519 *.pem *.key *.pfx *.p12 *.ppk *.keystore *.jks *.tfstate credentials.json secrets.json secrets.yaml secrets.yml token.json tokens.json client_secret*.json service-account*.json service_account*.json";

interface FiltersPageProps {
  protectSecrets: boolean;
  onProtectSecretsChange: (value: boolean) => void;
  allowed: string[];
  onAllowedChange: (tags: string[]) => void;
  nameFilter: string[];
  onNameFilterChange: (tags: string[]) => void;
  extensionFilter: string[];
  onExtensionFilterChange: (tags: string[]) => void;
}

// SDD 6.1 — filtro global, camada 2 das 3 (a 1ª é por pasta, na tela de
// Pastas/modal; a 3ª aqui é por extensão). Aplica em toda pasta espelhada
// sem precisar repetir por pasta.
export function FiltersPage({
  protectSecrets,
  onProtectSecretsChange,
  allowed,
  onAllowedChange,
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
          <SettingRow title={t("filters.secrets")} description={t("filters.secretsHint")}>
            <Switch checked={protectSecrets} onCheckedChange={onProtectSecretsChange} label={t("filters.secrets")} />
          </SettingRow>
          <p className="break-words font-mono text-[12px] text-text-muted">{SECRET_NAMES}</p>
          {protectSecrets && (
            <div className="mt-sm">
              <p className="text-[14px] text-ink">{t("filters.allowed")}</p>
              <p className="mt-xxs text-[14px] text-text-muted">{t("filters.allowedHint")}</p>
              <div className="mt-sm">
                <TagInput value={allowed} onChange={onAllowedChange} placeholder={t("filters.addAllowed")} />
              </div>
            </div>
          )}
        </div>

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
