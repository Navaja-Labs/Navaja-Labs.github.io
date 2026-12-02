const ALLOWED_ORIGIN = "https://navaja-labs.github.io";
const CATEGORIES = new Set(["preguntas", "ideas", "showcase", "colaboracion"]);
const json = (data, status = 200, origin = ALLOWED_ORIGIN) => new Response(JSON.stringify(data), {
  status, headers: { "content-type": "application/json; charset=utf-8", "access-control-allow-origin": origin,
    "access-control-allow-methods": "GET, POST, DELETE, OPTIONS", "access-control-allow-headers": "content-type, x-moderator-key",
    "access-control-max-age": "86400", "vary": "Origin" }
});
const clean = (v, max) => String(v ?? "").trim().replace(/\s+/g, " ").slice(0, max);
function corsOrigin(request) {
  const origin = request.headers.get("Origin");
  return origin === ALLOWED_ORIGIN ? origin : "";
}
export default {
  async fetch(request, env) {
    const origin = corsOrigin(request);
    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: {
      "access-control-allow-origin": origin || ALLOWED_ORIGIN, "access-control-allow-methods": "GET, POST, DELETE, OPTIONS",
      "access-control-allow-headers": "content-type, x-moderator-key", "access-control-max-age": "86400", "vary": "Origin"
    }});
    if (origin && origin !== ALLOWED_ORIGIN) return json({ error: "Origen no permitido." }, 403);
    const url = new URL(request.url), path = url.pathname.replace(/\/+$/, "") || "/";
    if (path === "/health" && request.method === "GET") return json({ ok: true, service: "Navaja Labs Community API" });
    if (!env.DB) return json({ error: "La base de datos D1 no está configurada." }, 503);
    try {
      if (path === "/api/topics" && request.method === "GET") {
        const category = url.searchParams.get("category");
        const status = url.searchParams.get("status") || "published";
        let query = "SELECT id, category, title, author, body, created_at, updated_at FROM topics WHERE status = ?";
        const args = [status === "all" ? "published" : status];
        if (category && CATEGORIES.has(category)) { query += " AND category = ?"; args.push(category); }
        query += " ORDER BY created_at DESC LIMIT 100";
        const { results } = await env.DB.prepare(query).bind(...args).all();
        return json({ topics: results });
      }
      const topicMatch = path.match(/^\/api\/topics\/([0-9a-f-]{36})$/i);
      const replyMatch = path.match(/^\/api\/topics\/([0-9a-f-]{36})\/replies$/i);
      if (topicMatch && request.method === "GET") {
        const topic = await env.DB.prepare("SELECT id, category, title, author, body, created_at, updated_at FROM topics WHERE id = ? AND status = 'published'").bind(topicMatch[1]).first();
        if (!topic) return json({ error: "Tema no encontrado." }, 404);
        const { results } = await env.DB.prepare("SELECT id, topic_id, author, body, created_at FROM replies WHERE topic_id = ? AND status = 'published' ORDER BY created_at ASC LIMIT 200").bind(topic.id).all();
        return json({ topic, replies: results });
      }
      if (path === "/api/topics" && request.method === "POST") {
        const data = await request.json();
        if (clean(data.website, 200)) return json({ ok: true }); // honeypot
        const category = clean(data.category, 30), title = clean(data.title, 120), author = clean(data.author, 40) || "Visitante";
        const body = String(data.body ?? "").trim().slice(0, 5000);
        if (!CATEGORIES.has(category) || title.length < 4 || body.length < 10) return json({ error: "Revisa la categoría, el título y el mensaje (mínimo 10 caracteres)." }, 400);
        const id = crypto.randomUUID(), now = new Date().toISOString();
        await env.DB.prepare("INSERT INTO topics (id, category, title, author, body, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'published', ?, ?)").bind(id, category, title, author, body, now, now).run();
        return json({ ok: true, id }, 201);
      }
      if (replyMatch && request.method === "POST") {
        const data = await request.json();
        if (clean(data.website, 200)) return json({ ok: true });
        const topicId = replyMatch[1], author = clean(data.author, 40) || "Visitante", body = String(data.body ?? "").trim().slice(0, 3000);
        const exists = await env.DB.prepare("SELECT id FROM topics WHERE id = ? AND status = 'published'").bind(topicId).first();
        if (!exists) return json({ error: "Tema no encontrado." }, 404);
        if (body.length < 2) return json({ error: "La respuesta es demasiado corta." }, 400);
        const id = crypto.randomUUID(), now = new Date().toISOString();
        await env.DB.prepare("INSERT INTO replies (id, topic_id, author, body, status, created_at) VALUES (?, ?, ?, ?, 'published', ?)").bind(id, topicId, author, body, now).run();
        await env.DB.prepare("UPDATE topics SET updated_at = ? WHERE id = ?").bind(now, topicId).run();
        return json({ ok: true, id }, 201);
      }
      if (request.method === "DELETE" && (topicMatch || replyMatch)) {
        if (!env.MODERATOR_KEY || request.headers.get("x-moderator-key") !== env.MODERATOR_KEY) return json({ error: "No autorizado." }, 401);
        if (topicMatch) await env.DB.prepare("UPDATE topics SET status = 'hidden' WHERE id = ?").bind(topicMatch[1]).run();
        else await env.DB.prepare("UPDATE replies SET status = 'hidden' WHERE id = ? AND topic_id = ?").bind(url.searchParams.get("reply"), replyMatch[1]).run();
        return json({ ok: true });
      }
      return json({ error: "Ruta no encontrada." }, 404);
    } catch (error) {
      return json({ error: "Error interno del servicio.", detail: env.ENVIRONMENT === "development" ? String(error) : undefined }, 500);
    }
  }
};