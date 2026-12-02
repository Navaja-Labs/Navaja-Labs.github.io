# Navaja Labs Community API

Backend para la comunidad web de Navaja Labs.

## Funciones
- Publicaciones y respuestas en cuatro categorías.
- Moderación: ocultar publicaciones y respuestas con `MODERATOR_KEY`.
- Paginación por cursor (10 temas por página; máximo 20).
- Antispam: honeypot, detección de duplicados y límite de 4 envíos por 10 minutos.
- El límite usa un hash SHA-256 temporal de la IP enviado por Cloudflare; no almacena la IP original. Los registros antiguos se limpian periódicamente.
- Perfiles públicos basados en el nombre visible, con estadísticas y temas recientes. Los nombres no están verificados porque no hay cuentas.
- Seguimiento y avisos de novedades locales en el navegador (no son notificaciones push ni correo).

## Despliegue y migración
El Worker actual usa D1 binding `DB` y Secret `MODERATOR_KEY`. Para aplicar el antispam en la base D1 que ya existe, abre D1 > Console y ejecuta el contenido de `migration-antispam.sql` una sola vez. No vuelvas a ejecutar el esquema inicial para esta actualización.

Después, sustituye el código del Worker por `worker.js` y pulsa **Save and Deploy**.

## API
- `GET /health`
- `GET /api/topics?limit=10&before=<created_at>|<id>&category=preguntas`
- `GET /api/topics/{id}`
- `GET /api/profiles/{author}`
- `POST /api/topics`
- `POST /api/topics/{id}/replies`
- `DELETE /api/topics/{id}` (requiere `x-moderator-key`)
- `DELETE /api/topics/{id}/replies?reply={replyId}` (requiere `x-moderator-key`)

## Privacidad y límites
No hay registro ni inicio de sesión. El nombre público es solo un alias y no acredita identidad ni pertenencia al equipo. No se solicitan contraseñas ni correos. El seguimiento de conversaciones se guarda en el almacenamiento local del navegador. Para avisos por correo o push entre dispositivos se necesitarían cuentas o un canal de contacto y un proveedor de notificaciones configurado.

La protección antispam reduce envíos repetidos, pero no sustituye Cloudflare Turnstile ni reglas de seguridad adicionales si el foro recibe abuso.
