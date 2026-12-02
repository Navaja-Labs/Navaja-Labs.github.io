const ALLOWED_ORIGIN = "https://navaja-labs.github.io";
const CATEGORIES = new Set(["preguntas", "ideas", "showcase", "colaboracion"]);
const PAGE_SIZE = 10;
const RATE_WINDOW_MS = 10 * 60 * 1000;
const RATE_MAX = 4;

const json = (data, status = 200) => new Response(JSON.stringify(data), {
  status,
  headers: {
    "content-type": "application/json; charset=utf-8",
    "access-control-allow-origin": ALLOWED_ORIGIN,
    "access-control-allow-methods": "GET, POST, DELETE, OPTIONS",
    "access-control-allow-headers": "content-type, x-moderator-key",
    "access-control-max-age": "86400",
    "vary": "Origin"
  }
});
const clean = (value, max) => String(value ?? "").trim().replace(/\s+/g, " ").slice(0, max);
const isoNow = () => new Date().toISOString();

async function fingerprint(request, action) {
  const ip = request.headers.get("CF-Connecting-IP") || "unknown";
  const bytes = new TextEncoder().encode(ip + "|" + action + "|navaja-community-v1");
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)].map(x => x.toString(16).padStart(2, "0")).join("");
}

async function checkRateLimit(request, env) {
  const now = Date.now();
  const key = await fingerprint(request, "write");
  await env.DB.prepare(`
    INSERT INTO submission_limits (fingerprint, window_started, count)
    VALUES (?, ?, 1)
    ON CONFLICT(fingerprint) DO UPDATE SET
      count = CASE WHEN window_started <= ? THEN 1 ELSE count + 1 END,
      window_started = CASE WHEN window_started <= ? THEN ? ELSE window_started END
  `).bind(key, now, now - RATE_WINDOW_MS, now - RATE_WINDOW_MS, now).run();
  const row = await env.DB.prepare("SELECT count, window_started FROM submission_limits WHERE fingerprint = ?").bind(key).first();
  if (Math.random() < 0.02) {
    await env.DB.prepare("DELETE FROM submission_limits WHERE window_started < ?").bind(now - RATE_WINDOW_MS * 3).run();
  }
  return row && row.count <= RATE_MAX;
}

function parseCursor(value) {
  if (!value) return null;
  const split = value.indexOf("|");
  if (split < 1) return null;
  const createdAt = value.slice(0, split);
  const id = value.slice(split + 1);
  return createdAt && id ? { createdAt, id } : null;
}

export default {
  async fetch(request, env) {
    const origin = request.headers.get("Origin");
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: {
        "access-control-allow-origin": ALLOWED_ORIGIN,
        "access-control-allow-methods": "GET, POST, DELETE, OPTIONS",
        "access-control-allow-headers": "content-type, x-moderator-key",
        "access-control-max-age": "86400",
        "vary": "Origin"
      }});
    }
    if (origin && origin !== ALLOWED_ORIGIN) return json({ error: "Origen no permitido." }, 403);

    const url = new URL(request.url);
    const path = url.pathname.replace(/\/+$/, "") || "/";
    if (path === "/health" && request.method === "GET") {
      return json({ ok: true, service: "Navaja Labs Community API" });
    }
    if (!env.DB) return json({ error: "La base de datos D1 no está configurada." }, 503);

    try {
      if (path === "/api/topics" && request.method === "GET") {
        const category = url.searchParams.get("category");
        const cursor = parseCursor(url.searchParams.get("before"));
        const limit = Math.min(Math.max(Number(url.searchParams.get("limit")) || PAGE_SIZE, 1), 20);
        let query = "SELECT id, category, title, author, body, created_at, updated_at FROM topics WHERE status = 'published'";
        const args = [];
        if (category) {
          if (!CATEGORIES.has(category)) return json({ error: "Categoría no válida." }, 400);
          query += " AND category = ?";
          args.push(category);
        }
        if (cursor) {
          query += " AND (created_at < ? OR (created_at = ? AND id < ?))";
          args.push(cursor.createdAt, cursor.createdAt, cursor.id);
        }
        query += " ORDER BY created_at DESC, id DESC LIMIT ?";
        args.push(limit + 1);
        const { results } = await env.DB.prepare(query).bind(...args).all();
        const hasMore = results.length > limit;
        const topics = results.slice(0, limit);
        const last = topics[topics.length - 1];
        return json({
          topics,
          nextCursor: hasMore && last ? last.created_at + "|" + last.id : null,
          hasMore
        });
      }

      const topicMatch = path.match(/^\/api\/topics\/([0-9a-f-]{36})$/i);
      const replyMatch = path.match(/^\/api\/topics\/([0-9a-f-]{36})\/replies$/i);
      const profileMatch = path.match(/^\/api\/profiles\/(.+)$/);
      
      if (profileMatch && request.method === "GET") {
        let author;
        try { author = decodeURIComponent(profileMatch[1]).trim().slice(0, 40); }
        catch { return json({ error: "Perfil no válido." }, 400); }
        if (!author) return json({ error: "Perfil no encontrado." }, 404);
        const topics = await env.DB.prepare(
          "SELECT id, category, title, created_at FROM topics WHERE status = 'published' AND author = ? COLLATE NOCASE ORDER BY created_at DESC LIMIT 10"
        ).bind(author).all();
        const topicCount = await env.DB.prepare(
          "SELECT COUNT(*) AS total FROM topics WHERE status = 'published' AND author = ? COLLATE NOCASE"
        ).bind(author).first();
        const replyCount = await env.DB.prepare(
          "SELECT COUNT(*) AS total FROM replies WHERE status = 'published' AND author = ? COLLATE NOCASE"
        ).bind(author).first();
        return json({ profile: { name: author, verified: false, topics: topicCount.total, replies: replyCount.total }, recentTopics: topics.results });
      }

      if (topicMatch && request.method === "GET") {
        const topic = await env.DB.prepare(
          "SELECT id, category, title, author, body, created_at, updated_at FROM topics WHERE id = ? AND status = 'published'"
        ).bind(topicMatch[1]).first();
        if (!topic) return json({ error: "Tema no encontrado." }, 404);
        const { results } = await env.DB.prepare(
          "SELECT id, topic_id, author, body, created_at FROM replies WHERE topic_id = ? AND status = 'published' ORDER BY created_at ASC LIMIT 100"
        ).bind(topic.id).all();
        return json({ topic, replies: results });
      }

      if (path === "/api/topics" && request.method === "POST") {
        const data = await request.json();
        if (clean(data.website, 200)) return json({ ok: true });
        const category = clean(data.category, 30);
        const title = clean(data.title, 120);
        const author = clean(data.author, 40) || "Visitante";
        const body = String(data.body ?? "").trim().slice(0, 5000);
        if (!CATEGORIES.has(category) || title.length < 4 || body.length < 10) {
          return json({ error: "Revisa la categoría, el título y el mensaje (mínimo 10 caracteres)." }, 400);
        }
        if (!await checkRateLimit(request, env)) {
          return json({ error: "Has publicado demasiado rápido. Espera unos minutos antes de volver a intentarlo." }, 429);
        }
        const duplicate = await env.DB.prepare(
          "SELECT id FROM topics WHERE author = ? COLLATE NOCASE AND title = ? AND body = ? AND created_at > ? LIMIT 1"
        ).bind(author, title, body, new Date(Date.now() - 2 * 60 * 1000).toISOString()).first();
        if (duplicate) return json({ error: "Parece que ya publicaste este mismo tema." }, 409);
        const id = crypto.randomUUID();
        const now = isoNow();
        await env.DB.prepare(
          "INSERT INTO topics (id, category, title, author, body, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'published', ?, ?)"
        ).bind(id, category, title, author, body, now, now).run();
        return json({ ok: true, id }, 201);
      }

      if (replyMatch && request.method === "POST") {
        const data = await request.json();
        if (clean(data.website, 200)) return json({ ok: true });
        const topicId = replyMatch[1];
        const author = clean(data.author, 40) || "Visitante";
        const body = String(data.body ?? "").trim().slice(0, 3000);
        const exists = await env.DB.prepare(
          "SELECT id FROM topics WHERE id = ? AND status = 'published'"
        ).bind(topicId).first();
        if (!exists) return json({ error: "Tema no encontrado." }, 404);
        if (body.length < 2) return json({ error: "La respuesta es demasiado corta." }, 400);
        if (!await checkRateLimit(request, env)) {
          return json({ error: "Has respondido demasiado rápido. Espera unos minutos antes de volver a intentarlo." }, 429);
        }
        const duplicate = await env.DB.prepare(
          "SELECT id FROM replies WHERE topic_id = ? AND author = ? COLLATE NOCASE AND body = ? AND created_at > ? LIMIT 1"
        ).bind(topicId, author, body, new Date(Date.now() - 2 * 60 * 1000).toISOString()).first();
        if (duplicate) return json({ error: "Parece que ya enviaste esta misma respuesta." }, 409);
        const id = crypto.randomUUID();
        const now = isoNow();
        await env.DB.prepare(
          "INSERT INTO replies (id, topic_id, author, body, status, created_at) VALUES (?, ?, ?, ?, 'published', ?)"
        ).bind(id, topicId, author, body, now).run();
        await env.DB.prepare("UPDATE topics SET updated_at = ? WHERE id = ?").bind(now, topicId).run();
        return json({ ok: true, id }, 201);
      }

      if (request.method === "DELETE" && (topicMatch || replyMatch)) {
        if (!env.MODERATOR_KEY || request.headers.get("x-moderator-key") !== env.MODERATOR_KEY) {
          return json({ error: "No autorizado." }, 401);
        }
        if (topicMatch) {
          await env.DB.prepare("UPDATE topics SET status = 'hidden' WHERE id = ?").bind(topicMatch[1]).run();
        } else {
          await env.DB.prepare("UPDATE replies SET status = 'hidden' WHERE id = ? AND topic_id = ?")
            .bind(url.searchParams.get("reply"), replyMatch[1]).run();
        }
        return json({ ok: true });
      }

      return json({ error: "Ruta no encontrada." }, 404);
    } catch (error) {
      return json({
        error: "Error interno del servicio.",
        detail: env.ENVIRONMENT === "development" ? String(error) : undefined
      }, 500);
    }
  }
};