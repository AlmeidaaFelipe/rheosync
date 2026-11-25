import { useState } from "react";
import { Cloud, X } from "lucide-react";
import { PageHeader } from "../PageHeader";
import { Button } from "../../../components/ui/Button";
import { Select } from "../../../components/ui/Select";
import { AccountModal } from "../../../components/AccountModal";
import { providerLabel } from "../../../lib/providers";
import { errorMessage, type Account } from "../../../lib/api";
import { useT } from "../../../i18n";

interface AccountsPageProps {
  accounts: Account[];
  /** `null` = letra automática. */
  onLetterChange: (id: string, letter: string | null) => void;
  onReload: () => void;
  onRemove: (id: string) => Promise<void>;
}

// SDD 7.3 — lista de contas conectadas + ação "adicionar conta" (modal 7.4).
// A letra de unidade só existe no Windows; nos outros sistemas o ponto de montagem é uma pasta.
const IS_WINDOWS = navigator.userAgent.includes("Windows");
const LETTERS = Array.from({ length: 23 }, (_, i) => String.fromCharCode(68 + i)); // D..Z

export function AccountsPage({ accounts, onLetterChange, onReload, onRemove }: AccountsPageProps) {
  const t = useT();
  const [modalOpen, setModalOpen] = useState(false);
  const [error, setError] = useState<string>();

  return (
    <div>
      <PageHeader
        title={t("accounts.title")}
        description={t("accounts.desc")}
        action={
          <Button variant="outline" onClick={() => setModalOpen(true)}>
            {t("accounts.add")}
          </Button>
        }
      />

      {error && <p className="mb-sm text-[14px] text-ink">{error}</p>}

      {accounts.length === 0 ? (
        <p className="rounded-sm bg-field px-md py-lg text-center text-[14px] text-text-muted">
          {t("accounts.empty")}
        </p>
      ) : (
        <div className="space-y-xs">
          {accounts.map((account) => (
            <div key={account.id} className="flex items-center gap-sm rounded-sm bg-field px-md py-sm">
              <span className="flex size-9 items-center justify-center rounded-[30%] bg-canvas-soft">
                <Cloud className="size-4 text-text-muted" />
              </span>
              <div className="flex-1">
                <p className="text-[14px] text-ink">{account.email}</p>
                <p className="text-[12px] text-text-faint">{providerLabel(account.provider)}</p>
              </div>
              {IS_WINDOWS && (
                <div className="w-[150px]" title={t("accounts.letter")}>
                  <Select
                    options={[
                      { value: "auto", label: t("accounts.letter.auto") },
                      ...LETTERS.map((l) => ({ value: l, label: `${l}:` })),
                    ]}
                    value={account.mount_letter ?? "auto"}
                    onValueChange={(v) => onLetterChange(account.id, v === "auto" ? null : v)}
                    placeholder={t("accounts.letter")}
                  />
                </div>
              )}
              <button
                type="button"
                aria-label={t("common.remove", { name: account.email })}
                onClick={() => onRemove(account.id).catch((e) => setError(errorMessage(e)))}
                className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
              >
                <X className="size-4" />
              </button>
            </div>
          ))}
        </div>
      )}

      <AccountModal open={modalOpen} onClose={() => setModalOpen(false)} onAdded={onReload} />
    </div>
  );
}
