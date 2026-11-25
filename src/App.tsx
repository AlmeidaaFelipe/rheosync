import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { desktopDir, documentDir, pictureDir } from "@tauri-apps/api/path";
import { TitleBar } from "./components/TitleBar";
import { Login } from "./screens/Login";
import { Onboarding } from "./screens/Onboarding";
import { SettingsScreen } from "./screens/settings/SettingsScreen";
import { I18nProvider } from "./i18n";
import { ItemModal } from "./components/ItemModal";
import { ErrorBanner } from "./components/ErrorBanner";
import { api, errorMessage, type AppState, type DriveTarget, type Folder, type SyncStatus } from "./lib/api";

type Screen = "loading" | "login" | "onboarding" | "app";

const STATUS_POLL_MS = 3000;

function screenFor(state: AppState): Screen {
  if (state.accounts.length === 0) return "login";
  return state.settings.onboarded ? "app" : "onboarding";
}

async function suggestedFolderPath(id: string): Promise<string> {
  if (id === "documents") return documentDir();
  if (id === "desktop") return desktopDir();
  return pictureDir();
}

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [state, setState] = useState<AppState | null>(null);
  const [status, setStatus] = useState<SyncStatus | null>(null);
  const [loginBusy, setLoginBusy] = useState(false);
  const [error, setError] = useState<string>();
  const [target, setTarget] = useState<DriveTarget | null>(null);

  const reload = useCallback(async () => {
    const next = await api.getState();
    setState(next);
    setScreen(screenFor(next));
  }, []);

  useEffect(() => {
    // Ver docs/SDD.md 4.2 — janela só aparece depois que o frontend
    // termina de montar, evita o bug de janela fantasma no startup.
    invoke("app_ready").catch(() => {});
    reload().catch((e) => {
      setError(errorMessage(e));
      setScreen("login");
    });
  }, [reload]);

  const theme = state?.settings.theme ?? "dark";
  useEffect(() => {
    // "system" remove o atributo — CSS resolve via prefers-color-scheme
    // (ver src/styles/index.css). Escuro/Claro gravam o atributo direto.
    if (theme === "system") {
      delete document.documentElement.dataset.theme;
    } else {
      document.documentElement.dataset.theme = theme;
    }
  }, [theme]);

  useEffect(() => {
    if (screen !== "app") return;
    const tick = () => api.syncStatus().then(setStatus).catch(() => {});
    tick();
    const timer = setInterval(tick, STATUS_POLL_MS);
    return () => clearInterval(timer);
  }, [screen]);

  useEffect(() => {
    // Ação do menu de clique direito: pode ter chegado antes da tela.
    const take = () =>
      api
        .takeShellAction()
        .then((t) => t && setTarget(t))
        .catch(() => {});
    take();
    const unlisten = listen("shell-action", take);
    return () => void unlisten.then((stop) => stop()).catch(() => {});
  }, []);

  const commit = useCallback(
    (next: AppState) => {
      setError(undefined);
      setState(next);
      api.saveState(next).catch((e) => {
        setError(errorMessage(e));
        // O backend recusou: volta ao estado que ele realmente tem.
        reload().catch(() => {});
      });
    },
    [reload],
  );

  const handleLogin = async (provider: string) => {
    setLoginBusy(true);
    setError(undefined);
    try {
      await api.addAccount(provider);
      await reload();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setLoginBusy(false);
    }
  };

  const handleOnboardingFinish = async ({ folders, filter }: { folders: string[]; filter: string[] }) => {
    if (!state) return;
    const accountId = state.accounts[0]?.id;
    if (!accountId) return;
    try {
      const created: Folder[] = await Promise.all(
        folders.map(async (id) => ({
          id: crypto.randomUUID(),
          path: await suggestedFolderPath(id),
          account_id: accountId,
          mode: "mirror" as const,
          read_only: false,
          filters: { names: [], extensions: [] },
        })),
      );
      const next: AppState = {
        ...state,
        folders: [...state.folders, ...created],
        settings: {
          ...state.settings,
          onboarded: true,
          global_filter: { ...state.settings.global_filter, names: filter },
        },
      };
      commit(next);
      setScreen("app");
    } catch (e) {
      setError(errorMessage(e));
    }
  };

  return (
    <I18nProvider pref={state?.settings.language}>
    <div className="flex h-screen flex-col bg-canvas">
      <TitleBar />
      {screen === "login" && <Login onContinue={handleLogin} busy={loginBusy} error={error} />}
      {screen === "onboarding" && <Onboarding onFinish={handleOnboardingFinish} />}
      {screen === "app" && state && (
        <SettingsScreen state={state} status={status} onChange={commit} onReload={() => void reload()} />
      )}
      {screen === "app" && error && <ErrorBanner message={error} onClose={() => setError(undefined)} />}
      <ItemModal target={target} onClose={() => setTarget(null)} onChanged={() => void reload()} />
    </div>
    </I18nProvider>
  );
}

export default App;
