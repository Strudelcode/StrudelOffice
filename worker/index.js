// StrudelOffice static asset worker.
// The whole app is prebuilt (Rust -> WebAssembly) and served from the assets
// binding; no server-side computation is needed.
export default {
  async fetch(request, env) {
    const response = await env.ASSETS.fetch(request);
    // Make sure the WebAssembly module and the app shell are always fresh.
    const headers = new Headers(response.headers);
    if (new URL(request.url).pathname.startsWith("/pkg/")) {
      headers.set("Cache-Control", "no-cache");
    }
    return new Response(response.body, { status: response.status, statusText: response.statusText, headers });
  },
};
