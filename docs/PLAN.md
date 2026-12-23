# PLAN.md — Plan de desarrollo por fases

Cada fase se divide en tareas mínimas (un objetivo, archivos permitidos cerrados, criterios verificables por consola). El detalle de cada módulo se decide al empezarlo.

## Fase 0 — Base del proyecto
- 0.1 Verificar entorno (solo lectura). HECHA.
- 0.2 Preparar entorno Ubuntu/Android (manual). HECHA.
- 0.3 Aislar Engram con prefijo notes_app-tauri/. HECHA.

## Fase 1 — Spikes (pruebas chicas de lo riesgoso; se descartan o se reutilizan)
- 1.1a Scaffold de Tauri 2 + React + TypeScript en escritorio (build y chequeo de Rust). HECHA.
- 1.1b Inicializar Android y correr la app en el celular físico. HECHA.
- 1.2 CodeMirror 6 en Android: autocorrector, mayúsculas automáticas, español/inglés. HECHA.
- 1.3 Widget Android nativo (Kotlin) con lista fija y un selector que la saca de pantalla. HECHA.
- 1.4 Alarma exacta con la app cerrada y el teléfono en reposo (permisos, batería, reinicio).
- 1.5 SQLite compartido entre la app y el widget.
- 1.6 Supabase: tabla mínima, push/pull entre compu y celular.
- 1.7 Google Calendar: login OAuth y lectura/escritura de un evento de prueba.
- Salida de la fase: decisión confirmada (o plan B) por cada spike, anotada en DECISIONS.md.

## Fase 2 — Núcleo de la app
- 2.1 Estructura del proyecto, tema centralizado, strings en español, navegación responsive.
- 2.2 Capa de datos SQLite (migraciones, repositorios, tests).
- 2.3 Notas, carpetas y notas dentro de carpetas (CRUD).
- 2.4 Editor markdown con vista en vivo.

## Fase 3 — Sincronización
- 3.1 Esquema en Supabase y reglas de seguridad.
- 3.2 Motor de sync (push/pull, borrados lógicos, conflictos) con tests.
- 3.3 Sync de imágenes adjuntas.
- 3.4 Actualización en tiempo real entre dispositivos.

## Fase 4 — Notas avanzadas
- 4.1 Wikilinks y backlinks.
- 4.2 Etiquetas.
- 4.3 Imágenes adjuntas.
- 4.4 Búsqueda de texto completo.
- 4.5 Exportar/importar .md.

## Fase 5 — To-do y hábitos
- 5.1 Lógica de períodos y reinicio (con tests).
- 5.2 Pantalla de tareas, 3 estados y alternancia fácil.
- 5.3 Repeticiones configurables (diaria, semanal, mensual, otras).

## Fase 6 — Widget Android del to-do
- 6.1 Widget definitivo (solo pendientes, marcar y desaparecer, reinicio). Pedidos: selector un poco más grande; tilde antes de desaparecer.

## Fase 7 — Calendario propio
- 7.1 Vistas del calendario y CRUD de eventos.
- 7.2 Recordatorios y alarmas locales (Kotlin) con notificaciones.

## Fase 8 — Google Calendar
- 8.1 Conexión OAuth y sync incremental bidireccional.
- 8.2 Conflictos y eventos recurrentes.

## Fase 9 — Estilo y pulido
- 9.1 Diseño visual, claro/oscuro, accesibilidad.
- 9.2 Empaquetado (.deb/AppImage y APK) y revisión final.
## Pendientes de validación de la 1.4
- Prueba de la noche (`clock` y `exact`) y repetición de la prueba de reinicio. No bloquean la 1.5.

## Ideas futuras (sin fecha)
- La app como "cerebro" o fuente de conocimiento para modelos de IA: que el proveedor de IA que use la persona pueda acceder a las notas. Forma de acceso por definir (a investigar cuando llegue el momento).

### Ajuste Fase 1 (2026-10-31)
- 1.5 ✔ investigación SQLite compartido.
- 1.5b Rust crea base con WAL en Android; widget en `:widget` la lee (solo lectura).
- 1.5c el widget escribe (marcar tarea) y la app lo ve.
- 1.5d refresco app→widget y regla para alarmas/receivers (todo Kotlin que toque la base fuera del proceso de Rust).
- 1.5b ✔ (2026-10-31) lectura desde :widget confirmada en Android 14.
- 1.5c ✔ (2026-10-31) el widget escribe y la app lo detecta.
- 1.5d el widget escribe conservando WAL (corrección del hallazgo de la 1.5c).
- 1.5e refresco app→widget y regla para alarmas/receivers (reemplaza el alcance de la antigua 1.5d).
- 1.5d ✔ (2026-11-01) el widget conserva WAL al escribir.
- 1.5e Rust (app) dispara el refresco del widget tras escribir en la base.

- Cierre 1.5e ✔ (2026-11-07): Rust refresca el widget con broadcast explícito; probado en Motorola edge 50 fusion (Android 16).
- Recordatorio Fase 2: borrar o evolucionar el hilo `sqlite-spike-demo`, el hilo vigía de 2 s, `WidgetTasks.kt`, `WidgetTaskStore.kt`, `ACTION_RESET_TASKS` y el paquete `alarm` del spike.
- Pendiente (sin bloquear): ordenar las líneas agregadas al final de este archivo en la revisión de la Fase 1.

- Cierre 1.6a ✔ (parcial, 2026-11-08): investigación sin aprobar; el trabajo se reparte en 1.6b y 1.6c.
- 1.6b: HTTPS desde Rust en escritorio y Android, sin Supabase (en curso).
- 1.6c: Supabase, login, tabla mínima y push/pull entre compu y celular (después de la 1.6b).
- Pendiente (sin bloquear): pruebas en el Motorola (ver STATUS) y ordenar las líneas agregadas al final de este archivo.
- Cierre 1.6b ✔ HTTPS desde Rust (rustls + raíces embebidas). Recordatorio: borrar src-tauri/src/https_spike.rs en la Fase 3.
- Cierre 1.6c ✔ Supabase: login, push y pull. Recordatorio: borrar o evolucionar src-tauri/src/sync_spike.rs y src/SyncSpike.tsx en la Fase 3.

- Cierre 1.7a ✔ — spike de Google Calendar en escritorio probado (OAuth PKCE, lectura completa, alta, incremental, edición y borrado). Próxima: 1.7b (Android).
