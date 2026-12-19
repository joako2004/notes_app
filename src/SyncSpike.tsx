import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

// spike temporal; mover al archivo de strings en la Fase 2/3
const TEXTS = {
  title: "Sincronización Supabase (spike)",
  urlLabel: "URL de Supabase",
  keyLabel: "Clave publishable",
  emailLabel: "Email",
  passwordLabel: "Contraseña",
  urlPlaceholder: "https://<proyecto>.supabase.co",
  keyPlaceholder: "sb_publishable_...",
  saveConfig: "Guardar configuración",
  login: "Iniciar sesión",
  push: "Subir fila de prueba",
  pull: "Traer cambios",
  configSaved: "Configuración guardada.",
  loginOk: "Sesión iniciada.",
  pushOk: (id: string) => `Fila subida: ${id}`,
  pullOk: (count: number) => `Filas traídas: ${count}`,
  working: "Procesando...",
  empty: "Sin resultados todavía.",
  errorPrefix: "Error: ",
  unknownError: "error desconocido",
};

type PullRow = [string, string, string, number | null];
type PullResult = [number, PullRow[]];

function formatError(error: unknown): string {
  if (typeof error === "string") {
    return error;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return TEXTS.unknownError;
}

export function SyncSpike() {
  const [url, setUrl] = useState("");
  const [key, setKey] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [output, setOutput] = useState("");

  const run = async (action: () => Promise<string>) => {
    setOutput(TEXTS.working);
    try {
      setOutput(await action());
    } catch (error) {
      setOutput(TEXTS.errorPrefix + formatError(error));
    }
  };

  const handleSaveConfig = () =>
    run(async () => {
      await invoke("sync_spike_save_config", { url, key });
      return TEXTS.configSaved;
    });

  const handleLogin = () =>
    run(async () => {
      await invoke("sync_spike_login", { email, password });
      return TEXTS.loginOk;
    });

  const handlePush = () =>
    run(async () => {
      const id = await invoke<string>("sync_spike_push");
      return TEXTS.pushOk(id);
    });

  const handlePull = () =>
    run(async () => {
      const [count, rows] = await invoke<PullResult>("sync_spike_pull");
      return `${TEXTS.pullOk(count)}\n${JSON.stringify(rows, null, 2)}`;
    });

  return (
    <section>
      <h1>{TEXTS.title}</h1>

      <p>
        <label htmlFor="sync-url">{TEXTS.urlLabel}</label>
        <input
          id="sync-url"
          type="url"
          value={url}
          onChange={(event) => setUrl(event.target.value)}
          placeholder={TEXTS.urlPlaceholder}
        />
      </p>

      <p>
        <label htmlFor="sync-key">{TEXTS.keyLabel}</label>
        <input
          id="sync-key"
          type="text"
          value={key}
          onChange={(event) => setKey(event.target.value)}
          placeholder={TEXTS.keyPlaceholder}
        />
      </p>

      <p>
        <label htmlFor="sync-email">{TEXTS.emailLabel}</label>
        <input
          id="sync-email"
          type="email"
          value={email}
          onChange={(event) => setEmail(event.target.value)}
          autoComplete="username"
        />
      </p>

      <p>
        <label htmlFor="sync-password">{TEXTS.passwordLabel}</label>
        <input
          id="sync-password"
          type="password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          autoComplete="current-password"
        />
      </p>

      <p>
        <button type="button" onClick={handleSaveConfig}>
          {TEXTS.saveConfig}
        </button>
        <button type="button" onClick={handleLogin}>
          {TEXTS.login}
        </button>
      </p>

      <p>
        <button type="button" onClick={handlePush}>
          {TEXTS.push}
        </button>
        <button type="button" onClick={handlePull}>
          {TEXTS.pull}
        </button>
      </p>

      <pre>{output || TEXTS.empty}</pre>
    </section>
  );
}
