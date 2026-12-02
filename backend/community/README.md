# Navaja Labs Community API

Backend para que la comunidad publique temas y respuestas directamente en https://navaja-labs.github.io/discussions/.

## Incluye
- Categorías: preguntas, ideas, showcase y colaboración.
- Publicación y lectura de temas y respuestas.
- Moderación por clave secreta (ocultar temas o respuestas).
- Validación de campos, límites de longitud, honeypot y CORS restringido al sitio oficial.

## Despliegue

1. En Cloudflare, crea una base de datos **D1** llamada `navaja-community`.
2. En D1 > Console, ejecuta el contenido de `schema.sql`.
3. Crea un Worker llamado `navaja-community-api` y publica `worker.js`.
4. En Worker > Settings > Variables and Secrets:
   - D1 binding: variable `DB`, selecciona la base `navaja-community`.
   - Secret: `MODERATOR_KEY`, genera una clave larga y privada. Nunca la pongas en el HTML ni en GitHub.
   - Variable normal `ENVIRONMENT=production`.
5. En Settings > Domains & Routes, usa el dominio workers.dev o configura un subdominio propio.
6. Copia la URL pública del Worker y colócala como `data-api` en `discussions/index.html` (reemplaza `REPLACE_WITH_WORKER_URL`).
7. Comprueba `<worker-url>/health`; debe responder `{"ok":true,...}`.

También puedes desplegar con Wrangler:
- Sustituye `database_id` en `wrangler.toml`.
- Ejecuta `npx wrangler d1 execute navaja-community --remote --file=schema.sql`.
- Configura el secreto: `npx wrangler secret put MODERATOR_KEY`.
- Ejecuta `npx wrangler deploy`.

## Moderación

La API admite ocultar temas con DELETE /api/topics/{id} y respuestas con DELETE /api/topics/{topicId}/replies?reply={replyId}, enviando el encabezado `x-moderator-key`. La clave solo debe usarse desde un entorno privado (por ejemplo, una consola local), nunca desde el frontend público.

## Importante
- El sitio estático no puede guardar contenido por sí solo: D1 y el Worker deben estar desplegados para activar publicaciones.
- Esta primera versión publica con nombre visible, sin cuentas de usuario. No solicites ni almacenes contraseñas. Cualquier visitante puede publicar; la moderación puede ocultar contenido abusivo.
- Antes de abrirlo al público, configura Cloudflare Turnstile o reglas de rate limiting para reducir spam automatizado. No se guardan correos ni direcciones IP en las tablas.
