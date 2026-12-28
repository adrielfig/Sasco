// The fixed link: passes everything on to the current address of the tunnel, given by src/tunnel.rs in TUNNEL.
export default {
  async fetch(request, env) {
    const { pathname, search } = new URL(request.url);
    const response = await fetch(new Request(env.TUNNEL + pathname + search, request));
    if ([502, 530].includes(response.status)) { // the tunnel or the server is closed
      return new Response('O Sasco está desligado agora.', { status: 503 });
    }
    return response;
  },
};
