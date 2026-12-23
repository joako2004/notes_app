import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

// spike temporal; mover al archivo de strings en la Fase 2/3
const TEXTS = {
  title: "Google Calendar (spike)",
  clientIdLabel: "ID de cliente",
  clientSecretLabel: "Secreto de cliente",
  clientIdPlaceholder: "xxxx.apps.googleusercontent.com",
  saveConfig: "Guardar configuración",
  login: "Iniciar sesión con Google",
  listFull: "Leer eventos (completo)",
  summaryLabel: "Título",
  startLabel: "Inicio (ISO UTC)",
  endLabel: "Fin (ISO UTC)",
  create: "Crear evento",
  syncIncremental: "Leer cambios (incremental)",
  configSaved: "Configuración guardada.",
  loginUrl: "Abrí esta URL en el navegador si no se abrió sola:",
  listOk: (count: number) => `Eventos leídos: ${count}`,
  createOk: (id: string) => `Evento creado: ${id}`,
  syncOk: (count: number) => `Cambios leídos: ${count}`,
  working: "Procesando...",
  empty: "Sin resultados todavía.",
  errorPrefix: "Error: ",
  unknownError: "error desconocido",
};

type EventView = {
  id: string;
  status: string;
  summary: string;
  start: string;
  end: string;
};

type EventsResult = [number, EventView[]];

function formatError(error: unknown): string {
  if (typeof error === "string") {
    return error;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return TEXTS.unknownError;
}

export function GcalSpike() {
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");
  const [summary, setSummary] = useState("");
  const [startIso, setStartIso] = useState(() =>
    new Date(Date.now() + 60 * 60 * 1000).toISOString(),
  );
  const [endIso, setEndIso] = useState(() =>
    new Date(Date.now() + 2 * 60 * 60 * 1000).toISOString(),
  );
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
      await invoke("gcal_save_config", {
        client_id: clientId,
        client_secret: clientSecret,
      });
      return TEXTS.configSaved;
    });

  const handleLogin = () =>
    run(async () => {
      const url = await invoke<string>("gcal_login");
      return `${TEXTS.loginUrl}\n${url}`;
    });

  const handleListFull = () =>
    run(async () => {
      const [count, events] = await invoke<EventsResult>("gcal_list_full");
      return `${TEXTS.listOk(count)}\n${JSON.stringify(events, null, 2)}`;
    });

  const handleCreateEvent = () =>
    run(async () => {
      const id = await invoke<string>("gcal_create_event", {
        summary,
        start_iso: startIso,
        end_iso: endIso,
      });
      return TEXTS.createOk(id);
    });

  const handleSyncIncremental = () =>
    run(async () => {
      const [count, events] = await invoke<EventsResult>(
        "gcal_sync_incremental",
      );
      return `${TEXTS.syncOk(count)}\n${JSON.stringify(events, null, 2)}`;
    });

  return (
    <section>
      <h1>{TEXTS.title}</h1>

      <p>
        <label htmlFor="gcal-client-id">{TEXTS.clientIdLabel}</label>
        <input
          id="gcal-client-id"
          type="text"
          value={clientId}
          onChange={(event) => setClientId(event.target.value)}
          placeholder={TEXTS.clientIdPlaceholder}
        />
      </p>

      <p>
        <label htmlFor="gcal-client-secret">{TEXTS.clientSecretLabel}</label>
        <input
          id="gcal-client-secret"
          type="password"
          value={clientSecret}
          onChange={(event) => setClientSecret(event.target.value)}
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
        <button type="button" onClick={handleListFull}>
          {TEXTS.listFull}
        </button>
      </p>

      <p>
        <label htmlFor="gcal-summary">{TEXTS.summaryLabel}</label>
        <input
          id="gcal-summary"
          type="text"
          value={summary}
          onChange={(event) => setSummary(event.target.value)}
        />
      </p>

      <p>
        <label htmlFor="gcal-start">{TEXTS.startLabel}</label>
        <input
          id="gcal-start"
          type="text"
          value={startIso}
          onChange={(event) => setStartIso(event.target.value)}
        />
      </p>

      <p>
        <label htmlFor="gcal-end">{TEXTS.endLabel}</label>
        <input
          id="gcal-end"
          type="text"
          value={endIso}
          onChange={(event) => setEndIso(event.target.value)}
        />
      </p>

      <p>
        <button type="button" onClick={handleCreateEvent}>
          {TEXTS.create}
        </button>
        <button type="button" onClick={handleSyncIncremental}>
          {TEXTS.syncIncremental}
        </button>
      </p>

      <pre>{output || TEXTS.empty}</pre>
    </section>
  );
}
