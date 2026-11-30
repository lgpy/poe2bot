// The Cloudflare Pages Function: passes sign-in and My page requests on to the bot's server.
// The bot uploads this as _worker.js, with BACKEND filled in from BACKEND_URL. _routes.json
// keeps every other request away from it, so those stay ordinary free static files.
const BACKEND = "__BACKEND_URL__";

// Only what the bot reads.
const PASSED_ON = ["accept", "content-type", "cookie", "origin"];

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (!url.pathname.startsWith("/auth/") && !url.pathname.startsWith("/api/")) {
      return env.ASSETS.fetch(request);
    }
    // Only the path and query come from the request, never the server's address.
    const target = new URL(BACKEND);
    target.pathname = url.pathname;
    target.search = url.search;
    const headers = new Headers();
    for (const name of PASSED_ON) {
      const value = request.headers.get(name);
      if (value !== null) headers.set(name, value);
    }
    const bodiless = request.method === "GET" || request.method === "HEAD";
    let answer;
    try {
      answer = await fetch(target.toString(), {
        method: request.method,
        headers,
        body: bodiless ? undefined : request.body,
        // The browser follows redirects, not this Function.
        redirect: "manual",
        // Never keep an answer: they are about one person.
        cf: { cacheTtlByStatus: { "100-599": -1 } },
      });
    } catch {
      return Response.json(
        { error: "Couldn’t reach the bot. Please try again." },
        { status: 502, headers: { "Cache-Control": "no-store" } },
      );
    }
    // Keeps every header, including each Set-Cookie.
    const response = new Response(answer.body, answer);
    response.headers.set("Cache-Control", "no-store");
    return response;
  },
};
