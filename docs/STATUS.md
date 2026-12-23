# STATUS.md — Estado del proyecto

Lo actualiza la persona al cerrar cada tarea (el agente NO lo edita salvo pedido expreso).

## Tareas completadas
- FASE 0 COMPLETA (0.1 verificar entorno, 0.2 preparar entorno, 0.3 aislar Engram con prefijo notes_app-tauri/).
- 1.1a Scaffold Tauri 2 + React + TypeScript (escritorio): react 19.3.1, vite 8.3.5, typescript 6.0.3, tauri 2.12.5.
- 1.1b Android init + APK debug aarch64. Java 21 y NDK 30.0.16248370 funcionan. Prueba en el Samsung SM-A528B OK con `npm run tauri android dev`.
- 1.2 Spike CodeMirror 6 en Android: mayúsculas, corrección y sugerencias OK en español e inglés. El código del spike queda SOLO en la rama task/1.2-codemirror-spike (no se integró a main).
- 1.3 Spike widget Android nativo (RemoteViews, Kotlin, SharedPreferences): lista de 6 tareas de prueba, marcar y desaparecer sin abrir la app, persiste tras forzar detención y reinicio, restablecer, vista vacía "Todo al día", modo oscuro OK. Código integrado a main en src-tauri/gen/android (paquete widget/).

## Tarea en curso
(ninguna)

## Próxima tarea
- 1.4 Spike: alarma exacta que suena con la app cerrada y el teléfono en reposo (permisos, Doze, reinicio, batería de Samsung).

## Hallazgos pendientes
- Widget (Fase 6): selector un poco más grande; animación de marcado (tilde y luego salida) — RemoteViews no permite animaciones propias, evaluar el efecto en dos pasos.
- NO volver a correr `tauri android init`: puede pisar el AndroidManifest.xml modificado.
- Las mayúsculas automáticas dependen de la opción del teclado del teléfono (ya activada).
- Las palabras mal escritas no se marcan con subrayado rojo en el WebView; el teclado sí corrige y sugiere.
- CodeMirror agrega ~600 kB al bundle: hacer code splitting más adelante.
- npm 10.8.2 requiere `npm install --legacy-peer-deps` en este proyecto.
- Para probar en el celular: depuración USB autorizada; para `tauri android dev`, mismo Wi-Fi. Para instalar un APK ya compilado alcanza `adb install -r`.
- README.md genérico de Tauri y <title> de index.html de la plantilla: reemplazar en la fase de estilo.
- Android: la plantilla usa source/target Java 8 y APIs obsoletas de AGP; el widget usa 2 APIs clásicas marcadas como obsoletas (solo warnings).
- Engram CLI 1.10.1 tiene actualización disponible (3.6.0): decidir después.
- Engram: #250 duplica a #265 y #134 no tiene proyecto: inofensivas, no se tocan.

## Tarea 1.4 — spike de alarma exacta (cerrada con validaciones pendientes)
- Probado en Samsung SM-A528B (Android 14), pruebas del 2026-10-30: base, app cerrada con pantalla apagada (`clock` y `exact`, 10 min) y cancelar. Atrasos de 34 a 838 ms.
- Pendiente de validar: (a) noche real, una con `clock` y otra con `exact` (cubre Doze real, porque `deviceidle force-idle` no entró en Doze profundo en este teléfono); (b) reinicio: hay evidencia parcial con `exact` (línea "reprogramada tras reinicio"), falta repetirlo a propósito y probar `clock` y el caso "perdida durante el apagado".
- Hallazgo: la notificación no tiene `contentIntent`, tocarla solo la descarta.
- Próxima tarea: 1.5

## Tarea 1.5 — Investigación SQLite compartido app/widget (cerrada 2026-10-31)
- Solo investigación, sin código. Transcript: docs/transcripts/2026-10-31_1111_1.5.md.
- Hallazgo clave: Rust (sqlx/libsqlite3-sys, enlazado estático) y Kotlin (SQLite del sistema) son dos copias de SQLite; en el mismo proceso, SQLite documenta riesgo de corrupción (howtocorrupt, sec. 2.3). WAL no lo resuelve.
- Pendientes de verificar en 1.5b: (1) si sqlx fija WAL/busy_timeout por defecto (no verificado, fijarlos explícito igual); (2) que separar procesos (`:widget`) alcance en la práctica (inferencia, no dato de la fuente); (3) ruta real de la base en Android (dataDir); (4) lectura read-only de una base WAL desde Kotlin.
- Hallazgo no cubierto por el informe: los receivers de alarmas (1.4, Fase 7.2) corren en el proceso principal y tendrían el mismo riesgo si leen la base. Se resuelve en 1.5d.
- Pendientes de la 1.4 siguen abiertos (prueba de la noche y de reinicio).

## Tarea 1.5b — Spike SQLite compartido Rust→widget (cerrada 2026-10-31)
- Rust (sqlx 0.8.6, SQLite embebido 3.46.0) crea notes_spike.db en WAL; el widget, en proceso `:widget`, la lee con el SQLite del sistema (3.39.2, Samsung Android 14) en OPEN_READONLY: pending_count=3, journal_mode=wal, rust_lib_loaded=false, dos PIDs distintos, misma ruta (dataDir/databases/notes_spike.db). Transcript: docs/transcripts/2026-10-31_1145_1.5b.md.
- Widget antes de abrir la app: db_exists=false, no crea nada, muestra el estado vacío.
- Sin probar todavía: API 24 (SQLite 3.9.2, el read-only sobre WAL requiere 3.22; hay fallback sin verificar), escrituras concurrentes/SQLITE_BUSY, refresco app→widget, integrity_check.
- Hallazgos: "Todo al día" se usa también cuando falta la base; WidgetTasks.kt y WidgetTaskStore quedaron sin uso; toggle/reset de SharedPreferences desconectados de la lista hasta la 1.5c.

## Tarea 1.5c — El widget escribe en la base compartida (cerrada 2026-10-31)
- En el Samsung (Android 14): tocar una fila del widget marca la tarea como 'done' desde :widget (SharedDbWriter, goAsync + executor) en 4–27 ms, rows=1, retries=0, con la app abierta y cerrada. El widget refresca y la fila desaparece. Rust (hilo vigía cada 2 s) detecta el cambio con ~1 s de retraso. Dos toques seguidos (~125 ms): sin bloqueos. Reset del encabezado: rows=4. Transcript: docs/transcripts/2026-10-31_1843_1.5c.md.
- HALLAZGO: con la app cerrada, la escritura del widget deja la base en journal_mode=delete (el widget abre RW sin ENABLE_WRITE_AHEAD_LOGGING). Con la app abierta se mantiene wal. Rust vuelve a fijar WAL al arrancar. Mecanismo probable, sin verificar: el framework de Android intenta pasar la base a su modo por defecto y solo lo logra sin otras conexiones abiertas. Se corrige en 1.5d.
- Sin probar: API 24 (SQLite 3.9.2), contención real con Rust escribiendo a la vez, estrés.
- Receptor del widget exported=true: cualquier app puede mandar ACTION_TOGGLE_TASK/ACTION_RESET_TASKS. Evaluar exported=false o permiso signature en la Fase 6.
- Conocido: la lista sale ordenada por updated_at y título; WidgetTaskStore.kt y WidgetTasks.kt siguen sin uso; ACTION_RESET_TASKS es herramienta del spike.

## Tarea 1.5d — El widget conserva WAL al escribir (cerrada 2026-11-01)
- Causa confirmada (aviso del framework en el Samsung y código AOSP): al abrir en lectura/escritura sin ENABLE_WRITE_AHEAD_LOGGING, Android intenta pasar la base a su modo por defecto (TRUNCATE en este Samsung). Con otra conexión en WAL (app abierta) falla con SQLITE_BUSY y sigue en WAL; con la app cerrada lo logra y la base sale de WAL.
- Corrección: `OPEN_READWRITE or ENABLE_WRITE_AHEAD_LOGGING` (API 16) en SharedDbWriter y en el respaldo RW de SharedDbReader; OPEN_READONLY intacto. Log nuevo `write journal_mode=<modo>`.
- Probado en el Samsung (Android 14): app cerrada y app abierta (dos toques en 260 ms): siempre `wal`, bytes 18-19 del archivo = `2 2`, sin avisos del framework, rows=1 retries=0. Transcript: docs/transcripts/2026-10-31_1906_1.5d.md.
- Sin probar: API 24 (SQLite 3.9.2: sin read-only WAL, entra el respaldo RW con WAL), otros dispositivos.

## Cierre 1.5e (2026-11-07): refresco Rust → widget
- Rust (proceso principal) refresca la lista del widget (`:widget`) con un broadcast explícito `ACTION_REFRESH_LIST` enviado por JNI (ndk-context + jni 0.21.1), sin abrir SQLite en ese camino.
- Dispositivo de pruebas nuevo: Motorola edge 50 fusion (serial ZY22JMKN67), Android 16 (API 36), parche 2026-09-01, arm64-v8a, WebView 156.0.8078.47. Instalación limpia.
- SQLite: Rust 3.46.0 (embebido), sistema 3.44.5 (widget). Modo `wal`, bytes 18-19 = `2 2`.
- 4 `demo_flip ... refresh=ok`; el widget relee entre ~90 y ~130 ms después, sin `write op=` del widget en ese camino. Sin `refresh=error`, sin crashes, sin avisos `journal mode`.
- Contención: 12 escrituras del widget en ~5 s coincidiendo con un cambio de Rust, `retries=0`, sin `locked`/`SQLITE_BUSY`.
- Sin probar en el Motorola: toque en el widget con la app cerrada (regla 1.5d en Android 16), 10 min en segundo plano, teclado del editor.
- Doze se pudo forzar en el Motorola (`deviceidle force-idle` → IDLE): se puede completar la prueba pendiente de la 1.4 (resultados aparte).
- Los resultados de 1.2–1.5d siguen siendo del Samsung SM-A528B (Android 14).

## Cierre 1.6a (2026-11-08): investigación Supabase, PARCIAL (no aprobada)
- Dos rondas con el agente; la entrega final seguía con errores (TLS, esquema, alcance). Se cierra sin código: el spike resuelve lo importante con pruebas reales.
- Verificado: el AndroidManifest declara INTERNET. En el build Android, `reqwest` 0.13.5 llega por `tauri` v2.12.5 y `tauri-plugin-opener` 2.7.2 con solo la feature `json` y SIN backend TLS (ni rustls, ni ring, ni openssl, ni native-tls en Cargo.lock). En escritorio `reqwest` no está en el árbol. Hoy Rust no puede hacer HTTPS.
- Pausa del plan gratuito (docs oficiales, supabase.com/docs/guides/platform/free-project-pausing): se pausa con poca actividad durante 7 días; unas pocas consultas diarias a la base alcanzan; aviso por correo ~1 semana antes; se puede restaurar hasta 1 año después ("Resume project").
- Crates comunitarios (poca adopción, sin decidir): `rp-supabase-client` 0.3.0, `supabase-rust-postgrest` 0.4.0 (alfa, abril 2025), `supabase-rp` 0.7.0 (paraguas).
- Sin decidir (se resuelve en 1.6c): cliente de sync, autenticación, cómo llegan URL y clave publishable, persistencia de sesión, esquema.
- Lecciones de esquema para 1.6c: updated_at bigint (el integer de Postgres es de 32 bits); función de trigger en plpgsql (no sql) y para INSERT y UPDATE si se usa; la política de select NO debe ocultar filas borradas (los demás dispositivos deben poder recibir los borrados); políticas de select, insert y update; cursor de pull por (updated_at, id); decidir quién fija updated_at considerando relojes desfasados y el ida y vuelta.

## Actualización 1.5e (2026-11-07): toque con app cerrada probado en el Motorola
- Con la app sin proceso, el widget hizo `write op=mark_done` (retries=0, ms=20), journal_mode=wal, bytes 18-19 = `2 2`, sin avisos `journal mode`.

## Pruebas pendientes en el Motorola (se retoman más adelante)
- Validaciones de la 1.4: Doze (se puede forzar con `deviceidle force-idle`), reinicio, prueba de la noche (clock vs exact).
- 10 minutos en segundo plano con el demo de la 1.5e activo.
- Teclado del editor (mayúsculas y corrección) en el Motorola.

## Cierre 1.6b — HTTPS desde Rust (2026-11-09)
- Rust ya hace HTTPS con verificación de certificados, sin OpenSSL, en escritorio (linux-x86_64) y en Android aarch64 (Motorola edge 50 fusion, Android 16).
- Configuración: reqwest 0.13.5 (default-features = false, feature rustls) + rustls 0.23 + webpki-roots 1.0.11, con use_preconfigured_tls. Proveedor criptográfico: aws-lc-rs 1.19.0 (compila con el NDK 30 sin problemas).
- Con la feature rustls sola, reqwest usa rustls-platform-verifier y en Android entra en pánico ("Expect rustls-platform-verifier to be initialized"). Ese crate sigue compilado pero no se invoca.
- Resultado en ambos: example.com → 200 OK (577 bytes); expired.badssl.com → error "certificate expired".
- APK debug aarch64: 335.321.748 bytes (+43.608.768 vs la 1.5e).
- Spike temporal: src-tauri/src/https_spike.rs, borrar en la Fase 3.

## Cierre 1.6c — Supabase: login, push y pull (2026-12-19)
- Probado en escritorio (Ubuntu) y en el Motorola edge 50 fusion: `config saved host=<solo host>`, `login ok`, `push ok status=201`, pull con cursor (server_updated_at, id).
- Escritorio: 1er pull count=1; 2do pull count=0 con el mismo cursor. Android: 1er pull count=3 (1 fila de la compu + 2 del teléfono); 2do pull count=0. Cursor con huso `+00:00` codificado como `%2B00%3A00` por reqwest.
- Login con contraseña mala: status=400 invalid_credentials, sin el email en el log. Pull sin sesión: "no hay sesión iniciada".
- Diseño: SyncState con Mutex (config, token, cursor) + un reqwest::Client (rustls + webpki-roots, timeout 10 s) registrado con manage; comandos async en sync_spike.rs. Config en supabase_config.json (app_data_dir); token y cursor solo en memoria.
- Esquema remoto: tabla public.sync_notes con RLS (select/insert/update), updated_at del cliente y server_updated_at del servidor como cursor.
- APK debug aarch64: 337.027.700 bytes. Hay 3 filas de prueba en sync_notes (limpiar en la Fase 3).
- No visto en logs: la compu trayendo las filas del teléfono (mismo código y usuario).
- Spike temporal: sync_spike.rs y SyncSpike.tsx, borrar o evolucionar en la Fase 3 (y mover sus textos al archivo de strings).

## Cierre 1.7a — Google Calendar en escritorio (2026-12-23)
Probado a mano contra Google real: login con Google (loopback + PKCE), lectura completa (15 eventos, con syncToken), alta de evento (status 200), lectura incremental (1 cambio; luego 0), edición desde la web (trae el título nuevo) y borrado (llega con status cancelled y start/end vacíos). Un intento de login abandonado venció a los 120 s sin invalidar la sesión activa.
No probado: access_denied; si "Iniciar sesión" funciona sin volver a pegar la configuración; refresh de token (sin vencimiento en la prueba) y 410 del syncToken.
Hallazgos: (1) la UI no muestra con qué cuenta de Google quedó conectada (confundió la prueba); (2) los errores del login en segundo plano solo se ven en el log de Rust; (3) la UI no precarga gcal_config.json; (4) sin sesión y sin syncToken, "Leer cambios" avisa primero del syncToken; (5) el client secret queda en texto plano en gcal_config.json (aceptado en spike). En Android los 5 comandos son stubs (tarea 1.7b).
