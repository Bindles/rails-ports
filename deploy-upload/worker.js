// Serve the static site from Workers assets. Missing paths stay 404s, so a
// broken link is visible instead of silently showing the home page.
export default {
  fetch(request, env) {
    return env.ASSETS.fetch(request);
  },
};
