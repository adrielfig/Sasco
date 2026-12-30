// The fixed address: passes everything on to the current address of the tunnel, given by server/src/tunnel.rs in TUNNEL.
export default {
  fetch(request, env) {
    const { pathname, search } = new URL(request.url);
    return fetch(new Request(env.TUNNEL + pathname + search, request));
  },
};
