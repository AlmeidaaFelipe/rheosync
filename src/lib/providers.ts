export interface Provider {
  id: string;
  label: string;
}

// Por ora o app é só Google Drive. O backend (rheosync-core) ainda suporta
// OneDrive/Dropbox/Box: pra reativar, basta listar o provedor aqui.
export const PROVIDERS: Provider[] = [{ id: "google_drive", label: "Google Drive" }];

export function providerLabel(id: string): string {
  return PROVIDERS.find((p) => p.id === id)?.label ?? id;
}
